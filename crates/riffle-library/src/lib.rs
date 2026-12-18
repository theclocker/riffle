//! Riffle's domain model, independent of any UI toolkit.
//!
//! - [`document`]: what a tab document is (a fax file, or a Hayes `.001`,
//!   `.002`, … sibling set) and how its pages are decoded.
//! - [`scan`]: listing a folder into subfolders and documents.
//! - [`search`]: fuzzy file-name search across a library.
//! - [`history`]: browser-style back/forward navigation.
//! - [`settings`]: persisted preferences, libraries, favourites, recents.
//! - [`thumbnails`]: an on-disk cache of rendered page previews.

#![forbid(unsafe_code)]

pub mod document;
pub mod error;
pub mod history;
pub mod natural;
pub mod raster;
pub mod scan;
pub mod search;
pub mod settings;
pub mod thumbnails;

pub use document::{Document, DocumentKind, PageRef, Preparation, prepare_page};
pub use error::LibraryError;
pub use history::{History, Route, ViewState};
pub use scan::{
    FolderEntry, FolderListing, FolderSummary, SortKey, SortOrder, list_folder, resolve_document,
    summarize_folder,
};
pub use settings::Settings;
