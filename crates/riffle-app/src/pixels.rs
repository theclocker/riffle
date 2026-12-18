//! Bridges decoded pages to GPUI textures.
//!
//! GPUI draws `RenderImage`s, which hold BGRA frames. Pages arrive as 8-bit
//! grayscale (already area-averaged to the display size), so the conversion
//! is a cheap per-pixel expansion that also applies inversion for night
//! reading and quarter-turn rotation, keeping the decoded scan untouched.

use std::sync::Arc;

use gpui::RenderImage;
use image::{Frame, RgbaImage};
use riffle_fax::GrayImage;

/// How a page should be presented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Presentation {
    /// White ink on black.
    pub(crate) invert: bool,
    /// Clockwise quarter turns, 0..=3.
    pub(crate) quarter_turns: u8,
}

/// Converts a grayscale page into a GPU-ready BGRA image.
#[must_use]
pub(crate) fn to_render_image(
    gray: &GrayImage,
    presentation: Presentation,
) -> Option<Arc<RenderImage>> {
    let rotated = rotate(gray, presentation.quarter_turns);
    let mut bgra = Vec::with_capacity(rotated.pixels.len().saturating_mul(4));
    for &value in &rotated.pixels {
        let shade = if presentation.invert { !value } else { value };
        bgra.extend([shade, shade, shade, u8::MAX]);
    }
    let buffer = RgbaImage::from_raw(rotated.width, rotated.height, bgra)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
}

/// Rotates a grayscale image clockwise by `quarter_turns`.
#[must_use]
pub(crate) fn rotate(gray: &GrayImage, quarter_turns: u8) -> GrayImage {
    let turns = quarter_turns % 4;
    if turns == 0 {
        return gray.clone();
    }
    let (width, height) = (gray.width, gray.height);
    let (out_width, out_height) = if turns == 2 {
        (width, height)
    } else {
        (height, width)
    };
    let mut pixels = Vec::with_capacity(gray.pixels.len());
    for out_y in 0..out_height {
        for out_x in 0..out_width {
            let (x, y) = match turns {
                1 => (out_y, height.saturating_sub(1).saturating_sub(out_x)),
                2 => (
                    width.saturating_sub(1).saturating_sub(out_x),
                    height.saturating_sub(1).saturating_sub(out_y),
                ),
                _ => (width.saturating_sub(1).saturating_sub(out_y), out_x),
            };
            pixels.push(sample(gray, x, y));
        }
    }
    GrayImage {
        width: out_width,
        height: out_height,
        pixels,
    }
}

fn sample(gray: &GrayImage, x: u32, y: u32) -> u8 {
    let index = u64::from(y)
        .saturating_mul(u64::from(gray.width))
        .saturating_add(u64::from(x));
    usize::try_from(index)
        .ok()
        .and_then(|index| gray.pixels.get(index).copied())
        .unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::{Presentation, rotate, to_render_image};
    use riffle_fax::GrayImage;

    fn image() -> GrayImage {
        // 2 x 3:   1 2
        //          3 4
        //          5 6
        GrayImage {
            width: 2,
            height: 3,
            pixels: vec![1, 2, 3, 4, 5, 6],
        }
    }

    #[test]
    fn rotates_clockwise() {
        let quarter = rotate(&image(), 1);
        assert_eq!((quarter.width, quarter.height), (3, 2));
        assert_eq!(quarter.pixels, vec![5, 3, 1, 6, 4, 2]);
        assert_eq!(rotate(&image(), 2).pixels, vec![6, 5, 4, 3, 2, 1]);
        assert_eq!(rotate(&image(), 3).pixels, vec![2, 4, 6, 1, 3, 5]);
        assert_eq!(rotate(&image(), 4), image());
    }

    #[test]
    fn builds_bgra_frames_with_inversion() {
        let gray = GrayImage {
            width: 1,
            height: 1,
            pixels: vec![10],
        };
        let plain = to_render_image(&gray, Presentation::default()).unwrap();
        assert_eq!(plain.as_bytes(0), Some(&[10, 10, 10, 255][..]));
        let inverted = to_render_image(
            &gray,
            Presentation {
                invert: true,
                quarter_turns: 0,
            },
        )
        .unwrap();
        assert_eq!(inverted.as_bytes(0), Some(&[245, 245, 245, 255][..]));
    }
}
