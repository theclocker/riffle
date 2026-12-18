//! Persisted preferences, libraries, favourites and reading progress.
//!
//! Stored as TOML. Unknown or missing fields fall back to defaults so the
//! file survives upgrades and hand edits; a corrupt file is reported, never
//! silently overwritten.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::LibraryError;
use crate::scan::{SortKey, SortOrder};

/// Recently opened documents kept for Home and Recent.
const MAX_RECENTS: usize = 50;

/// Light/dark preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ThemeMode {
    /// Follow the operating system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// The neutral background around a page in the reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Surround {
    /// Pick Paper in light mode and Studio grey in dark mode.
    #[default]
    Auto,
    /// Light neutral grey.
    Paper,
    /// Mid-dark neutral grey.
    Studio,
    /// Near black.
    Ink,
}

/// How a page is fitted when a document opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum FitMode {
    /// The whole page is visible.
    #[default]
    Page,
    /// The page fills the width; scroll vertically.
    Width,
}

/// How the reader lays pages out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ReaderLayout {
    /// One page at a time.
    #[default]
    Single,
    /// Two pages side by side, like an open magazine.
    Spread,
    /// Every page in one column; scroll down through them.
    Vertical,
    /// Every page in one row; scroll sideways through them.
    Horizontal,
}

impl ReaderLayout {
    /// Every layout, in menu order.
    pub const ALL: [Self; 4] = [Self::Single, Self::Spread, Self::Vertical, Self::Horizontal];

    /// Whether pages scroll continuously instead of turning.
    #[must_use]
    pub const fn is_continuous(self) -> bool {
        matches!(self, Self::Vertical | Self::Horizontal)
    }

    /// The menu label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Single => "Single page",
            Self::Spread => "Two pages",
            Self::Vertical => "Continuous, vertical",
            Self::Horizontal => "Continuous, horizontal",
        }
    }
}

/// Grid or list presentation of a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ViewMode {
    /// Thumbnail grid.
    #[default]
    Grid,
    /// Compact rows.
    List,
}

/// Per-document reading state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentDocument {
    /// Document identity (first file).
    pub path: PathBuf,
    /// Zero-based page last shown.
    pub page: usize,
    /// Pages in the document when last opened.
    pub page_count: usize,
    /// Seconds since the Unix epoch when last opened.
    pub opened_at: u64,
}

/// Rotation applied to a document's pages, in quarter turns clockwise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRotation {
    /// Document identity (first file).
    pub path: PathBuf,
    /// Quarter turns clockwise, 0..=3.
    pub quarter_turns: u8,
}

/// Everything Riffle remembers between runs.
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent on/off user preferences, not a state machine"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Library root folders shown in the sidebar.
    pub libraries: Vec<PathBuf>,
    /// Pinned folders, in the user's order.
    pub pinned: Vec<PathBuf>,
    /// Starred documents.
    pub favorites: Vec<PathBuf>,
    /// Recently opened documents, newest first.
    pub recents: Vec<RecentDocument>,
    /// Non-destructive rotations.
    pub rotations: Vec<PageRotation>,
    /// Light/dark preference.
    pub theme: ThemeMode,
    /// Reader background.
    pub surround: Surround,
    /// Default fit when opening a document.
    pub fit: FitMode,
    /// Show pages inverted (white ink on black) for night practice.
    pub invert: bool,
    /// Trim scanner borders, lid shadows and neighbour-page slivers.
    pub crop_pages: bool,
    /// Turn pages scanned upside down the right way up.
    pub fix_orientation: bool,
    /// Settings from before the two cleanup switches were split; read once
    /// to carry the choice over, never written.
    #[serde(default, skip_serializing)]
    pub clean_pages: Option<bool>,
    /// How the reader lays pages out.
    pub reader_layout: ReaderLayout,
    /// Folder presentation.
    pub view_mode: ViewMode,
    /// Folder sort key.
    pub sort_key: SortKey,
    /// Folder sort direction.
    pub sort_order: SortOrder,
    /// Thumbnail height in logical pixels.
    pub thumbnail_size: u32,
    /// Whether the preview panel is open.
    pub show_preview: bool,
    /// Whether the sidebar is expanded.
    pub show_sidebar: bool,
    /// Whether the first-run tour has been finished or skipped.
    pub tour_seen: bool,
    /// Whether to look for a newer release on GitHub at startup.
    pub check_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            libraries: Vec::new(),
            pinned: Vec::new(),
            favorites: Vec::new(),
            recents: Vec::new(),
            rotations: Vec::new(),
            theme: ThemeMode::System,
            surround: Surround::Auto,
            fit: FitMode::Page,
            invert: false,
            crop_pages: true,
            fix_orientation: true,
            clean_pages: None,
            reader_layout: ReaderLayout::Single,
            view_mode: ViewMode::Grid,
            sort_key: SortKey::Name,
            sort_order: SortOrder::Ascending,
            thumbnail_size: Self::DEFAULT_THUMBNAIL,
            show_preview: true,
            show_sidebar: true,
            tour_seen: false,
            check_updates: true,
        }
    }
}

impl Settings {
    /// How pages are prepared for display and printing.
    #[must_use]
    pub const fn preparation(&self) -> crate::document::Preparation {
        crate::document::Preparation {
            crop: self.crop_pages,
            upright: self.fix_orientation,
        }
    }

    /// Smallest thumbnail height offered by the size slider.
    pub const MIN_THUMBNAIL: u32 = 120;
    /// Largest thumbnail height offered by the size slider.
    pub const MAX_THUMBNAIL: u32 = 360;
    /// Default thumbnail height.
    pub const DEFAULT_THUMBNAIL: u32 = 220;

    /// Loads settings from `path`; a missing file yields defaults.
    ///
    /// # Errors
    /// I/O errors other than "not found", or a malformed file.
    pub fn load(path: &Path) -> Result<Self, LibraryError> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(source) => return Err(LibraryError::io("reading", path, source)),
        };
        let mut settings: Self = toml::from_str(&text).map_err(|error| LibraryError::Settings {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
        if let Some(clean) = settings.clean_pages.take() {
            settings.crop_pages = clean;
            settings.fix_orientation = clean;
        }
        settings.thumbnail_size = settings
            .thumbnail_size
            .clamp(Self::MIN_THUMBNAIL, Self::MAX_THUMBNAIL);
        Ok(settings)
    }

    /// Saves atomically: writes a sibling temporary file, then renames it
    /// over the target so a crash never leaves a half-written file.
    ///
    /// # Errors
    /// Serialisation or I/O failures.
    pub fn save(&self, path: &Path) -> Result<(), LibraryError> {
        let text = toml::to_string_pretty(self).map_err(|error| LibraryError::Settings {
            path: path.to_path_buf(),
            message: error.to_string(),
        })?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|source| LibraryError::io("creating", parent, source))?;
        }
        let temporary = path.with_extension("toml.tmp");
        std::fs::write(&temporary, text)
            .map_err(|source| LibraryError::io("writing", &temporary, source))?;
        std::fs::rename(&temporary, path)
            .map_err(|source| LibraryError::io("replacing", path, source))
    }

    /// Adds a library root unless it, or a folder containing it, is present.
    /// Returns whether it was added.
    pub fn add_library(&mut self, folder: PathBuf) -> bool {
        if self.libraries.iter().any(|root| folder.starts_with(root)) {
            return false;
        }
        self.libraries.retain(|root| !root.starts_with(&folder));
        self.libraries.push(folder);
        true
    }

    /// Removes a library root and everything remembered inside it.
    pub fn remove_library(&mut self, folder: &Path) {
        self.libraries.retain(|root| root != folder);
        self.pinned.retain(|path| !path.starts_with(folder));
        self.favorites.retain(|path| !path.starts_with(folder));
        self.recents
            .retain(|recent| !recent.path.starts_with(folder));
        self.rotations
            .retain(|rotation| !rotation.path.starts_with(folder));
    }

    /// Toggles `path` in `list`, returning whether it is now present.
    fn toggle(list: &mut Vec<PathBuf>, path: &Path) -> bool {
        if let Some(index) = list.iter().position(|entry| entry == path) {
            list.remove(index);
            false
        } else {
            list.push(path.to_path_buf());
            true
        }
    }

    /// Stars or un-stars a document; returns the new state.
    pub fn toggle_favorite(&mut self, document: &Path) -> bool {
        Self::toggle(&mut self.favorites, document)
    }

    /// Pins or unpins a folder; returns the new state.
    pub fn toggle_pinned(&mut self, folder: &Path) -> bool {
        Self::toggle(&mut self.pinned, folder)
    }

    /// Whether a document is starred.
    #[must_use]
    pub fn is_favorite(&self, document: &Path) -> bool {
        self.favorites.iter().any(|path| path == document)
    }

    /// Whether a folder is pinned.
    #[must_use]
    pub fn is_pinned(&self, folder: &Path) -> bool {
        self.pinned.iter().any(|path| path == folder)
    }

    /// Records that a document is open at `page`, moving it to the front.
    pub fn record_reading(&mut self, document: &Path, page: usize, page_count: usize) {
        self.recents.retain(|recent| recent.path != document);
        self.recents.insert(
            0,
            RecentDocument {
                path: document.to_path_buf(),
                page,
                page_count,
                opened_at: now_seconds(),
            },
        );
        self.recents.truncate(MAX_RECENTS);
    }

    /// The page a document was last left on.
    #[must_use]
    pub fn last_page(&self, document: &Path) -> Option<usize> {
        self.recents
            .iter()
            .find(|recent| recent.path == document)
            .map(|recent| recent.page)
    }

    /// Quarter turns applied to a document.
    #[must_use]
    pub fn rotation(&self, document: &Path) -> u8 {
        self.rotations
            .iter()
            .find(|rotation| rotation.path == document)
            .map_or(0, |rotation| rotation.quarter_turns % 4)
    }

    /// Rotates a document by `quarter_turns` (negative = counter-clockwise).
    pub fn rotate(&mut self, document: &Path, quarter_turns: i8) {
        let current = i16::from(self.rotation(document));
        let next = u8::try_from((current + i16::from(quarter_turns)).rem_euclid(4)).unwrap_or(0);
        self.rotations.retain(|rotation| rotation.path != document);
        if next != 0 {
            self.rotations.push(PageRotation {
                path: document.to_path_buf(),
                quarter_turns: next,
            });
        }
    }
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod tests {
    use super::{Settings, ThemeMode};
    use std::path::{Path, PathBuf};

    #[test]
    fn old_cleanup_switch_carries_over() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("settings.toml");
        std::fs::write(&path, "clean_pages = false\n").unwrap();
        let settings = Settings::load(&path).unwrap();
        assert!(!settings.crop_pages && !settings.fix_orientation);
        settings.save(&path).unwrap();
        let written = std::fs::read_to_string(&path).unwrap();
        assert!(!written.contains("clean_pages"));
        assert!(written.contains("crop_pages = false"));
        // Without the old key the defaults apply.
        std::fs::write(&path, "").unwrap();
        let fresh = Settings::load(&path).unwrap();
        assert!(fresh.crop_pages && fresh.fix_orientation);
        assert_eq!(fresh.reader_layout, super::ReaderLayout::Single);
    }

    #[test]
    fn round_trips_through_toml() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("nested").join("settings.toml");
        let mut settings = Settings::default();
        settings.add_library(PathBuf::from("/music/tabs"));
        settings.theme = ThemeMode::Dark;
        settings.record_reading(Path::new("/music/tabs/a.001"), 2, 5);
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
    }

    #[test]
    fn missing_file_gives_defaults_and_partial_files_fill_in() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            Settings::load(&directory.path().join("none.toml")).unwrap(),
            Settings::default()
        );
        let path = directory.path().join("partial.toml");
        std::fs::write(&path, "invert = true\nthumbnail_size = 9999\n").unwrap();
        let loaded = Settings::load(&path).unwrap();
        assert!(loaded.invert);
        assert_eq!(loaded.thumbnail_size, Settings::MAX_THUMBNAIL);
    }

    #[test]
    fn corrupt_file_is_reported() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("bad.toml");
        std::fs::write(&path, "theme = [").unwrap();
        assert!(Settings::load(&path).is_err());
    }

    #[test]
    fn libraries_do_not_nest_and_removal_cleans_up() {
        let mut settings = Settings::default();
        assert!(settings.add_library(PathBuf::from("/a/b")));
        assert!(!settings.add_library(PathBuf::from("/a/b/c")));
        assert!(settings.add_library(PathBuf::from("/a")));
        assert_eq!(settings.libraries, [PathBuf::from("/a")]);
        settings.toggle_favorite(Path::new("/a/x.001"));
        settings.remove_library(Path::new("/a"));
        assert!(settings.favorites.is_empty() && settings.libraries.is_empty());
    }

    #[test]
    fn recents_and_rotation() {
        let mut settings = Settings::default();
        settings.record_reading(Path::new("a"), 1, 3);
        settings.record_reading(Path::new("b"), 0, 1);
        settings.record_reading(Path::new("a"), 2, 3);
        assert_eq!(settings.recents.len(), 2);
        assert_eq!(settings.recents[0].path, PathBuf::from("a"));
        assert_eq!(settings.last_page(Path::new("a")), Some(2));

        settings.rotate(Path::new("a"), -1);
        assert_eq!(settings.rotation(Path::new("a")), 3);
        settings.rotate(Path::new("a"), 1);
        assert_eq!(settings.rotation(Path::new("a")), 0);
        assert_eq!(settings.rotations, []);
    }
}
