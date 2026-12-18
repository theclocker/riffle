//! Listing folders into subfolders and tab documents.

use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::document::{Document, FoundFile, group_documents};
use crate::error::LibraryError;
use crate::natural;

/// A subfolder in a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderEntry {
    /// Full path.
    pub path: PathBuf,
    /// Display name.
    pub name: String,
    /// Modification time, if known.
    pub modified: Option<SystemTime>,
}

/// The contents of one folder, ready to display.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderListing {
    /// The folder that was listed.
    pub path: PathBuf,
    /// Visible subfolders.
    pub folders: Vec<FolderEntry>,
    /// Tab documents directly inside the folder.
    pub documents: Vec<Document>,
    /// Entries that could not be inspected (permissions, races).
    pub skipped: usize,
}

impl FolderListing {
    /// Total pages whose count is known without opening files.
    #[must_use]
    pub fn known_pages(&self) -> usize {
        self.documents
            .iter()
            .filter_map(Document::known_page_count)
            .sum()
    }

    /// Re-sorts folders and documents in place.
    pub fn sort(&mut self, key: SortKey, order: SortOrder) {
        let directed = |ordering: Ordering| match order {
            SortOrder::Ascending => ordering,
            SortOrder::Descending => ordering.reverse(),
        };
        self.folders.sort_by(|a, b| {
            directed(match key {
                SortKey::Modified => a.modified.cmp(&b.modified),
                SortKey::Name | SortKey::Size => natural::compare(&a.name, &b.name),
            })
        });
        self.documents.sort_by(|a, b| {
            directed(match key {
                SortKey::Name => natural::compare(&a.title, &b.title),
                SortKey::Modified => a.modified.cmp(&b.modified),
                SortKey::Size => a.size.cmp(&b.size),
            })
            .then_with(|| natural::compare(&a.title, &b.title))
        });
    }
}

/// What a listing is ordered by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SortKey {
    /// Natural name order.
    #[default]
    Name,
    /// Modification time.
    Modified,
    /// File size.
    Size,
}

/// Sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SortOrder {
    /// Smallest / oldest / A first.
    #[default]
    Ascending,
    /// Largest / newest / Z first.
    Descending,
}

/// Lists `path`: visible subfolders and the tab documents directly inside it,
/// sorted naturally by name. Hidden entries (dot-files) are skipped.
///
/// # Errors
/// [`LibraryError::Io`] when the folder itself cannot be read.
pub fn list_folder(path: &Path) -> Result<FolderListing, LibraryError> {
    let entries =
        std::fs::read_dir(path).map_err(|source| LibraryError::io("listing", path, source))?;
    let mut listing = FolderListing {
        path: path.to_path_buf(),
        ..FolderListing::default()
    };
    let mut files = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            listing.skipped = listing.skipped.saturating_add(1);
            continue;
        };
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        // Follows symlinks so linked folders behave like real ones.
        let Ok(metadata) = std::fs::metadata(entry.path()) else {
            listing.skipped = listing.skipped.saturating_add(1);
            continue;
        };
        if metadata.is_dir() {
            listing.folders.push(FolderEntry {
                path: entry.path(),
                name,
                modified: metadata.modified().ok(),
            });
        } else if metadata.is_file() {
            files.push(FoundFile {
                path: entry.path(),
                modified: metadata.modified().ok(),
                size: metadata.len(),
            });
        }
    }
    listing.documents = group_documents(files);
    listing.sort(SortKey::Name, SortOrder::Ascending);
    Ok(listing)
}

/// Finds the document a file belongs to, regrouping Hayes sibling pages, so
/// a remembered path (recents, favourites, history) opens the whole set.
#[must_use]
pub fn resolve_document(path: &Path) -> Option<Document> {
    let parent = path.parent()?;
    list_folder(parent)
        .ok()?
        .documents
        .into_iter()
        .find(|document| document.files().iter().any(|file| file == path))
        .or_else(|| Document::from_file(path))
}

/// A shallow summary used for folder cards: how many documents a folder
/// holds directly, and up to `preview_limit` of them for a fanned preview.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderSummary {
    /// Documents directly inside.
    pub documents: usize,
    /// Subfolders directly inside.
    pub folders: usize,
    /// The first few documents, for preview thumbnails.
    pub preview: Vec<Document>,
}

/// Summarises a folder for its card.
///
/// A folder that only holds subfolders
/// (a magazine split into years, say) borrows its preview pages from the
/// first subfolders that have documents, a few levels deep. Unreadable
/// folders summarise as empty.
#[must_use]
pub fn summarize_folder(path: &Path, preview_limit: usize) -> FolderSummary {
    let Ok(listing) = list_folder(path) else {
        return FolderSummary::default();
    };
    let mut summary = FolderSummary {
        documents: listing.documents.len(),
        folders: listing.folders.len(),
        preview: listing.documents.into_iter().take(preview_limit).collect(),
    };
    let mut pending: Vec<(PathBuf, usize)> = listing
        .folders
        .into_iter()
        .rev()
        .map(|folder| (folder.path, 1))
        .collect();
    while summary.preview.len() < preview_limit
        && let Some((folder, depth)) = pending.pop()
    {
        let Ok(inner) = list_folder(&folder) else {
            continue;
        };
        let wanted = preview_limit.saturating_sub(summary.preview.len());
        summary
            .preview
            .extend(inner.documents.into_iter().take(wanted));
        if depth < 3 {
            pending.extend(
                inner
                    .folders
                    .into_iter()
                    .rev()
                    .map(|child| (child.path, depth.saturating_add(1))),
            );
        }
    }
    summary
}

#[cfg(test)]
mod tests {
    use super::{SortKey, SortOrder, list_folder, summarize_folder};
    use std::fs;

    #[test]
    fn lists_folders_and_groups_documents() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("Issue 10")).unwrap();
        fs::create_dir(root.path().join("Issue 9")).unwrap();
        fs::create_dir(root.path().join(".hidden")).unwrap();
        for name in ["b.001", "b.002", "a.001", "notes.txt", "big.dcx"] {
            fs::write(root.path().join(name), vec![0_u8; 4]).unwrap();
        }
        let mut listing = list_folder(root.path()).unwrap();
        let folders: Vec<&str> = listing.folders.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(folders, ["Issue 9", "Issue 10"]);
        let titles: Vec<&str> = listing.documents.iter().map(|d| d.title.as_str()).collect();
        assert_eq!(titles, ["a", "b", "big"]);
        // a (1) + b (2) + big.dcx, whose pages are now counted when listed.
        assert_eq!(listing.known_pages(), 4);

        listing.sort(SortKey::Size, SortOrder::Descending);
        assert_eq!(listing.documents[0].title, "b");

        let summary = summarize_folder(root.path(), 2);
        assert_eq!(
            (summary.documents, summary.folders, summary.preview.len()),
            (3, 2, 2)
        );

        let resolved = super::resolve_document(&root.path().join("b.002")).unwrap();
        assert_eq!(resolved.title, "b");
        assert_eq!(resolved.files().len(), 2);
    }

    #[test]
    fn missing_folder_is_an_error() {
        let root = tempfile::tempdir().unwrap();
        assert!(list_folder(&root.path().join("nope")).is_err());
        let nested = root.path().join("magazine").join("2000").join("march");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("p.001"), b"x").unwrap();
        let borrowed = summarize_folder(&root.path().join("magazine"), 3);
        assert_eq!(
            (borrowed.documents, borrowed.preview.len()),
            (0, 1),
            "previews come from subfolders"
        );
        assert_eq!(summarize_folder(&root.path().join("nope"), 3).documents, 0);
    }
}
