//! Tab documents: which files make one up and how their pages are decoded.
//!
//! Hayes JT FAX stores one page per file and numbers the pages through the
//! extension (`song.001`, `song.002`, …). Riffle presents such a sibling set
//! as a single document. Every other format is one file per document.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use riffle_fax::{DecodeReport, DecodedPage, FaxDocument};

use crate::error::LibraryError;
use crate::natural;

/// The container format, as inferred from the file extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DocumentKind {
    /// Hayes JT FAX, `.001`–`.999`.
    Hayes,
    /// SciFAX, `.sci`.
    SciFax,
    /// Intel DCX, `.dcx` (may hold many pages).
    Dcx,
    /// Headerless G3, `.fax`.
    GenericFax,
    /// An ordinary image file (PNG, JPEG, TIFF, GIF, BMP, WebP), one page.
    Image,
    /// A PDF document.
    Pdf,
}

impl DocumentKind {
    /// Classifies a path by extension. For Hayes files the page number
    /// encoded in the extension is returned too.
    #[must_use]
    pub fn from_path(path: &Path) -> Option<(Self, u16)> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "sci" => Some((Self::SciFax, 1)),
            "dcx" => Some((Self::Dcx, 1)),
            "fax" => Some((Self::GenericFax, 1)),
            "pdf" => Some((Self::Pdf, 1)),
            "png" | "jpg" | "jpeg" | "tif" | "tiff" | "gif" | "bmp" | "webp" => {
                Some((Self::Image, 1))
            }
            digits if digits.len() == 3 && digits.bytes().all(|b| b.is_ascii_digit()) => digits
                .parse::<u16>()
                .ok()
                .filter(|&page| page > 0)
                .map(|page| (Self::Hayes, page)),
            _ => None,
        }
    }

    /// Whether this is one of the fax formats (as opposed to an image or
    /// PDF).
    #[must_use]
    pub const fn is_fax(self) -> bool {
        matches!(
            self,
            Self::Hayes | Self::SciFax | Self::Dcx | Self::GenericFax
        )
    }

    /// Short label for badges and the info panel.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hayes => "Hayes JT FAX",
            Self::SciFax => "SciFAX",
            Self::Dcx => "Intel DCX",
            Self::GenericFax => "G3 FAX",
            Self::Image => "Image",
            Self::Pdf => "PDF",
        }
    }
}

/// One page of a document: a file, and the page index inside that file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PageRef {
    /// The file holding the page.
    pub path: PathBuf,
    /// Zero-based page within the file (non-zero only for DCX).
    pub index: usize,
}

/// A tab document as shown in the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    /// Display title: the file stem.
    pub title: String,
    /// Container format.
    pub kind: DocumentKind,
    /// Member files, in page order. Never empty.
    files: Vec<PathBuf>,
    /// Most recent modification time of any member file.
    pub modified: Option<SystemTime>,
    /// Total size of the member files in bytes.
    pub size: u64,
    /// Pages counted when the document was found (PDF and DCX, whose page
    /// count lives inside the file); `None` if it could not be read.
    counted_pages: Option<usize>,
}

impl Document {
    /// The first file; also the document's stable identity.
    #[must_use]
    pub fn path(&self) -> &Path {
        self.files
            .first()
            .map_or_else(|| Path::new(""), PathBuf::as_path)
    }

    /// The member files in page order.
    #[must_use]
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Page count when it is known without reading the files
    /// (DCX files must be opened to count their pages).
    #[must_use]
    pub const fn known_page_count(&self) -> Option<usize> {
        match self.kind {
            DocumentKind::Dcx | DocumentKind::Pdf => self.counted_pages,
            DocumentKind::Hayes
            | DocumentKind::SciFax
            | DocumentKind::GenericFax
            | DocumentKind::Image => Some(self.files.len()),
        }
    }

    /// Lists every page, reading DCX page tables from disk.
    ///
    /// # Errors
    /// I/O or format errors while reading a DCX file.
    pub fn pages(&self) -> Result<Vec<PageRef>, LibraryError> {
        if self.kind == DocumentKind::Pdf {
            let mut pages = Vec::new();
            for path in &self.files {
                let count = crate::raster::pdf_page_count(path)?;
                pages.extend((0..count).map(|index| PageRef {
                    path: path.clone(),
                    index,
                }));
            }
            return Ok(pages);
        }
        if self.kind != DocumentKind::Dcx {
            return Ok(self
                .files
                .iter()
                .map(|path| PageRef {
                    path: path.clone(),
                    index: 0,
                })
                .collect());
        }
        let mut pages = Vec::new();
        for path in &self.files {
            let bytes = read(path)?;
            let count = FaxDocument::parse(&bytes)
                .map_err(|source| LibraryError::Fax {
                    path: path.clone(),
                    source,
                })?
                .page_count();
            pages.extend((0..count).map(|index| PageRef {
                path: path.clone(),
                index,
            }));
        }
        Ok(pages)
    }

    /// Builds a single-file document for `path`, if its extension is a
    /// fax format. Used when a file is opened directly.
    #[must_use]
    pub fn from_file(path: &Path) -> Option<Self> {
        let (kind, _) = DocumentKind::from_path(path)?;
        let metadata = std::fs::metadata(path).ok();
        Some(Self {
            title: title_of(path),
            kind,
            files: vec![path.to_path_buf()],
            modified: metadata.as_ref().and_then(|meta| meta.modified().ok()),
            size: metadata.map_or(0, |meta| meta.len()),
            counted_pages: count_pages(kind, path),
        })
    }
}

/// A fax file found while scanning, with the metadata grouping needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    /// Full path.
    pub path: PathBuf,
    /// Modification time, if the platform reports it.
    pub modified: Option<SystemTime>,
    /// Size in bytes.
    pub size: u64,
}

/// Groups fax files into documents: Hayes siblings sharing a stem become one
/// document ordered by page number; everything else stands alone. The result
/// is sorted naturally by title.
#[must_use]
pub fn group_documents(files: Vec<FoundFile>) -> Vec<Document> {
    let mut hayes: BTreeMap<PathBuf, Vec<(u16, FoundFile)>> = BTreeMap::new();
    let mut documents = Vec::new();
    for file in files {
        match DocumentKind::from_path(&file.path) {
            Some((DocumentKind::Hayes, page)) => {
                hayes
                    .entry(file.path.with_extension(""))
                    .or_default()
                    .push((page, file));
            }
            Some((kind, _)) => documents.push(Document {
                title: title_of(&file.path),
                kind,
                modified: file.modified,
                size: file.size,
                counted_pages: count_pages(kind, &file.path),
                files: vec![file.path],
            }),
            None => {}
        }
    }
    for (stem, mut pages) in hayes {
        pages.sort_by_key(|(page, _)| *page);
        documents.push(Document {
            title: title_of(&stem.with_extension("001")),
            kind: DocumentKind::Hayes,
            modified: pages.iter().filter_map(|(_, file)| file.modified).max(),
            size: pages.iter().map(|(_, file)| file.size).sum(),
            files: pages.into_iter().map(|(_, file)| file.path).collect(),
            counted_pages: None,
        });
    }
    documents.sort_by(|a, b| natural::compare(&a.title, &b.title));
    documents
}

/// White margin kept around the detected content, in scan pixels (2 mm).
const TRIM_MARGIN: u32 = 16;

/// How a page is prepared for display and printing. Both steps are
/// independent; the scan on disk is never modified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Preparation {
    /// Trim scanner borders, lid shadows and neighbour-page slivers away,
    /// keeping the content plus a small margin.
    pub crop: bool,
    /// Turn pages that were scanned upside down the right way up.
    pub upright: bool,
}

impl Preparation {
    /// Exactly as scanned.
    pub const ORIGINAL: Self = Self {
        crop: false,
        upright: false,
    };
    /// Cropped and turned upright.
    pub const CLEANED: Self = Self {
        crop: true,
        upright: true,
    };

    /// A compact code for cache keys: bit 0 crop, bit 1 upright.
    #[must_use]
    pub const fn code(self) -> u8 {
        let crop = if self.crop { 1 } else { 0 };
        let upright = if self.upright { 2 } else { 0 };
        crop | upright
    }
}

/// Decodes a page and applies `preparation`: trims it to its content (plus
/// a small margin) and/or turns it upright.
///
/// # Errors
/// I/O or decoding errors, as for [`decode_page`].
pub fn prepare_page(
    page: &PageRef,
    preparation: Preparation,
) -> Result<riffle_fax::Bitmap, LibraryError> {
    let bitmap = decode_page(page)?.bitmap;
    if preparation == Preparation::ORIGINAL {
        return Ok(bitmap);
    }
    let geometry = riffle_scan::analyze_page(&bitmap);
    let cropped = if preparation.crop {
        let content = pad(geometry.content, TRIM_MARGIN, &bitmap);
        bitmap.crop(content).unwrap_or(bitmap)
    } else {
        bitmap
    };
    // The orientation detector was built for (and tested on) 1990s fax
    // scans; clean digital pages can fool it, so only fax pages are turned.
    let is_fax = DocumentKind::from_path(&page.path).is_some_and(|(kind, _)| kind.is_fax());
    let upside_down =
        is_fax && matches!(geometry.orientation, riffle_scan::Orientation::UpsideDown);
    Ok(if preparation.upright && upside_down {
        cropped.rotate_180()
    } else {
        cropped
    })
}

/// Grows `rect` by `margin` on every side, clamped to the page.
fn pad(rect: riffle_fax::Rect, margin: u32, page: &riffle_fax::Bitmap) -> riffle_fax::Rect {
    let x = rect.x.saturating_sub(margin);
    let y = rect.y.saturating_sub(margin);
    let right = rect.right().saturating_add(margin).min(page.width());
    let bottom = rect.bottom().saturating_add(margin).min(page.height());
    riffle_fax::Rect::new(x, y, right.saturating_sub(x), bottom.saturating_sub(y))
}

/// Reads and decodes one page.
///
/// # Errors
/// I/O errors, or a [`LibraryError::Fax`] when the file cannot be decoded.
pub fn decode_page(page: &PageRef) -> Result<DecodedPage, LibraryError> {
    let raster = match DocumentKind::from_path(&page.path).map(|(kind, _)| kind) {
        Some(DocumentKind::Image) => Some(crate::raster::image_page(&page.path)?),
        Some(DocumentKind::Pdf) => Some(crate::raster::pdf_page(&page.path, page.index)?),
        _ => None,
    };
    if let Some(bitmap) = raster {
        return Ok(DecodedPage {
            bitmap,
            report: DecodeReport {
                bit_order: None,
                damaged_lines: 0,
                irregular_lines: 0,
            },
        });
    }
    let bytes = read(&page.path)?;
    FaxDocument::parse(&bytes)
        .and_then(|document| document.decode_page(page.index))
        .map_err(|source| LibraryError::Fax {
            path: page.path.clone(),
            source,
        })
}

/// Opens PDF and DCX files to count their pages; other kinds are one page
/// per file and need no reading.
fn count_pages(kind: DocumentKind, path: &Path) -> Option<usize> {
    match kind {
        DocumentKind::Pdf => crate::raster::pdf_page_count(path).ok(),
        DocumentKind::Dcx => {
            let bytes = read(path).ok()?;
            FaxDocument::parse(&bytes)
                .ok()
                .map(|document| document.page_count())
        }
        _ => None,
    }
}

fn read(path: &Path) -> Result<Vec<u8>, LibraryError> {
    std::fs::read(path).map_err(|source| LibraryError::io("reading", path, source))
}

fn title_of(path: &Path) -> String {
    path.file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::{DocumentKind, FoundFile, PageRef, group_documents};
    use std::path::{Path, PathBuf};

    fn found(path: &str) -> FoundFile {
        FoundFile {
            path: PathBuf::from(path),
            modified: None,
            size: 10,
        }
    }

    #[test]
    fn classifies_extensions() {
        assert_eq!(
            DocumentKind::from_path(Path::new("a/song.001")),
            Some((DocumentKind::Hayes, 1))
        );
        assert_eq!(
            DocumentKind::from_path(Path::new("song.012")),
            Some((DocumentKind::Hayes, 12))
        );
        assert_eq!(
            DocumentKind::from_path(Path::new("x.DCX")),
            Some((DocumentKind::Dcx, 1))
        );
        assert_eq!(DocumentKind::from_path(Path::new("x.000")), None);
        assert_eq!(
            DocumentKind::from_path(Path::new("x.PNG")),
            Some((DocumentKind::Image, 1))
        );
        assert_eq!(
            DocumentKind::from_path(Path::new("song.jpeg")),
            Some((DocumentKind::Image, 1))
        );
        assert_eq!(
            DocumentKind::from_path(Path::new("book.pdf")),
            Some((DocumentKind::Pdf, 1))
        );
        assert_eq!(DocumentKind::from_path(Path::new("notes.txt")), None);
        assert_eq!(DocumentKind::from_path(Path::new("x.svg")), None);
        assert_eq!(DocumentKind::from_path(Path::new("x.1a2")), None);
    }

    #[test]
    fn groups_hayes_siblings_in_page_order() {
        let documents = group_documents(vec![
            found("lib/song.002"),
            found("lib/song.001"),
            found("lib/10.001"),
            found("lib/2.001"),
            found("lib/cover.dcx"),
            found("lib/readme.txt"),
        ]);
        let titles: Vec<&str> = documents.iter().map(|doc| doc.title.as_str()).collect();
        assert_eq!(titles, ["2", "10", "cover", "song"]);
        let song = &documents[3];
        assert_eq!(
            song.files(),
            [PathBuf::from("lib/song.001"), PathBuf::from("lib/song.002")]
        );
        assert_eq!(song.known_page_count(), Some(2));
        assert_eq!(song.size, 20);
        assert_eq!(documents[2].known_page_count(), None);
    }

    #[test]
    fn cleaning_trims_borders_and_turns_pages_upright() {
        if !Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/1.001")).exists() {
            return;
        }
        let samples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
        let upright = PageRef {
            path: samples.join("1.001"),
            index: 0,
        };
        let original = super::prepare_page(&upright, super::Preparation::ORIGINAL).unwrap();
        let cleaned = super::prepare_page(&upright, super::Preparation::CLEANED).unwrap();
        assert!(cleaned.width() < original.width() && cleaned.height() < original.height());
        // Sample 2 is scanned upside down; cleaning must not lose its ink.
        let flipped = PageRef {
            path: samples.join("2.001"),
            index: 0,
        };
        assert!(
            super::prepare_page(&flipped, super::Preparation::CLEANED)
                .unwrap()
                .black_pixel_count()
                > 10_000
        );
    }
}
