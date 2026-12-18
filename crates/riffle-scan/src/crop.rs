//! Content-box detection that ignores scanner borders, lid shadows, the
//! neighbouring page's sliver and isolated specks.
//!
//! 1. Tile the page into `CELL` x `CELL` cells and count black pixels, and
//!    separately the pixels of *dust* (components of at most `DUST_AREA`).
//! 2. A cell is *dark* when its 5x5-cell neighbourhood is at least 40 %
//!    black (cells past the page edge count as black). Solid scanner bars
//!    and halftoned lid shadows stay dark over large areas; text and staves
//!    do not.
//! 3. Flood-fill dark cells from the outermost ring of cells: everything
//!    reached is border *garbage*; grow it by one cell to swallow the
//!    lighter halftone fringe.
//! 4. Group the remaining ink cells into *blocks* (bridging gaps of up to
//!    `BRIDGE_CELLS`) and drop fringe, speck and sliver blocks.
//! 5. The content box is the union of the remaining blocks' boxes.

use riffle_fax::{Bitmap, Rect};

use crate::components::Components;
use crate::num::to_usize;

/// Cell edge in pixels (16 px = 2 mm at 200 dpi).
const CELL: u32 = 16;
/// Neighbourhood radius in cells for the darkness test: 5x5 cells = 80 px,
/// wider than title bars and frame shadows, narrower than scanner borders.
const SMOOTH_RADIUS: i32 = 2;
/// Dark when the neighbourhood's black share is at least
/// `DARK_NUMERATOR / DARK_DENOMINATOR` (40 %).
const DARK_NUMERATOR: u64 = 2;
/// See [`DARK_NUMERATOR`].
const DARK_DENOMINATOR: u64 = 5;
/// Components of at most this many pixels are dust and never count as ink.
const DUST_AREA: u64 = 8;
/// A cell counts as ink with at least this many non-dust black pixels.
const INK_PIXELS: u32 = 3;
/// Ink cells closer than this (Chebyshev distance in cells) share a block.
const BRIDGE_CELLS: i32 = 2;
/// Blocks with at most this many ink cells are specks.
const SPECK_CELLS: usize = 2;

const EDGES: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// Detects the useful content box of a scanned page.
///
/// The box ignores solid scanner borders, halftoned lid shadows, the
/// neighbouring page's text sliver at the edge, dotted page edges and
/// isolated specks. Its edges lie on a 16 px grid, erring on the loose
/// side. Returns the full page when nothing qualifies as content (blank
/// pages, pages that are all border).
#[must_use]
pub fn content_bounds(page: &Bitmap) -> Rect {
    let grid = CellGrid::build(page);
    let garbage = grid.mark_garbage();
    let ink: Vec<bool> = grid
        .cells()
        .map(|(column, row)| {
            !garbage
                .get(grid.index(column, row))
                .copied()
                .unwrap_or(true)
                && grid.ink(column, row) >= INK_PIXELS
        })
        .collect();
    let blocks = grid.find_blocks(&ink, &garbage);
    let kept: Vec<&Block> = blocks
        .iter()
        .filter(|block| !block.is_noise(&grid))
        .collect();
    union_box(&kept).map_or_else(|| page.bounds(), |cells| cells_to_pixels(page, cells))
}

/// Per-cell black and dust pixel counts.
#[derive(Debug)]
struct CellGrid {
    columns: u32,
    rows: u32,
    /// Black pixels per cell.
    counts: Vec<u32>,
    /// Black pixels per cell that belong to dust components.
    dust: Vec<u32>,
}

impl CellGrid {
    fn build(page: &Bitmap) -> Self {
        let columns = page.width().div_ceil(CELL);
        let rows = page.height().div_ceil(CELL);
        let cell_count = to_usize(columns).saturating_mul(to_usize(rows));
        let mut grid = Self {
            columns,
            rows,
            counts: vec![0; cell_count],
            dust: vec![0; cell_count],
        };
        let bytes_per_cell = to_usize(CELL / 8);
        for y in 0..page.height() {
            let Some(row) = page.row(y) else { continue };
            let base = grid.index(0, y / CELL);
            for (offset, chunk) in row.chunks(bytes_per_cell).enumerate() {
                let black: u32 = chunk.iter().map(|byte| byte.count_ones()).sum();
                if let Some(slot) = grid.counts.get_mut(base + offset) {
                    *slot += black;
                }
            }
        }
        let components = Components::label(page, page.bounds());
        components.for_each_small_run(DUST_AREA, |y, start, end| {
            let index = grid.index(start / CELL, y / CELL);
            if let Some(slot) = grid.dust.get_mut(index) {
                *slot += end - start;
            }
        });
        grid
    }

    /// All `(column, row)` cell coordinates in row-major order.
    fn cells(&self) -> impl Iterator<Item = (u32, u32)> + use<> {
        let columns = self.columns;
        (0..self.rows).flat_map(move |row| (0..columns).map(move |column| (column, row)))
    }

    fn index(&self, column: u32, row: u32) -> usize {
        to_usize(row)
            .saturating_mul(to_usize(self.columns))
            .saturating_add(to_usize(column))
    }

    fn count(&self, column: u32, row: u32) -> u32 {
        self.counts
            .get(self.index(column, row))
            .copied()
            .unwrap_or(0)
    }

    /// Black pixels of a cell that are not dust.
    fn ink(&self, column: u32, row: u32) -> u32 {
        let dust = self.dust.get(self.index(column, row)).copied().unwrap_or(0);
        self.count(column, row).saturating_sub(dust)
    }

    fn neighbour(&self, column: u32, row: u32, dx: i32, dy: i32) -> Option<(u32, u32)> {
        let c = column.checked_add_signed(dx)?;
        let r = row.checked_add_signed(dy)?;
        (c < self.columns && r < self.rows).then_some((c, r))
    }

    /// The cells within Chebyshev distance `radius` of a cell (itself
    /// included) that lie on the page.
    fn neighbourhood(
        &self,
        column: u32,
        row: u32,
        radius: i32,
    ) -> impl Iterator<Item = (u32, u32)> {
        (-radius..=radius)
            .flat_map(move |dy| (-radius..=radius).map(move |dx| (dx, dy)))
            .filter_map(move |(dx, dy)| self.neighbour(column, row, dx, dy))
    }

    /// Whether the (2r+1)^2-cell neighbourhood is mostly black. Cells past
    /// the page edge count as black, as `ScanTailor` treats the outside of a
    /// scan.
    fn is_dark(&self, column: u32, row: u32) -> bool {
        let full = u64::from(CELL * CELL);
        let mut black = 0_u64;
        let mut total = 0_u64;
        for dy in -SMOOTH_RADIUS..=SMOOTH_RADIUS {
            for dx in -SMOOTH_RADIUS..=SMOOTH_RADIUS {
                black += self
                    .neighbour(column, row, dx, dy)
                    .map_or(full, |(c, r)| u64::from(self.count(c, r)));
                total += full;
            }
        }
        black * DARK_DENOMINATOR >= total * DARK_NUMERATOR
    }

    /// Floods dark cells from the outer ring, then grows the result by one cell.
    fn mark_garbage(&self) -> Vec<bool> {
        let dark: Vec<bool> = self
            .cells()
            .map(|(column, row)| self.is_dark(column, row))
            .collect();
        let mut flooded = vec![false; dark.len()];
        let mut queue: Vec<(u32, u32)> = self
            .cells()
            .filter(|&(column, row)| {
                let on_edge =
                    row == 0 || column == 0 || row + 1 == self.rows || column + 1 == self.columns;
                on_edge && dark.get(self.index(column, row)).copied().unwrap_or(false)
            })
            .collect();
        for &(column, row) in &queue {
            set(&mut flooded, self.index(column, row));
        }
        while let Some((column, row)) = queue.pop() {
            for (dx, dy) in EDGES {
                let Some((c, r)) = self.neighbour(column, row, dx, dy) else {
                    continue;
                };
                let index = self.index(c, r);
                if is_set(&dark, index) && !is_set(&flooded, index) {
                    set(&mut flooded, index);
                    queue.push((c, r));
                }
            }
        }
        self.grow_by_one(&flooded)
    }

    fn grow_by_one(&self, cells: &[bool]) -> Vec<bool> {
        let mut grown = cells.to_vec();
        for (column, row) in self
            .cells()
            .filter(|&(column, row)| is_set(cells, self.index(column, row)))
        {
            for (dx, dy) in EDGES {
                if let Some((c, r)) = self.neighbour(column, row, dx, dy) {
                    set(&mut grown, self.index(c, r));
                }
            }
        }
        grown
    }

    fn find_blocks(&self, ink: &[bool], garbage: &[bool]) -> Vec<Block> {
        let mut visited = vec![false; ink.len()];
        let mut blocks = Vec::new();
        for (column, row) in self.cells() {
            let index = self.index(column, row);
            if is_set(ink, index) && !is_set(&visited, index) {
                blocks.push(self.grow_block(ink, garbage, &mut visited, (column, row)));
            }
        }
        blocks
    }

    /// Grows one block from `seed`, bridging gaps of up to `BRIDGE_CELLS`.
    fn grow_block(
        &self,
        ink: &[bool],
        garbage: &[bool],
        visited: &mut [bool],
        seed: (u32, u32),
    ) -> Block {
        let mut block = Block::at(seed);
        set(visited, self.index(seed.0, seed.1));
        let mut queue = vec![seed];
        while let Some((column, row)) = queue.pop() {
            let near_garbage = EDGES.iter().any(|&(dx, dy)| {
                self.neighbour(column, row, dx, dy)
                    .is_some_and(|(c, r)| is_set(garbage, self.index(c, r)))
            });
            block.add(column, row, near_garbage);
            for (c, r) in self.neighbourhood(column, row, BRIDGE_CELLS) {
                let index = self.index(c, r);
                if is_set(ink, index) && !is_set(visited, index) {
                    set(visited, index);
                    queue.push((c, r));
                }
            }
        }
        block
    }
}

fn is_set(cells: &[bool], index: usize) -> bool {
    cells.get(index).copied().unwrap_or(false)
}

fn set(cells: &mut [bool], index: usize) {
    if let Some(cell) = cells.get_mut(index) {
        *cell = true;
    }
}

/// A group of nearby ink cells.
#[derive(Debug, Clone, Copy)]
struct Block {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
    ink_cells: usize,
    touching_garbage: usize,
}

impl Block {
    const fn at((column, row): (u32, u32)) -> Self {
        Self {
            left: column,
            top: row,
            right: column,
            bottom: row,
            ink_cells: 0,
            touching_garbage: 0,
        }
    }

    fn add(&mut self, column: u32, row: u32, near_garbage: bool) {
        self.left = self.left.min(column);
        self.top = self.top.min(row);
        self.right = self.right.max(column);
        self.bottom = self.bottom.max(row);
        self.ink_cells += 1;
        self.touching_garbage += usize::from(near_garbage);
    }

    /// Bounding box in cells.
    const fn cells(&self) -> Rect {
        Rect {
            x: self.left,
            y: self.top,
            width: self.right - self.left + 1,
            height: self.bottom - self.top + 1,
        }
    }

    /// Fringe (>= 75 % of cells touch garbage), speck (<= 2 cells) or
    /// sliver (thin and hugging an edge).
    fn is_noise(&self, grid: &CellGrid) -> bool {
        let fringe = self.touching_garbage * 4 >= self.ink_cells * 3;
        let speck = self.ink_cells <= SPECK_CELLS;
        fringe
            || speck
            || self.is_vertical_sliver(grid.columns)
            || self.is_horizontal_sliver(grid.rows)
    }

    /// Narrower than 6 % of the width and within the outer 10 % left or right.
    fn is_vertical_sliver(&self, columns: u32) -> bool {
        let cells = self.cells();
        let columns = u64::from(columns);
        let near_side =
            u64::from(cells.right()) * 10 <= columns || u64::from(cells.x) * 10 >= columns * 9;
        near_side && u64::from(cells.width) * 100 < columns * 6
    }

    /// Shorter than 1.5 % of the height and within the outer 5 % top or bottom.
    fn is_horizontal_sliver(&self, rows: u32) -> bool {
        let cells = self.cells();
        let rows = u64::from(rows);
        let near_end =
            u64::from(cells.bottom()) * 20 <= rows || u64::from(cells.y) * 20 >= rows * 19;
        near_end && u64::from(cells.height) * 1000 < rows * 15
    }
}

fn union_box(blocks: &[&Block]) -> Option<Rect> {
    let left = blocks.iter().map(|block| block.left).min()?;
    let top = blocks.iter().map(|block| block.top).min()?;
    let right = blocks.iter().map(|block| block.right).max()?;
    let bottom = blocks.iter().map(|block| block.bottom).max()?;
    Some(Rect {
        x: left,
        y: top,
        width: right - left + 1,
        height: bottom - top + 1,
    })
}

fn cells_to_pixels(page: &Bitmap, cells: Rect) -> Rect {
    let to_pixels = |cell: u32, limit: u32| cell.saturating_mul(CELL).min(limit);
    let x = to_pixels(cells.x, page.width());
    let y = to_pixels(cells.y, page.height());
    let right = to_pixels(cells.right(), page.width());
    let bottom = to_pixels(cells.bottom(), page.height());
    Rect {
        x,
        y,
        width: right - x,
        height: bottom - y,
    }
}

#[cfg(test)]
mod tests {
    use riffle_fax::Rect;

    use super::content_bounds;
    use crate::testing::page_with_boxes;

    /// Text-like ink: a grid of small glyph boxes inside `area`.
    fn glyphs(area: Rect) -> Vec<(u32, u32, u32, u32)> {
        let mut boxes = Vec::new();
        for y in (area.y..area.bottom().saturating_sub(12)).step_by(24) {
            for x in (area.x..area.right().saturating_sub(8)).step_by(14) {
                boxes.push((x, y, 8, 12));
            }
        }
        boxes
    }

    #[test]
    fn blank_page_returns_full_page() {
        let page = page_with_boxes(400, 600, &[]);
        assert_eq!(content_bounds(&page), page.bounds(), "blank page");
    }

    #[test]
    fn border_only_page_returns_full_page() {
        let page = page_with_boxes(
            400,
            600,
            &[(0, 0, 400, 60), (0, 520, 400, 80), (340, 0, 60, 600)],
        );
        assert_eq!(
            content_bounds(&page),
            page.bounds(),
            "all border, no content"
        );
    }

    #[test]
    fn excludes_solid_borders_and_keeps_text() {
        let text = Rect::new(80, 96, 240, 320);
        let mut boxes = glyphs(text);
        boxes.extend([(0, 520, 400, 80), (360, 0, 40, 600)]);
        let page = page_with_boxes(400, 600, &boxes);
        let content = content_bounds(&page);
        assert!(
            content.contains_rect(Rect::new(80, 96, 230, 300)),
            "covers the text: {content:?}"
        );
        assert!(
            content.right() <= 352 && content.bottom() <= 512,
            "excludes the bars: {content:?}"
        );
    }

    #[test]
    fn drops_edge_sliver_but_keeps_footer() {
        let text = Rect::new(96, 96, 480, 640);
        let mut boxes = glyphs(text);
        // A neighbouring page's sliver at the far left: narrow and tall.
        boxes.extend((100..700).step_by(24).map(|y| (36, y, 10, 12)));
        // A footer line below the text, inside the page.
        boxes.extend((150..450).step_by(14).map(|x| (x, 790, 8, 10)));
        // A speck in the top margin.
        boxes.push((300, 50, 4, 4));
        let page = page_with_boxes(672, 880, &boxes);
        let content = content_bounds(&page);
        assert!(content.x >= 80, "sliver dropped: {content:?}");
        assert!(content.y >= 80, "speck dropped: {content:?}");
        assert!(content.bottom() >= 800, "footer kept: {content:?}");
        assert!(
            content.contains_rect(Rect::new(96, 96, 470, 630)),
            "text kept: {content:?}"
        );
    }
}
