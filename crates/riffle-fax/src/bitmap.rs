//! Packed one-bit-per-pixel page images and grayscale rendering.

use crate::error::FaxError;
use crate::rect::Rect;

/// A bilevel image, one bit per pixel, rows packed MSB-first.
///
/// A set bit is a black pixel. Each row occupies [`Bitmap::stride`] bytes;
/// the unused low bits of a row's last byte are always zero.
#[derive(Clone, PartialEq, Eq)]
pub struct Bitmap {
    width: u32,
    height: u32,
    stride: usize,
    data: Vec<u8>,
}

impl std::fmt::Debug for Bitmap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Bitmap")
            .field("width", &self.width)
            .field("height", &self.height)
            .finish_non_exhaustive()
    }
}

/// An 8-bit grayscale image (0 = black, 255 = white), rows tightly packed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrayImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// `width * height` luminance samples, row-major.
    pub pixels: Vec<u8>,
}

/// Largest accepted dimension, far above any real fax page; guards
/// allocations against corrupt headers.
pub const MAX_DIMENSION: u32 = 32_768;

impl Bitmap {
    /// Creates an all-white bitmap.
    ///
    /// # Errors
    /// Returns [`FaxError::InvalidDimensions`] when either side is zero or
    /// exceeds [`MAX_DIMENSION`].
    pub fn new(width: u32, height: u32) -> Result<Self, FaxError> {
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(FaxError::InvalidDimensions { width, height });
        }
        let invalid = FaxError::InvalidDimensions { width, height };
        let stride = usize::try_from(width.div_ceil(8)).map_err(|_overflow| invalid.clone())?;
        let rows = usize::try_from(height).map_err(|_overflow| invalid.clone())?;
        let bytes = stride.checked_mul(rows).ok_or(invalid)?;
        Ok(Self {
            width,
            height,
            stride,
            data: vec![0; bytes],
        })
    }

    /// Wraps rows already packed in this type's layout (MSB-first, set bit
    /// = black, [`Bitmap::stride`] bytes per row). Padding bits past the
    /// width are cleared.
    ///
    /// # Errors
    /// [`FaxError::InvalidDimensions`] as for [`Bitmap::new`], and
    /// [`FaxError::BufferSize`] when `data` is not `stride * height` bytes.
    pub fn from_packed(width: u32, height: u32, data: Vec<u8>) -> Result<Self, FaxError> {
        let mut bitmap = Self::new(width, height)?;
        if data.len() != bitmap.data.len() {
            return Err(FaxError::BufferSize {
                expected: bitmap.data.len(),
                found: data.len(),
            });
        }
        bitmap.data = data;
        bitmap.clear_padding();
        Ok(bitmap)
    }

    /// The whole page as a rectangle at the origin.
    #[must_use]
    pub const fn bounds(&self) -> Rect {
        Rect {
            x: 0,
            y: 0,
            width: self.width,
            height: self.height,
        }
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Bytes per packed row.
    #[must_use]
    pub const fn stride(&self) -> usize {
        self.stride
    }

    /// The packed rows, `stride * height` bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    /// One packed row, or `None` when `y` is out of range.
    #[must_use]
    pub fn row(&self, y: u32) -> Option<&[u8]> {
        let start = usize::try_from(y).ok()?.checked_mul(self.stride)?;
        self.data.get(start..start.checked_add(self.stride)?)
    }

    fn row_mut(&mut self, y: u32) -> Option<&mut [u8]> {
        let start = usize::try_from(y).ok()?.checked_mul(self.stride)?;
        let end = start.checked_add(self.stride)?;
        self.data.get_mut(start..end)
    }

    /// Whether the pixel at (`x`, `y`) is black; out-of-range reads are white.
    #[must_use]
    pub fn is_black(&self, x: u32, y: u32) -> bool {
        if x >= self.width {
            return false;
        }
        let Some(row) = self.row(y) else { return false };
        let Ok(index) = usize::try_from(x / 8) else {
            return false;
        };
        row.get(index)
            .is_some_and(|byte| byte & (0x80 >> (x % 8)) != 0)
    }

    /// Paints black pixels `[start, end)` of row `y`, clamped to the width.
    pub(crate) fn fill_black(&mut self, y: u32, start: u32, end: u32) {
        let end = end.min(self.width);
        if start >= end {
            return;
        }
        let Some(row) = self.row_mut(y) else { return };
        let Some(span) = ByteSpan::new(usize_from(start), usize_from(end)) else {
            return;
        };
        if span.first == span.last {
            if let Some(byte) = row.get_mut(span.first) {
                *byte |= span.head & span.tail;
            }
            return;
        }
        if let Some(byte) = row.get_mut(span.first) {
            *byte |= span.head;
        }
        if let Some(middle) = row.get_mut(span.middle()) {
            middle.fill(0xFF);
        }
        if let Some(byte) = row.get_mut(span.last) {
            *byte |= span.tail;
        }
    }

    /// Writes a packed row stored with 1 = white (PCX convention), inverting
    /// it and keeping the padding bits past the width white.
    pub(crate) fn write_row_inverted(&mut self, y: u32, packed: &[u8]) {
        let width = self.width;
        let Some(row) = self.row_mut(y) else { return };
        for (target, &source) in row.iter_mut().zip(packed) {
            *target = !source;
        }
        if let Some(last) = row.last_mut() {
            *last &= padding_mask(width);
        }
    }

    /// Zeroes the bits past the width in every row's last byte.
    fn clear_padding(&mut self) {
        let mask = padding_mask(self.width);
        if mask == u8::MAX {
            return;
        }
        for row in self.data.chunks_exact_mut(self.stride.max(1)) {
            if let Some(last) = row.last_mut() {
                *last &= mask;
            }
        }
    }

    /// Copies row `source` over row `target` (used to conceal damaged lines).
    pub(crate) fn copy_row(&mut self, source: u32, target: u32) {
        let (Some(from), Some(to)) = (
            usize::try_from(source)
                .ok()
                .and_then(|y| y.checked_mul(self.stride)),
            usize::try_from(target)
                .ok()
                .and_then(|y| y.checked_mul(self.stride)),
        ) else {
            return;
        };
        if from.saturating_add(self.stride) <= self.data.len()
            && to.saturating_add(self.stride) <= self.data.len()
        {
            self.data
                .copy_within(from..from.saturating_add(self.stride), to);
        }
    }

    /// Number of black pixels in the whole image.
    #[must_use]
    pub fn black_pixel_count(&self) -> u64 {
        self.data
            .iter()
            .map(|byte| u64::from(byte.count_ones()))
            .sum()
    }

    /// Copies the pixels inside `rect` (clamped to the page) into a new
    /// bitmap whose origin is the rectangle's top-left corner.
    ///
    /// # Errors
    /// [`FaxError::InvalidDimensions`] when the clamped rectangle is empty.
    pub fn crop(&self, rect: Rect) -> Result<Self, FaxError> {
        let area = rect.intersection(self.bounds());
        let mut cropped = Self::new(area.width, area.height)?;
        let first_byte = usize_from(area.x / 8);
        let shift = area.x % 8;
        let mask = padding_mask(area.width);
        let stride = cropped.stride.max(1);
        for (target, y) in cropped
            .data
            .chunks_exact_mut(stride)
            .zip(area.y..area.bottom())
        {
            let Some(source) = self.row(y).and_then(|row| row.get(first_byte..)) else {
                continue;
            };
            shift_left_into(source, shift, target);
            if let Some(last) = target.last_mut() {
                *last &= mask;
            }
        }
        Ok(cropped)
    }

    /// The page turned by 180 degrees (rows reversed, each row mirrored).
    ///
    /// Works on whole bytes: each row's bytes are reversed and bit-reversed,
    /// then shifted left past the padding bits so the result keeps the
    /// packed layout with zero padding.
    #[must_use]
    pub fn rotate_180(&self) -> Self {
        let stride = self.stride.max(1);
        let mut rotated = Self {
            data: vec![0; self.data.len()],
            ..*self
        };
        // Padding bits in each row's last byte; they lead after mirroring.
        let padding = 8_u32.wrapping_sub(self.width % 8) % 8;
        let mut mirrored = vec![0_u8; stride];
        for (target, source) in rotated
            .data
            .chunks_exact_mut(stride)
            .zip(self.data.chunks_exact(stride).rev())
        {
            for (out, &byte) in mirrored.iter_mut().zip(source.iter().rev()) {
                *out = byte.reverse_bits();
            }
            shift_left_into(&mirrored, padding, target);
        }
        rotated
    }

    /// Renders only `rect` (clamped to the page) as grayscale with area
    /// averaging, scaled to fit inside `max_width` x `max_height` while
    /// keeping its aspect ratio. The region is never enlarged. An empty
    /// region renders as a single white pixel.
    #[must_use]
    pub fn render_gray_region(&self, rect: Rect, max_width: u32, max_height: u32) -> GrayImage {
        let area = rect.intersection(self.bounds());
        if area.is_empty() {
            return GrayImage {
                width: 1,
                height: 1,
                pixels: vec![u8::MAX],
            };
        }
        let source_width = f64::from(area.width);
        let source_height = f64::from(area.height);
        let scale = (f64::from(max_width.max(1)) / source_width)
            .min(f64::from(max_height.max(1)) / source_height)
            .min(1.0);
        let width = to_dimension(source_width * scale);
        let height = to_dimension(source_height * scale);
        self.resample_area(area, width, height)
    }

    /// Renders the page as grayscale with area averaging, scaled to fit
    /// inside `max_width` x `max_height` while keeping the aspect ratio
    /// (after applying `aspect`, the vertical stretch factor for
    /// non-square fax pixels). The image is never enlarged.
    ///
    /// Area averaging turns dense bilevel detail (staff lines, tab digits)
    /// into anti-aliased gray instead of dropping it, which keeps small
    /// previews legible.
    #[must_use]
    pub fn render_gray(&self, max_width: u32, max_height: u32, aspect: f64) -> GrayImage {
        let aspect = if aspect.is_finite() && aspect > 0.0 {
            aspect
        } else {
            1.0
        };
        let source_width = f64::from(self.width);
        let source_height = f64::from(self.height) * aspect;
        let scale = (f64::from(max_width.max(1)) / source_width)
            .min(f64::from(max_height.max(1)) / source_height)
            .min(1.0);
        let width = to_dimension(source_width * scale);
        let height = to_dimension(source_height * scale);
        self.resample(width, height)
    }

    /// Area-averaging resample to exactly `width` x `height`.
    #[must_use]
    pub fn resample(&self, width: u32, height: u32) -> GrayImage {
        self.resample_area(self.bounds(), width, height)
    }

    /// Area-averaging resample of `region` (non-empty, inside the page) to
    /// exactly `width` x `height`.
    fn resample_area(&self, region: Rect, width: u32, height: u32) -> GrayImage {
        let width = width.clamp(1, MAX_DIMENSION);
        let height = height.clamp(1, MAX_DIMENSION);
        let columns: Vec<(u32, u32)> = (0..width)
            .map(|x| offset(span(x, width, region.width), region.x))
            .collect();
        let mut black = vec![0_u32; columns.len()];
        let mut pixels = Vec::with_capacity(columns.len().saturating_mul(usize_from(height)));
        for out_y in 0..height {
            let (top, bottom) = offset(span(out_y, height, region.height), region.y);
            black.fill(0);
            for y in top..bottom {
                let Some(row) = self.row(y) else { continue };
                for (count, &(left, right)) in black.iter_mut().zip(&columns) {
                    *count = count.saturating_add(count_black(row, left, right));
                }
            }
            let rows = u64::from(bottom.saturating_sub(top));
            for (&count, &(left, right)) in black.iter().zip(&columns) {
                let area = u64::from(right.saturating_sub(left)).saturating_mul(rows);
                let white = area
                    .saturating_sub(u64::from(count))
                    .saturating_mul(255)
                    .checked_div(area)
                    .unwrap_or(255);
                pixels.push(u8::try_from(white).unwrap_or(u8::MAX));
            }
        }
        GrayImage {
            width,
            height,
            pixels,
        }
    }
}

/// Source range `[start, end)` covered by output index `index`.
fn span(index: u32, output: u32, input: u32) -> (u32, u32) {
    let scale = |value: u32| -> u32 {
        let scaled = u64::from(value)
            .saturating_mul(u64::from(input))
            .checked_div(u64::from(output))
            .unwrap_or(0);
        u32::try_from(scaled).unwrap_or(input)
    };
    let start = scale(index);
    let end = scale(index.saturating_add(1))
        .max(start.saturating_add(1))
        .min(input.max(1));
    (start.min(end.saturating_sub(1)), end)
}

/// Moves a source range by `by` pixels.
const fn offset((start, end): (u32, u32), by: u32) -> (u32, u32) {
    (start.saturating_add(by), end.saturating_add(by))
}

/// Mask keeping the bits of a row's last byte that lie inside `width`.
fn padding_mask(width: u32) -> u8 {
    match width % 8 {
        0 => u8::MAX,
        used => u8::MAX
            .checked_shl(8_u32.saturating_sub(used))
            .unwrap_or(u8::MAX),
    }
}

/// Shifts packed bits left by `shift` (< 8) bits:
/// `target[i] = source[i] << shift | source[i + 1] >> (8 - shift)`.
/// Bytes past the end of `source` read as white.
fn shift_left_into(source: &[u8], shift: u32, target: &mut [u8]) {
    let following = source.iter().skip(1).copied().chain(std::iter::repeat(0));
    let carry_shift = 8_u32.saturating_sub(shift);
    for ((out, &current), next) in target.iter_mut().zip(source).zip(following) {
        *out = current.checked_shl(shift).unwrap_or(0) | next.checked_shr(carry_shift).unwrap_or(0);
    }
}

/// Counts set bits in `[left, right)` of a packed row.
fn count_black(row: &[u8], left: u32, right: u32) -> u32 {
    let Some(span) = ByteSpan::new(usize_from(left), usize_from(right)) else {
        return 0;
    };
    let byte = |index: usize| row.get(index).copied().unwrap_or(0);
    if span.first == span.last {
        return (byte(span.first) & span.head & span.tail).count_ones();
    }
    let middle: u32 = row.get(span.middle()).map_or(0, |bytes| {
        bytes.iter().map(|value| value.count_ones()).sum()
    });
    (byte(span.first) & span.head)
        .count_ones()
        .saturating_add(middle)
        .saturating_add((byte(span.last) & span.tail).count_ones())
}

/// The bytes of a packed row covering pixels `[start, end)`, with masks
/// selecting the covered bits of the first and last byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ByteSpan {
    first: usize,
    last: usize,
    head: u8,
    tail: u8,
}

impl ByteSpan {
    /// `None` when the pixel range is empty.
    fn new(start: usize, end: usize) -> Option<Self> {
        let last_pixel = end.checked_sub(1).filter(|&last| last >= start)?;
        Some(Self {
            first: start / 8,
            last: last_pixel / 8,
            head: 0xFF_u8 >> (start % 8),
            tail: 0xFF_u8 << (7_usize.checked_sub(last_pixel % 8)?),
        })
    }

    /// Whole bytes strictly between the first and last byte.
    const fn middle(self) -> std::ops::Range<usize> {
        self.first.saturating_add(1)..self.last
    }
}

fn usize_from(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the only float-to-int conversion; value is clamped into 1..=MAX_DIMENSION first"
)]
fn to_dimension(value: f64) -> u32 {
    value.round().clamp(1.0, f64::from(MAX_DIMENSION)) as u32
}

#[cfg(test)]
mod tests {
    use super::{Bitmap, count_black};
    use crate::error::FaxError;
    use crate::rect::Rect;

    /// A deterministic, irregular test pattern.
    fn pattern(width: u32, height: u32) -> Bitmap {
        let mut bitmap = Bitmap::new(width, height).unwrap();
        for y in 0..height {
            let start = y
                .wrapping_mul(7)
                .wrapping_add(3)
                .checked_rem(width)
                .unwrap_or(0);
            bitmap.fill_black(y, start, start.wrapping_add(y % 5).wrapping_add(1));
            bitmap.fill_black(y, 0, y % 3);
        }
        bitmap
    }

    fn pixels(bitmap: &Bitmap) -> Vec<(u32, u32)> {
        (0..bitmap.height())
            .flat_map(|y| (0..bitmap.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| bitmap.is_black(x, y))
            .collect()
    }

    #[test]
    fn rejects_empty_and_huge_dimensions() {
        assert!(Bitmap::new(0, 10).is_err());
        assert!(Bitmap::new(10, 40_000).is_err());
    }

    #[test]
    fn fill_black_sets_exact_bits() {
        let mut bitmap = Bitmap::new(20, 1).unwrap();
        bitmap.fill_black(0, 3, 13);
        let set: Vec<u32> = (0..20).filter(|&x| bitmap.is_black(x, 0)).collect();
        assert_eq!(set, (3..13).collect::<Vec<_>>());
        assert_eq!(bitmap.row(0), Some(&[0b0001_1111, 0b1111_1000, 0][..]));
    }

    #[test]
    fn fill_black_clamps_to_width() {
        let mut bitmap = Bitmap::new(10, 1).unwrap();
        bitmap.fill_black(0, 8, 100);
        assert_eq!(bitmap.row(0), Some(&[0, 0b1100_0000][..]));
    }

    #[test]
    fn counts_bits_in_ranges() {
        let row = [0xFF, 0x0F, 0xF0];
        assert_eq!(count_black(&row, 0, 24), 16);
        assert_eq!(count_black(&row, 4, 12), 4);
        assert_eq!(count_black(&row, 12, 20), 8);
        assert_eq!(count_black(&row, 5, 5), 0);
    }

    #[test]
    fn resample_averages_area() {
        let mut bitmap = Bitmap::new(4, 4).unwrap();
        bitmap.fill_black(0, 0, 2);
        bitmap.fill_black(1, 0, 2);
        let gray = bitmap.resample(2, 2);
        assert_eq!(gray.pixels, vec![0, 255, 255, 255]);
        let half = bitmap.resample(1, 1);
        assert_eq!(half.pixels, vec![191]);
    }

    #[test]
    fn render_gray_keeps_aspect_and_never_enlarges() {
        let bitmap = Bitmap::new(1000, 2000).unwrap();
        let fitted = bitmap.render_gray(100, 100, 1.0);
        assert_eq!((fitted.width, fitted.height), (50, 100));
        let original = bitmap.render_gray(5000, 5000, 1.0);
        assert_eq!((original.width, original.height), (1000, 2000));
    }

    #[test]
    fn from_packed_checks_length_and_clears_padding() {
        let bitmap = Bitmap::from_packed(10, 1, vec![0xFF, 0xFF]).unwrap();
        assert_eq!(
            bitmap.row(0),
            Some(&[0xFF, 0b1100_0000][..]),
            "padding cleared"
        );
        assert_eq!(
            Bitmap::from_packed(10, 2, vec![0; 3]),
            Err(FaxError::BufferSize {
                expected: 4,
                found: 3
            }),
            "short buffer rejected"
        );
    }

    #[test]
    fn crop_matches_per_pixel_copy() {
        let page = pattern(37, 23);
        for rect in [
            Rect::new(0, 0, 37, 23),
            Rect::new(3, 2, 17, 9),
            Rect::new(9, 5, 8, 4),
            Rect::new(30, 20, 50, 50),
        ] {
            let cropped = page.crop(rect).unwrap();
            let area = rect.intersection(page.bounds());
            assert_eq!(
                (cropped.width(), cropped.height()),
                (area.width, area.height),
                "{rect:?}"
            );
            for y in 0..area.height {
                for x in 0..area.width {
                    assert_eq!(
                        cropped.is_black(x, y),
                        page.is_black(x + area.x, y + area.y),
                        "{rect:?} at ({x}, {y})"
                    );
                }
                let last = *cropped.row(y).unwrap().last().unwrap();
                let used = area.width % 8;
                if used != 0 {
                    assert_eq!(last & (0xFF >> used), 0, "{rect:?} padding of row {y}");
                }
            }
        }
    }

    #[test]
    fn crop_rejects_empty_regions() {
        let page = pattern(16, 16);
        assert!(
            page.crop(Rect::new(20, 0, 5, 5)).is_err(),
            "outside the page"
        );
        assert!(page.crop(Rect::new(2, 2, 0, 5)).is_err(), "zero width");
    }

    #[test]
    fn rotate_180_mirrors_every_pixel_and_round_trips() {
        for width in [1, 7, 8, 9, 37, 64] {
            let page = pattern(width, 11);
            let rotated = page.rotate_180();
            for y in 0..11 {
                for x in 0..width {
                    assert_eq!(
                        rotated.is_black(width - 1 - x, 10 - y),
                        page.is_black(x, y),
                        "width {width} at ({x}, {y})"
                    );
                }
            }
            assert_eq!(
                rotated.black_pixel_count(),
                page.black_pixel_count(),
                "width {width}"
            );
            assert_eq!(rotated.rotate_180(), page, "round trip at width {width}");
        }
    }

    #[test]
    fn render_gray_region_averages_only_the_region() {
        let mut page = Bitmap::new(8, 8).unwrap();
        for y in 4..8 {
            page.fill_black(y, 4, 8);
        }
        let black = page.render_gray_region(Rect::new(4, 4, 4, 4), 100, 100);
        assert_eq!((black.width, black.height), (4, 4), "never enlarged");
        assert!(
            black.pixels.iter().all(|&value| value == 0),
            "region is all black"
        );
        let half = page.render_gray_region(Rect::new(2, 4, 4, 4), 1, 1);
        assert_eq!(half.pixels, vec![127], "half black region");
        let fitted = page.render_gray_region(Rect::new(0, 0, 8, 4), 2, 2);
        assert_eq!((fitted.width, fitted.height), (2, 1), "keeps aspect ratio");
        let empty = page.render_gray_region(Rect::new(9, 9, 4, 4), 10, 10);
        assert_eq!(empty.pixels, vec![255], "empty region renders white");
        assert_eq!(
            page.render_gray_region(page.bounds(), 3, 3),
            page.render_gray(3, 3, 1.0),
            "full page"
        );
    }

    #[test]
    fn pattern_has_ink() {
        assert!(
            !pixels(&pattern(9, 9)).is_empty(),
            "test pattern is not blank"
        );
    }
}
