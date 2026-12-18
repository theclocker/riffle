//! Connected components of black pixels on run-length rows
//! (8-connectivity, union-find over runs).

use riffle_fax::{Bitmap, Rect};

use crate::runs::row_runs;

/// One horizontal black run `[start, end)` of row `y`.
#[derive(Debug, Clone, Copy)]
struct Run {
    y: u32,
    start: u32,
    end: u32,
}

/// The black-pixel components of a region, stored as labelled runs.
#[derive(Debug)]
pub(crate) struct Components {
    runs: Vec<Run>,
    /// Root run index of each run's component.
    root: Vec<usize>,
    /// Pixel area per run index (meaningful at roots).
    area: Vec<u64>,
}

impl Components {
    /// Labels the black pixels inside `region` (clamped to the page).
    pub(crate) fn label(page: &Bitmap, region: Rect) -> Self {
        let region = region.intersection(page.bounds());
        let mut runs: Vec<Run> = Vec::new();
        let mut parent: Vec<usize> = Vec::new();
        let mut row_buffer = Vec::new();
        let mut previous_row = 0..0;
        for y in region.y..region.bottom() {
            let row_start = runs.len();
            row_buffer.clear();
            if let Some(row) = page.row(y) {
                row_runs(row, region.x, region.right(), &mut row_buffer);
            }
            // Both rows are sorted by x, so a cursor walks the row above once.
            let mut cursor = previous_row.start;
            for &(start, end) in &row_buffer {
                let index = runs.len();
                runs.push(Run { y, start, end });
                parent.push(index);
                while cursor < previous_row.end
                    && runs.get(cursor).is_some_and(|above| above.end < start)
                {
                    cursor += 1;
                }
                // 8-connectivity: a run above touching diagonally (`above.end == start`
                // or `above.start == end`) is connected too.
                let mut other = cursor;
                while other < previous_row.end
                    && runs.get(other).is_some_and(|above| above.start <= end)
                {
                    union(&mut parent, index, other);
                    other += 1;
                }
            }
            previous_row = row_start..runs.len();
        }
        let root: Vec<usize> = (0..parent.len())
            .map(|index| find(&mut parent, index))
            .collect();
        let mut area = vec![0_u64; runs.len()];
        for (run, &owner) in runs.iter().zip(&root) {
            if let Some(slot) = area.get_mut(owner) {
                *slot += u64::from(run.end - run.start);
            }
        }
        Self { runs, root, area }
    }

    /// Calls `visit(y, start, end)` for every run of a component of at most
    /// `max_area` pixels.
    pub(crate) fn for_each_small_run(&self, max_area: u64, mut visit: impl FnMut(u32, u32, u32)) {
        for (run, &owner) in self.runs.iter().zip(&self.root) {
            if self.area.get(owner).copied().unwrap_or(u64::MAX) <= max_area {
                visit(run.y, run.start, run.end);
            }
        }
    }

    /// Number of components.
    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.root
            .iter()
            .enumerate()
            .filter(|&(index, &owner)| index == owner)
            .count()
    }
}

fn find(parent: &mut [usize], mut index: usize) -> usize {
    let mut root = index;
    while let Some(&next) = parent.get(root) {
        if next == root {
            break;
        }
        root = next;
    }
    // Path compression.
    while let Some(&next) = parent.get(index) {
        if next == root {
            break;
        }
        if let Some(slot) = parent.get_mut(index) {
            *slot = root;
        }
        index = next;
    }
    root
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let (root_a, root_b) = (find(parent, a), find(parent, b));
    if root_a == root_b {
        return;
    }
    let (low, high) = if root_a < root_b {
        (root_a, root_b)
    } else {
        (root_b, root_a)
    };
    if let Some(slot) = parent.get_mut(high) {
        *slot = low;
    }
}

#[cfg(test)]
mod tests {
    use riffle_fax::Rect;

    use super::Components;
    use crate::testing::page_with_boxes;

    #[test]
    fn diagonal_pixels_join_and_areas_add_up() {
        // A diagonal staircase (one component), a 2x2 dot and a long bar.
        let page = page_with_boxes(
            64,
            16,
            &[
                (0, 0, 1, 1),
                (1, 1, 1, 1),
                (2, 2, 1, 1),
                (10, 10, 2, 2),
                (20, 4, 40, 3),
            ],
        );
        let components = Components::label(&page, page.bounds());
        assert_eq!(components.count(), 3, "staircase, dot and bar");
        let mut small = Vec::new();
        components.for_each_small_run(4, |y, start, end| small.push((y, start, end)));
        small.sort_unstable();
        assert_eq!(
            small,
            vec![(0, 0, 1), (1, 1, 2), (2, 2, 3), (10, 10, 12), (11, 10, 12)],
            "runs of the components of at most 4 px"
        );
    }

    #[test]
    fn labels_only_inside_the_region() {
        let page = page_with_boxes(32, 8, &[(0, 0, 32, 1), (4, 4, 2, 2)]);
        let components = Components::label(&page, Rect::new(2, 2, 10, 6));
        assert_eq!(components.count(), 1, "only the dot is inside");
    }
}
