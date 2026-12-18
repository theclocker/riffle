//! Synthetic pages for the unit tests.

use riffle_fax::Bitmap;

/// A drawable 1-bit page buffer in `Bitmap`'s packed layout.
pub(crate) struct Canvas {
    width: u32,
    height: u32,
    stride: usize,
    data: Vec<u8>,
}

impl Canvas {
    pub(crate) fn new(width: u32, height: u32) -> Self {
        let stride = usize::try_from(width.div_ceil(8)).unwrap();
        let data = vec![0; stride * usize::try_from(height).unwrap()];
        Self {
            width,
            height,
            stride,
            data,
        }
    }

    /// Sets one pixel black; coordinates off the page are ignored.
    pub(crate) fn plot(&mut self, x: i64, y: i64) {
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return;
        };
        if x < self.width && y < self.height {
            let index = usize::try_from(y).unwrap() * self.stride + usize::try_from(x / 8).unwrap();
            self.data[index] |= 0x80 >> (x % 8);
        }
    }

    /// Fills a black box.
    pub(crate) fn fill(&mut self, x: u32, y: u32, width: u32, height: u32) {
        for row in y..y + height {
            for column in x..x + width {
                self.plot(i64::from(column), i64::from(row));
            }
        }
    }

    pub(crate) fn finish(self) -> Bitmap {
        Bitmap::from_packed(self.width, self.height, self.data).unwrap()
    }
}

/// Rounds to the nearest integer.
#[expect(
    clippy::cast_possible_truncation,
    reason = "test coordinates are small and finite"
)]
pub(crate) fn round(value: f64) -> i64 {
    value.round() as i64
}

/// A page made of black `(x, y, width, height)` boxes.
pub(crate) fn page_with_boxes(width: u32, height: u32, boxes: &[(u32, u32, u32, u32)]) -> Bitmap {
    let mut canvas = Canvas::new(width, height);
    for &(x, y, box_width, box_height) in boxes {
        canvas.fill(x, y, box_width, box_height);
    }
    canvas.finish()
}

/// A synthetic tab page: systems of 5 staff lines (10 px apart) plus 6 TAB
/// lines (12 px apart), 2 px thick, drawn as straight lines at `degrees`
/// (positive descends to the right), with note heads on some lines and a
/// barline at both ends. With `clefs`, a dense clef-like block sits just
/// inside the left end of each staff and a sparse "TAB" block inside the
/// left end of each TAB staff.
pub(crate) fn staff_page(width: u32, height: u32, degrees: f64, clefs: bool) -> Bitmap {
    let sheet = Sheet {
        slope: degrees.to_radians().tan(),
        centre: f64::from(width) / 2.0,
        left: width / 10,
        right: width - width / 10,
    };
    let mut canvas = Canvas::new(width, height);
    let mut base = height / 12;
    while base + 200 < height - height / 12 {
        let staff = (0..5).map(|i| base + i * 10);
        let tab = (0..6).map(|i| base + 70 + i * 12);
        let lines: Vec<u32> = staff.chain(tab).collect();
        sheet.draw_lines(&mut canvas, &lines);
        sheet.draw_notes(&mut canvas, &lines);
        sheet.draw_barlines(&mut canvas, base);
        if clefs {
            sheet.draw_clefs(&mut canvas, base);
        }
        base += 260;
    }
    canvas.finish()
}

/// Layout of the synthetic staff page.
struct Sheet {
    slope: f64,
    centre: f64,
    left: u32,
    right: u32,
}

impl Sheet {
    /// The row of the line through `base` (at the centre column) at `x`.
    fn line_y(&self, base: u32, x: u32) -> i64 {
        round((f64::from(x) - self.centre).mul_add(self.slope, f64::from(base)))
    }

    fn draw_lines(&self, canvas: &mut Canvas, lines: &[u32]) {
        for &line in lines {
            for x in self.left..self.right {
                let y = self.line_y(line, x);
                canvas.plot(i64::from(x), y);
                canvas.plot(i64::from(x), y + 1);
            }
        }
    }

    /// 8 x 6 px note heads every 60 px on every third line.
    fn draw_notes(&self, canvas: &mut Canvas, lines: &[u32]) {
        for (index, &line) in lines.iter().enumerate().step_by(3) {
            let first = self.left + 120 + u32::try_from(index).unwrap() * 7;
            for x0 in (first..self.right - 40).step_by(60) {
                let y0 = self.line_y(line, x0);
                for (dx, dy) in (0..8).flat_map(|dx| (-3..3).map(move |dy| (dx, dy))) {
                    canvas.plot(i64::from(x0 + dx), y0 + dy);
                }
            }
        }
    }

    fn draw_barlines(&self, canvas: &mut Canvas, base: u32) {
        for x in [self.left, self.right - 1] {
            for y in self.line_y(base, x)..=self.line_y(base + 130, x) {
                canvas.plot(i64::from(x), y);
            }
        }
    }

    /// A dense block around the staff and a sparse one on the TAB lines.
    fn draw_clefs(&self, canvas: &mut Canvas, base: u32) {
        for x in self.left + 6..self.left + 34 {
            let column = i64::from(x);
            let clef = self.line_y(base, x) - 12..self.line_y(base + 40, x) + 14;
            for y in clef.filter(|y| (column + y) % 3 != 0) {
                canvas.plot(column, y);
            }
            let letters = self.line_y(base + 76, x)..self.line_y(base + 130, x);
            for y in letters.filter(|y| (column * 7 + y) % 4 == 0) {
                canvas.plot(column, y);
            }
        }
    }
}
