//! Errors produced while reading fax files.

/// Everything that can go wrong while decoding a fax file.
#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
#[non_exhaustive]
pub enum FaxError {
    /// The data contains no recognisable fax page.
    #[error("not a recognised fax file")]
    UnrecognisedFormat,
    /// The bitstream holds no decodable scan line.
    #[error("no decodable scan lines found")]
    NoScanLines,
    /// A header declared impossible page dimensions.
    #[error("invalid page dimensions {width}x{height}")]
    InvalidDimensions {
        /// Declared width in pixels.
        width: u32,
        /// Declared height in pixels.
        height: u32,
    },
    /// A packed pixel buffer does not match the declared dimensions.
    #[error("pixel buffer holds {found} bytes, expected {expected}")]
    BufferSize {
        /// Bytes required (`stride * height`).
        expected: usize,
        /// Bytes supplied.
        found: usize,
    },
    /// A container header is shorter than its fixed size.
    #[error("file is truncated: needed {needed} bytes, found {found}")]
    Truncated {
        /// Bytes required.
        needed: usize,
        /// Bytes available.
        found: usize,
    },
    /// A multi-page container referenced a page that does not exist.
    #[error("page {index} does not exist (file has {count})")]
    PageOutOfRange {
        /// Requested zero-based page.
        index: usize,
        /// Pages in the file.
        count: usize,
    },
    /// Too many scan lines were damaged for the page to be trustworthy.
    #[error("{damaged} of {total} scan lines are damaged")]
    TooManyDamagedLines {
        /// Lines that failed to decode.
        damaged: u32,
        /// Lines found.
        total: u32,
    },
}
