//! Readers for the PC fax image formats handled by Ulead's 1995 `U32FAX.FIO`
//! plugin (Ulead iPhoto Plus 4.0), reimplemented from static analysis.
//!
//! The entry point is [`FaxDocument::parse`], which recognises the container,
//! lists its pages and decodes each page into a [`Bitmap`] on demand.
//!
//! ```no_run
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let bytes = std::fs::read("page.001")?;
//! let document = riffle_fax::FaxDocument::parse(&bytes)?;
//! let page = document.decode_page(0)?;
//! let preview = page.bitmap.render_gray(256, 256, document.aspect_ratio());
//! # let _ = preview;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
// Untrusted-input parser: every arithmetic step and cast must be explicit.
#![deny(clippy::arithmetic_side_effects, clippy::as_conversions)]

mod bitmap;
mod bits;
mod document;
mod error;
mod mh;
mod pcx;
mod rect;
mod tables;

pub use bitmap::{Bitmap, GrayImage, MAX_DIMENSION};
pub use bits::BitOrder;
pub use document::{FaxDocument, FaxFormat, Resolution};
pub use error::FaxError;
pub use mh::{DecodeOptions, DecodeReport, DecodedPage, decode_mh};
pub use rect::Rect;
