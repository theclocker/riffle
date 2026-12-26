//! Where a PDF page lands on the sheet of a real printer. Pure arithmetic,
//! so it is tested on every platform.

/// Riffle's PDF pages keep this margin blank, in inches (18 points).
const PAGE_MARGIN: f64 = 0.25;

/// One axis of the printer's sheet, in device pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Axis {
    /// Dots per inch.
    pub(crate) dpi: i32,
    /// The whole sheet.
    pub(crate) sheet: i32,
    /// The strip at the start the printer cannot reach.
    pub(crate) offset: i32,
    /// The part the printer can reach.
    pub(crate) printable: i32,
}

/// The target rectangle, in device pixels from the printable area's corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Target {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: i32,
    pub(crate) height: i32,
}

/// Places a page of `inches` (width, height) centred on the sheet, as large
/// as fits: at its true size when the sheet is the paper it was laid out
/// for. A printer whose unreachable border is wider than the page's own
/// margin gets the page inside its printable area, so nothing is cut off.
pub(crate) fn place(inches: (f64, f64), across: Axis, down: Axis) -> Target {
    let size = (
        inches.0 * f64::from(across.dpi),
        inches.1 * f64::from(down.dpi),
    );
    let sheet = (f64::from(across.sheet), f64::from(down.sheet));
    let scale = (sheet.0 / size.0).min(sheet.1 / size.1);
    let whole = (
        centre(size.0 * scale, 0.0, sheet.0),
        centre(size.1 * scale, 0.0, sheet.1),
    );
    let clear = |axis: Axis, (start, length): (f64, f64)| {
        let margin = PAGE_MARGIN * f64::from(axis.dpi) * scale;
        let (first, last) = (f64::from(axis.offset), end(axis));
        start + margin >= first - 1.0 && start + length - margin <= last + 1.0
    };
    let (x, y) = if clear(across, whole.0) && clear(down, whole.1) {
        whole
    } else {
        let room = (f64::from(across.printable), f64::from(down.printable));
        let fitted = (room.0 / size.0).min(room.1 / size.1);
        (
            centre(size.0 * fitted, f64::from(across.offset), room.0),
            centre(size.1 * fitted, f64::from(down.offset), room.1),
        )
    };
    Target {
        x: pixels(x.0 - f64::from(across.offset)),
        y: pixels(y.0 - f64::from(down.offset)),
        width: pixels(x.1).max(1),
        height: pixels(y.1).max(1),
    }
}

/// `length` centred in `room` from `start`: (position, length).
fn centre(length: f64, start: f64, room: f64) -> (f64, f64) {
    ((room - length).mul_add(0.5, start), length)
}

/// The last reachable pixel of an axis.
fn end(axis: Axis) -> f64 {
    f64::from(axis.offset) + f64::from(axis.printable)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a sheet is far smaller than i32::MAX device pixels"
)]
const fn pixels(value: f64) -> i32 {
    value.round() as i32
}

#[cfg(test)]
mod tests {
    use super::{Axis, Target, place};

    const A4: (f64, f64) = (595.276 / 72.0, 841.89 / 72.0);

    const fn axis(sheet: i32, offset: i32) -> Axis {
        Axis {
            dpi: 600,
            sheet,
            offset,
            printable: sheet - 2 * offset,
        }
    }

    #[test]
    fn a_page_on_its_own_paper_keeps_its_size() {
        let target = place(A4, axis(4961, 100), axis(7016, 100));
        let expected = Target {
            x: -100,
            y: -100,
            width: 4961,
            height: 7016,
        };
        assert!((target.x - expected.x).abs() <= 1, "{target:?}");
        assert!((target.y - expected.y).abs() <= 1, "{target:?}");
        assert!((target.width - expected.width).abs() <= 1, "{target:?}");
        assert!((target.height - expected.height).abs() <= 1, "{target:?}");
    }

    #[test]
    fn wide_printer_borders_shrink_the_page_instead_of_cutting_it() {
        let target = place(A4, axis(4961, 300), axis(7016, 300));
        assert!(target.x >= 0 && target.y >= 0, "{target:?}");
        assert!(target.x + target.width <= 4361, "{target:?}");
        assert!(target.y + target.height <= 6416, "{target:?}");
    }

    #[test]
    fn other_paper_and_landscape_fit_and_centre() {
        // A4 page, Letter sheet turned sideways: the height limits it.
        let target = place(A4, axis(6600, 100), axis(5100, 100));
        assert!((target.height - 5100).abs() <= 1, "{target:?}");
        let left = target.x + 100;
        assert!((left * 2 + target.width - 6600).abs() <= 2, "{target:?}");
    }
}
