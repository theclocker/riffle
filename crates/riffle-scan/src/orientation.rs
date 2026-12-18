//! 180-degree orientation from the asymmetry of music staves.
//!
//! Every staff (five notation lines or six TAB lines) starts with a clef,
//! key and time signature, or the letters "TAB", and ends with only a
//! barline. On an upright page the ink just inside the left end of a staff
//! therefore exceeds the ink just inside its right end; on an upside-down
//! page it is the other way round.
//!
//! 1. Project the region's ink along the page skew (the sheared profile
//!    used for skew detection) and take thin, dense bins as candidate lines.
//! 2. Trace each candidate along the skew; keep it when it runs
//!    continuously for at least a quarter of the region width, and record
//!    its ends.
//! 3. Group lines with small, regular spacing into staves of 4 or more.
//! 4. For each staff compare the ink in a window at each end, reaching four
//!    spacings into the staff and one beyond its end (TAB string letters
//!    sit just before the lines start). Staff-line rows and solid vertical
//!    bars (frame rules and drop shadows, which are page design) do not
//!    count. An end with clearly more ink (x1.25) casts a vote.
//! 5. At least two votes with a two-thirds majority decide; otherwise the
//!    result is `Unknown`.

use riffle_fax::{Bitmap, Rect};

use crate::num::{count_to_f64, floor_to_u32};
use crate::skew::{CellSet, SkewOptions, detect_skew};

/// Which way up a page was scanned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Orientation {
    /// The page reads normally.
    Upright,
    /// The page was scanned rotated by 180 degrees.
    UpsideDown,
    /// Not enough staff evidence to decide (text-only, blank or ambiguous
    /// pages).
    Unknown,
}

/// Candidate line bins hold at least `1 / LINE_DENSITY` of the region width.
const LINE_DENSITY: u32 = 4;
/// Thicker dense bands (title bars, beams) are not staff lines.
const MAX_LINE_THICKNESS: u32 = 8;
/// White gaps up to this many pixels do not interrupt a traced line.
const MAX_TRACE_GAP: u32 = 6;
/// Line spacing within a staff is at most `page height / SPACING_DIVISOR`.
const SPACING_DIVISOR: u32 = 60;
/// Consecutive spacings within a staff differ by at most this factor.
const SPACING_TOLERANCE: f64 = 1.4;
/// Fewest lines that make a staff.
const MIN_STAFF_LINES: usize = 4;
/// One end must carry `VOTE_NUMERATOR / VOTE_DENOMINATOR` times the other
/// end's ink to vote.
const VOTE_NUMERATOR: u64 = 5;
/// See [`VOTE_NUMERATOR`].
const VOTE_DENOMINATOR: u64 = 4;
/// End windows reach this many line spacings into the staff...
const INWARD_SPACINGS: f64 = 4.0;
/// ...and this many beyond its end.
const OUTWARD_SPACINGS: f64 = 1.0;
/// Columns black over at least this percentage of a window's rows are
/// solid bars and do not count.
const SOLID_PERCENT: usize = 90;
/// Fewest votes for a verdict: one system (a notation staff and its TAB
/// staff) agreeing is enough.
const MIN_VOTES: u32 = 2;

/// Detects whether `page` is upright or upside down from the staves inside
/// `region` (clamped to the page).
///
/// Runs skew detection first so that staff lines can be followed on skewed
/// scans; use [`crate::analyze_page`] to share that work with the rest of
/// the page analysis. Returns [`Orientation::Unknown`] when fewer than
/// two staves give a clear answer or they disagree.
#[must_use]
pub fn detect_orientation(page: &Bitmap, region: Rect) -> Orientation {
    let degrees = detect_skew(page, region, &SkewOptions::default())
        .map_or(0.0, |skew| f64::from(skew.degrees));
    Votes::gather(page, region, degrees).verdict()
}

/// Per-staff votes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Votes {
    /// Staves found.
    pub(crate) staves: u32,
    /// Staves whose left end carries clearly more ink.
    pub(crate) upright: u32,
    /// Staves whose right end carries clearly more ink.
    pub(crate) upside_down: u32,
}

impl Votes {
    /// Finds the staves in `region` of a page skewed by `degrees` and lets
    /// each vote.
    pub(crate) fn gather(page: &Bitmap, region: Rect, degrees: f64) -> Self {
        let region = region.intersection(page.bounds());
        let Some(cells) = CellSet::collect(page, region, 1) else {
            return Self::default();
        };
        let geometry = Geometry::new(region, degrees);
        let lines = find_lines(page, &cells, &geometry);
        let staves = group_staves(&lines, page.height() / SPACING_DIVISOR);
        let mut votes = Self::default();
        for staff in &staves {
            votes.staves += 1;
            let EndInk { left, right } = EndInk::measure(page, &geometry, staff);
            let enough = staff.min_ink();
            if left >= enough && left * VOTE_DENOMINATOR >= right * VOTE_NUMERATOR {
                votes.upright += 1;
            } else if right >= enough && right * VOTE_DENOMINATOR >= left * VOTE_NUMERATOR {
                votes.upside_down += 1;
            }
        }
        votes
    }

    /// At least [`MIN_VOTES`] votes, two thirds of them on one side.
    pub(crate) const fn verdict(self) -> Orientation {
        let total = self.upright + self.upside_down;
        if total < MIN_VOTES {
            Orientation::Unknown
        } else if self.upright * 3 >= total * 2 {
            Orientation::Upright
        } else if self.upside_down * 3 >= total * 2 {
            Orientation::UpsideDown
        } else {
            Orientation::Unknown
        }
    }
}

/// Maps sheared row offsets (relative to the region top at the centre
/// column) to page rows.
#[derive(Debug, Clone, Copy)]
struct Geometry {
    region: Rect,
    centre_x: f64,
    degrees: f64,
    slope: f64,
}

impl Geometry {
    fn new(region: Rect, degrees: f64) -> Self {
        Self {
            region,
            centre_x: CellSet::centre_x(region),
            degrees,
            slope: degrees.to_radians().tan(),
        }
    }

    /// The page row of sheared offset `offset` at column `x`, if on the page.
    fn row(&self, offset: f64, x: u32) -> Option<u32> {
        let shift = (f64::from(x) - self.centre_x).mul_add(self.slope, offset);
        floor_to_u32(f64::from(self.region.y) + shift + 0.5)
    }
}

/// A staff line candidate that traced as a long continuous line.
#[derive(Debug, Clone, Copy)]
struct Line {
    /// Sheared row offset of the line centre.
    offset: f64,
    /// Half the thickness plus one pixel, rounded up.
    reach: u32,
    /// First column of the longest continuous stretch.
    start: u32,
    /// Last column of the longest continuous stretch.
    end: u32,
}

fn find_lines(page: &Bitmap, cells: &CellSet, geometry: &Geometry) -> Vec<Line> {
    let profile = cells.profile(geometry.degrees, 1);
    let threshold = (geometry.region.width / LINE_DENSITY).max(1);
    let mut lines = Vec::new();
    let mut index = 0;
    while index < profile.bins.len() {
        let length = profile
            .bins
            .iter()
            .skip(index)
            .take_while(|&&value| value >= threshold)
            .count();
        if length == 0 {
            index += 1;
            continue;
        }
        let band = profile.bins.iter().skip(index).take(length);
        let (mut weight, mut moment) = (0.0, 0.0);
        for (position, &value) in (index..).zip(band) {
            weight += f64::from(value);
            moment = count_to_f64(position).mul_add(f64::from(value), moment);
        }
        let thickness = u32::try_from(length).unwrap_or(u32::MAX);
        if thickness <= MAX_LINE_THICKNESS && weight > 0.0 {
            let offset = moment / weight + 0.5 - profile.margin;
            let reach = thickness.div_ceil(2) + 1;
            if let Some((start, end)) = trace(page, geometry, offset, reach)
                && end - start + 1 >= threshold
            {
                lines.push(Line {
                    offset,
                    reach,
                    start,
                    end,
                });
            }
        }
        index += length;
    }
    lines
}

/// The longest stretch of columns where the line at `offset` is black
/// within `reach` rows, allowing gaps of up to [`MAX_TRACE_GAP`].
fn trace(page: &Bitmap, geometry: &Geometry, offset: f64, reach: u32) -> Option<(u32, u32)> {
    let mut best: Option<(u32, u32)> = None;
    let mut current: Option<(u32, u32)> = None;
    for x in geometry.region.x..geometry.region.right() {
        let black = geometry.row(offset, x).is_some_and(|y| {
            (y.saturating_sub(reach)..=y.saturating_add(reach)).any(|row| page.is_black(x, row))
        });
        if black {
            current = match current {
                Some((start, last)) if x - last <= MAX_TRACE_GAP + 1 => Some((start, x)),
                _ => Some((x, x)),
            };
            if let Some((start, end)) = current
                && best.is_none_or(|(best_start, best_end)| end - start > best_end - best_start)
            {
                best = Some((start, end));
            }
        }
    }
    best
}

/// Lines grouped into one staff.
#[derive(Debug, Clone)]
struct Staff {
    lines: Vec<Line>,
}

impl Staff {
    fn first(&self) -> Option<&Line> {
        self.lines.first()
    }

    fn last(&self) -> Option<&Line> {
        self.lines.last()
    }

    /// Mean distance between adjacent lines.
    fn spacing(&self) -> f64 {
        match (self.first(), self.last()) {
            (Some(first), Some(last)) if self.lines.len() > 1 => {
                (last.offset - first.offset) / count_to_f64(self.lines.len() - 1)
            }
            _ => 0.0,
        }
    }

    /// Median of the line starts and ends.
    fn extent(&self) -> Option<(u32, u32)> {
        let mut starts: Vec<u32> = self.lines.iter().map(|line| line.start).collect();
        let mut ends: Vec<u32> = self.lines.iter().map(|line| line.end).collect();
        starts.sort_unstable();
        ends.sort_unstable();
        Some((*starts.get(starts.len() / 2)?, *ends.get(ends.len() / 2)?))
    }

    /// Ink an end needs before it can vote: `spacing^2` pixels, about one
    /// small glyph.
    fn min_ink(&self) -> u64 {
        let spacing = floor_to_u32(self.spacing()).unwrap_or(0);
        u64::from(spacing) * u64::from(spacing)
    }

    /// Whether the sheared row `offset` lies on one of the staff lines.
    fn on_line(&self, offset: f64) -> bool {
        self.lines
            .iter()
            .any(|line| (offset - line.offset).abs() <= f64::from(line.reach))
    }
}

/// Groups lines (sorted by offset) whose spacing is at most `max_spacing`
/// and regular, and whose horizontal extents overlap.
fn group_staves(lines: &[Line], max_spacing: u32) -> Vec<Staff> {
    let max_spacing = f64::from(max_spacing.max(4));
    let mut staves: Vec<Staff> = Vec::new();
    for &line in lines {
        let joins = staves
            .last()
            .is_some_and(|staff| fits(staff, &line, max_spacing));
        match staves.last_mut() {
            Some(staff) if joins => staff.lines.push(line),
            _ => staves.push(Staff { lines: vec![line] }),
        }
    }
    staves.retain(|staff| staff.lines.len() >= MIN_STAFF_LINES);
    staves
}

fn fits(staff: &Staff, line: &Line, max_spacing: f64) -> bool {
    let Some(last) = staff.last() else {
        return false;
    };
    let gap = line.offset - last.offset;
    let overlaps = line.start < last.end && line.end > last.start;
    let regular = staff.lines.len() < 2 || {
        let spacing = staff.spacing();
        gap <= spacing * SPACING_TOLERANCE && gap * SPACING_TOLERANCE >= spacing
    };
    gap > 0.0 && gap <= max_spacing && overlaps && regular
}

/// Ink near both ends of a staff, staff lines and solid vertical bars
/// excluded.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct EndInk {
    /// Around the left end: clef, key and time signature, TAB letters.
    left: u64,
    /// Around the right end: usually just notes and a barline.
    right: u64,
}

impl EndInk {
    /// Measures a window at each end reaching [`INWARD_SPACINGS`] spacings
    /// into the staff and [`OUTWARD_SPACINGS`] beyond its end (TAB string
    /// letters sit just before the lines start), from two spacings above
    /// the top line to two below the bottom line.
    fn measure(page: &Bitmap, geometry: &Geometry, staff: &Staff) -> Self {
        let Some((start, end)) = staff.extent() else {
            return Self::default();
        };
        let spacing = staff.spacing();
        let inward = floor_to_u32(spacing * INWARD_SPACINGS)
            .unwrap_or(0)
            .min(end.saturating_sub(start) / 2);
        let outward = floor_to_u32(spacing * OUTWARD_SPACINGS).unwrap_or(0);
        let after_end = end.saturating_add(1);
        Self {
            left: window_ink(
                page,
                geometry,
                staff,
                start.saturating_sub(outward)..start.saturating_add(inward),
            ),
            right: window_ink(
                page,
                geometry,
                staff,
                after_end.saturating_sub(inward)..after_end.saturating_add(outward),
            ),
        }
    }
}

/// Black pixels in `columns`, from two spacings above the staff's top line
/// to two below its bottom line, following the skew. Rows on the staff
/// lines are skipped, and so are columns that are almost entirely black
/// (frame bars and their drop shadows, which belong to the page design
/// rather than to the staff).
fn window_ink(
    page: &Bitmap,
    geometry: &Geometry,
    staff: &Staff,
    columns: std::ops::Range<u32>,
) -> u64 {
    let (Some(first), Some(last)) = (staff.first(), staff.last()) else {
        return 0;
    };
    let margin = 2.0 * staff.spacing();
    let top = floor_to_u32(first.offset - margin).unwrap_or(0);
    let bottom = floor_to_u32(last.offset + margin).unwrap_or(0);
    let offsets: Vec<f64> = (top..=bottom)
        .map(f64::from)
        .filter(|&offset| !staff.on_line(offset))
        .collect();
    let solid = offsets.len() * SOLID_PERCENT / 100;
    let mut ink = 0;
    for x in columns {
        let black = offsets
            .iter()
            .filter(|&&offset| geometry.row(offset, x).is_some_and(|y| page.is_black(x, y)))
            .count();
        if black < solid {
            ink += u64::try_from(black).unwrap_or(0);
        }
    }
    ink
}

#[cfg(test)]
mod tests {
    use riffle_fax::Bitmap;

    use super::{Orientation, Votes, detect_orientation};
    use crate::testing::staff_page;

    #[test]
    fn clefs_on_the_left_mean_upright() {
        for degrees in [0.0, 0.8, -1.5] {
            let page = staff_page(1400, 1800, degrees, true);
            let votes = Votes::gather(&page, page.bounds(), degrees);
            assert!(votes.staves >= 6, "staves found at {degrees}: {votes:?}");
            assert_eq!(
                detect_orientation(&page, page.bounds()),
                Orientation::Upright,
                "{degrees}: {votes:?}"
            );
            let rotated = page.rotate_180();
            assert_eq!(
                detect_orientation(&rotated, rotated.bounds()),
                Orientation::UpsideDown,
                "rotated at {degrees}"
            );
        }
    }

    #[test]
    fn symmetric_staves_are_unknown() {
        let page = staff_page(1400, 1800, 0.5, false);
        assert_eq!(
            detect_orientation(&page, page.bounds()),
            Orientation::Unknown,
            "no clefs"
        );
    }

    #[test]
    fn blank_page_is_unknown() {
        let page = Bitmap::new(600, 800).unwrap();
        assert_eq!(
            detect_orientation(&page, page.bounds()),
            Orientation::Unknown,
            "blank"
        );
    }

    #[test]
    fn verdict_needs_enough_agreeing_votes() {
        let votes = |upright, upside_down| {
            Votes {
                staves: 10,
                upright,
                upside_down,
            }
            .verdict()
        };
        assert_eq!(votes(1, 0), Orientation::Unknown, "too few votes");
        assert_eq!(votes(2, 0), Orientation::Upright, "one agreeing system");
        assert_eq!(votes(5, 1), Orientation::Upright, "clear majority");
        assert_eq!(votes(1, 4), Orientation::UpsideDown, "clear minority");
        assert_eq!(votes(3, 3), Orientation::Unknown, "split");
    }
}
