//! Errors from library operations.

use std::path::PathBuf;

/// Everything that can fail while working with the user's library.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum LibraryError {
    /// A file or folder could not be read or written.
    #[error("{action} {path}: {source}")]
    Io {
        /// What was being attempted, e.g. "reading".
        action: &'static str,
        /// The path involved.
        path: PathBuf,
        /// The underlying error.
        #[source]
        source: std::io::Error,
    },
    /// A file is not a readable fax image.
    #[error("{path} is not a readable fax page: {source}")]
    Fax {
        /// The offending file.
        path: PathBuf,
        /// The decoder's reason.
        #[source]
        source: riffle_fax::FaxError,
    },
    /// An image or PDF file could not be read.
    #[error("{path} could not be opened: {message}")]
    Raster {
        /// The offending file.
        path: PathBuf,
        /// What went wrong.
        message: String,
    },
    /// The settings file exists but is malformed.
    #[error("settings file {path} is invalid: {message}")]
    Settings {
        /// The settings file.
        path: PathBuf,
        /// Parser message.
        message: String,
    },
    /// A thumbnail could not be encoded or decoded.
    #[error("thumbnail cache entry {path} is unusable: {message}")]
    Thumbnail {
        /// The cache file.
        path: PathBuf,
        /// What went wrong.
        message: String,
    },
}

impl LibraryError {
    /// Wraps an I/O error with the action and path it concerns.
    pub fn io(action: &'static str, path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            action,
            path: path.into(),
            source,
        }
    }
}
