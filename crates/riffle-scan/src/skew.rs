//! Skew detection from projection profiles of a vertically sheared page.
//!
//! Instead of rotating the page for every candidate angle, each packed
//! cell (a group of bytes in one row) is projected onto the row axis at
//! `y - (x - centre) * tan(angle)`. That is the profile Leptonica's
//! `pixFindSkew` and `ScanTailor`'s `SkewFinder` get from a vertical shear.
//! Profiles are scored with Postl's criterion, the sum of squared
//! differences of adjacent bins: it peaks sharply when staff and text lines
//! fall into single bins.
//!
//! Sign convention (image coordinates, y grows downwards): a positive angle
//! means lines descend to the right, i.e. the content is turned clockwise on
//! screen. Rotating by `-degrees` deskews the page.

use riffle_fax::{Bitmap, Rect};

use crate::num::{count_to_f64, floor_to_u32, to_f32, to_usize};

/// A detected skew angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skew {
    /// Degrees; positive means the content is turned clockwise on screen.
    /// Deskew by rotating `-degrees`.
    pub degrees: f32,
    /// Best coarse score divided by the mean coarse score, minus one
    /// (`ScanTailor`'s measure). Values of 2 and above are trustworthy.
    pub confidence: f32,
}

/// Search parameters for [`detect_skew`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkewOptions {
    /// Search range `[-max_degrees, +max_degrees]`.
    pub max_degrees: f32,
    /// Coarse sweep step in degrees (run on 32 x 4 px cells).
    pub coarse_step: f32,
    /// Fine sweep step in degrees (run on 8 x 1 px cells around the best
    /// coarse angle, then refined by a parabolic fit).
    pub fine_step: f32,
    /// Estimates with a lower confidence are rejected.
    pub min_confidence: f32,
}

impl Default for SkewOptions {
    fn default() -> Self {
        Self {
            max_degrees: 5.0,
            coarse_step: 0.25,
            fine_step: 0.02,
            min_confidence: 2.0,
        }
    }
}

/// Bytes per coarse cell (32 px) and rows per coarse bin.
const COARSE_GROUP: usize = 4;
/// Rows per coarse profile bin.
const COARSE_BIN: u32 = 4;
/// Regions with fewer non-empty cells than this carry no usable signal.
const MIN_CELLS: usize = 64;

/// Detects the dominant line skew inside `region` (clamped to the page).
///
/// Returns `None` when the region is (nearly) empty, the best angle lies at
/// the edge of the search range, the confidence is below
/// `options.min_confidence`, or the options describe no valid sweep.
#[must_use]
pub fn detect_skew(page: &Bitmap, region: Rect, options: &SkewOptions) -> Option<Skew> {
    let max = f64::from(options.max_degrees);
    let coarse_step = f64::from(options.coarse_step);
    let fine_step = f64::from(options.fine_step);
    let coarse_cells = CellSet::collect(page, region, COARSE_GROUP)?;
    let coarse_angles = angle_steps(-max, max, coarse_step);
    let coarse_scores: Vec<f64> = coarse_angles
        .iter()
        .map(|&angle| postl(&coarse_cells.profile(angle, COARSE_BIN).bins))
        .collect();
    let (best_index, best_score) = argmax(&coarse_scores)?;
    if best_index == 0 || best_index + 1 == coarse_scores.len() {
        return None;
    }
    let confidence = coarse_confidence(&coarse_scores, best_score);
    if confidence.is_nan() || confidence < f64::from(options.min_confidence) {
        return None;
    }
    let centre = *coarse_angles.get(best_index)?;
    let fine_cells = CellSet::collect(page, region, 1)?;
    let fine_angles = angle_steps(centre - coarse_step, centre + coarse_step, fine_step);
    let fine_scores: Vec<f64> = fine_angles
        .iter()
        .map(|&angle| postl(&fine_cells.profile(angle, 1).bins))
        .collect();
    let (fine_index, _) = argmax(&fine_scores)?;
    let degrees = parabolic_peak(&fine_angles, &fine_scores, fine_index)?;
    Some(Skew {
        degrees: to_f32(degrees),
        confidence: to_f32(confidence),
    })
}

/// Ink of one packed cell: `weight` black pixels centred `dx` pixels right
/// of the region centre, on row `y` (relative to the region top).
#[derive(Debug, Clone, Copy)]
struct InkCell {
    dx: f64,
    y: u32,
    weight: u32,
}

/// The non-empty cells of a region at one resolution.
#[derive(Debug)]
pub(crate) struct CellSet {
    cells: Vec<InkCell>,
    /// The region the cells were collected from (clamped to the page).
    region: Rect,
}

/// A sheared projection profile.
#[derive(Debug)]
pub(crate) struct Profile {
    /// Black pixels per bin.
    pub(crate) bins: Vec<u32>,
    /// Bin `i` covers sheared rows `[i * bin_height - margin, ...)` relative
    /// to the region top.
    pub(crate) margin: f64,
}

impl CellSet {
    /// Collects the non-empty cells of `group` bytes (8 * `group` pixels)
    /// per row; `None` when the region is empty or nearly so.
    pub(crate) fn collect(page: &Bitmap, region: Rect, group: usize) -> Option<Self> {
        let region = region.intersection(page.bounds());
        if region.is_empty() {
            return None;
        }
        let first_byte = to_usize(region.x / 8);
        let last_byte = to_usize((region.right() - 1) / 8);
        let centre = Self::centre_x(region);
        let mut cells = Vec::new();
        for y in region.y..region.bottom() {
            let Some(bytes) = page.row(y).and_then(|row| row.get(first_byte..=last_byte)) else {
                continue;
            };
            for (chunk_index, chunk) in bytes.chunks(group.max(1)).enumerate() {
                let weight: u32 = chunk.iter().map(|byte| byte.count_ones()).sum();
                if weight == 0 {
                    continue;
                }
                let start = count_to_f64(first_byte + chunk_index * group) * 8.0;
                let dx = count_to_f64(chunk.len()).mul_add(4.0, start) - centre;
                cells.push(InkCell {
                    dx,
                    y: y - region.y,
                    weight,
                });
            }
        }
        (cells.len() >= MIN_CELLS).then_some(Self { cells, region })
    }

    /// The column the shear pivots around.
    pub(crate) fn centre_x(region: Rect) -> f64 {
        f64::midpoint(f64::from(region.x), f64::from(region.right()))
    }

    /// Projects the cells at `angle_degrees` into bins of `bin_height` rows.
    pub(crate) fn profile(&self, angle_degrees: f64, bin_height: u32) -> Profile {
        let slope = angle_degrees.to_radians().tan();
        let margin = (f64::from(self.region.width) * slope.abs() / 2.0).ceil() + 1.0;
        let bin_height = f64::from(bin_height.max(1));
        let rows = 2.0_f64.mul_add(margin, f64::from(self.region.height));
        let bins = floor_to_u32(rows / bin_height)
            .map_or(0, to_usize)
            .saturating_add(2);
        let mut histogram = vec![0_u32; bins];
        for cell in &self.cells {
            let projected = (-cell.dx).mul_add(slope, f64::from(cell.y) + margin);
            let bin = floor_to_u32(projected / bin_height).map(to_usize);
            if let Some(slot) = bin.and_then(|bin| histogram.get_mut(bin)) {
                *slot = slot.saturating_add(cell.weight);
            }
        }
        Profile {
            bins: histogram,
            margin,
        }
    }
}

/// Postl's criterion: the sum of squared differences of adjacent bins.
fn postl(bins: &[u32]) -> f64 {
    bins.windows(2)
        .map(|pair| match pair {
            [a, b] => {
                let difference = f64::from(a.abs_diff(*b));
                difference * difference
            }
            _ => 0.0,
        })
        .sum()
}

/// `from, from + step, ..., to` (rounded to whole steps); empty when the
/// range or step is invalid.
fn angle_steps(from: f64, to: f64, step: f64) -> Vec<f64> {
    if !(step > 0.0 && from <= to) {
        return Vec::new();
    }
    let Some(count) = floor_to_u32(((to - from) / step).round()) else {
        return Vec::new();
    };
    // Guard against absurd sweeps (e.g. a tiny step) rather than allocating.
    let count = count.min(100_000);
    (0..=count)
        .map(|index| f64::from(index).mul_add(step, from))
        .collect()
}

/// Index and value of the first maximum.
pub(crate) fn argmax(scores: &[f64]) -> Option<(usize, f64)> {
    scores
        .iter()
        .copied()
        .enumerate()
        .fold(None, |best, (index, score)| match best {
            Some((_, best_score)) if best_score >= score => best,
            _ => Some((index, score)),
        })
}

fn coarse_confidence(scores: &[f64], best: f64) -> f64 {
    let mean = scores.iter().sum::<f64>() / count_to_f64(scores.len().max(1));
    if mean > 0.0 { best / mean - 1.0 } else { 0.0 }
}

/// Refines a discrete maximum by fitting a parabola through it and its
/// neighbours.
fn parabolic_peak(positions: &[f64], scores: &[f64], index: usize) -> Option<f64> {
    let centre = *positions.get(index)?;
    let (Some(&left), Some(&mid), Some(&right)) = (
        index.checked_sub(1).and_then(|i| scores.get(i)),
        scores.get(index),
        scores.get(index + 1),
    ) else {
        return Some(centre);
    };
    let step = positions.get(index + 1).map_or(0.0, |next| next - centre);
    let curvature = 2.0f64.mul_add(-mid, left + right);
    if curvature >= 0.0 {
        return Some(centre);
    }
    let offset = (0.5 * (left - right) / curvature).clamp(-0.5, 0.5);
    Some(offset.mul_add(step, centre))
}

#[cfg(test)]
mod tests {
    use riffle_fax::{Bitmap, Rect};

    use super::{SkewOptions, angle_steps, detect_skew, parabolic_peak};
    use crate::testing::staff_page;

    #[test]
    fn recovers_synthetic_staff_skew() {
        for degrees in [-2.7, -0.4, 0.0, 0.33, 1.43, 3.1] {
            let page = staff_page(1400, 1800, degrees, true);
            let skew = detect_skew(&page, page.bounds(), &SkewOptions::default())
                .unwrap_or_else(|| panic!("no skew found at {degrees}"));
            let error = (f64::from(skew.degrees) - degrees).abs();
            assert!(
                error < 0.05,
                "expected {degrees}, got {} (error {error})",
                skew.degrees
            );
            assert!(skew.confidence >= 2.0, "confidence {}", skew.confidence);
        }
    }

    #[test]
    fn blank_and_tiny_regions_have_no_skew() {
        let page = Bitmap::new(800, 600).unwrap();
        assert_eq!(
            detect_skew(&page, page.bounds(), &SkewOptions::default()),
            None,
            "blank page"
        );
        let lines = staff_page(800, 600, 1.0, false);
        assert_eq!(
            detect_skew(&lines, Rect::new(900, 0, 10, 10), &SkewOptions::default()),
            None,
            "outside"
        );
    }

    #[test]
    fn skew_beyond_the_range_is_rejected() {
        let page = staff_page(1400, 1800, 4.0, false);
        let narrow = SkewOptions {
            max_degrees: 2.0,
            ..SkewOptions::default()
        };
        assert_eq!(
            detect_skew(&page, page.bounds(), &narrow),
            None,
            "peak at range edge"
        );
    }

    #[test]
    fn angle_steps_and_peak_fit() {
        assert_eq!(
            angle_steps(-1.0, 1.0, 0.5),
            vec![-1.0, -0.5, 0.0, 0.5, 1.0],
            "steps"
        );
        assert!(angle_steps(1.0, -1.0, 0.5).is_empty(), "reversed range");
        assert!(angle_steps(0.0, 1.0, 0.0).is_empty(), "zero step");
        let peak = parabolic_peak(&[0.0, 1.0, 2.0], &[1.0, 3.0, 2.0], 1).unwrap();
        assert!((peak - 1.166_666).abs() < 1e-3, "parabola vertex {peak}");
    }
}
