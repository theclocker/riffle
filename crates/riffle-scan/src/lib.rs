//! Geometry analysis for scanned 1-bit pages: the useful content box, the
//! skew angle and whether the page was scanned upside down.
//!
//! The analysis is non-destructive: it reads a decoded
//! [`riffle_fax::Bitmap`] and returns rectangles and angles for the viewer
//! to apply (crop with [`Bitmap::crop`] or render with
//! [`Bitmap::render_gray_region`], flip with [`Bitmap::rotate_180`]).
//!
//! ```no_run
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let bytes = std::fs::read("page.001")?;
//! let page = riffle_fax::FaxDocument::parse(&bytes)?.decode_page(0)?.bitmap;
//! let geometry = riffle_scan::analyze_page(&page);
//! let preview = page.render_gray_region(geometry.content, 400, 400);
//! # let _ = preview;
//! # Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]

mod components;
mod crop;
mod num;
mod orientation;
mod runs;
mod skew;
#[cfg(test)]
mod testing;

pub use crop::content_bounds;
pub use orientation::{Orientation, detect_orientation};
pub use riffle_fax::{Bitmap, Rect};
pub use skew::{Skew, SkewOptions, detect_skew};

/// Everything the viewer needs to present a scanned page cleanly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    /// The useful content box (see [`content_bounds`]).
    pub content: Rect,
    /// Skew measured inside `content` with [`SkewOptions::default`], or
    /// `None` when no reliable angle was found.
    pub skew: Option<Skew>,
    /// Whether the page was scanned upright or upside down.
    pub orientation: Orientation,
}

/// Analyses one page: content box, then skew and orientation inside it.
///
/// Takes a few milliseconds for a 1728 x 2300 px fax page in a release
/// build; run it off the UI thread and cache the result per page.
#[must_use]
pub fn analyze_page(page: &Bitmap) -> PageGeometry {
    let content = content_bounds(page);
    let skew = detect_skew(page, content, &SkewOptions::default());
    let degrees = skew.map_or(0.0, |skew| f64::from(skew.degrees));
    let orientation = orientation::Votes::gather(page, content, degrees).verdict();
    PageGeometry {
        content,
        skew,
        orientation,
    }
}

#[cfg(test)]
mod tests {
    use super::{Orientation, analyze_page};
    use crate::testing::staff_page;

    #[test]
    fn analyzes_a_synthetic_staff_page() {
        let page = staff_page(1400, 1800, 0.7, true);
        let geometry = analyze_page(&page);
        assert!(
            page.bounds().contains_rect(geometry.content),
            "{geometry:?}"
        );
        let skew = geometry.skew.unwrap();
        assert!((skew.degrees - 0.7).abs() < 0.05, "{geometry:?}");
        assert_eq!(geometry.orientation, Orientation::Upright, "{geometry:?}");
        let flipped = analyze_page(&page.rotate_180());
        assert_eq!(flipped.orientation, Orientation::UpsideDown, "{flipped:?}");
    }
}
