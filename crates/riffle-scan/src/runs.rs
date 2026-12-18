//! Black runs of packed rows.

use crate::num::to_usize;

/// Appends the black runs `[start, end)` of a packed row (MSB-first, set
/// bit = black) that lie inside `[left, right)` to `runs`.
///
/// Whole white bytes are skipped while no run is open and whole black
/// bytes while one is, so sparse rows cost about one step per byte.
pub(crate) fn row_runs(row: &[u8], left: u32, right: u32, runs: &mut Vec<(u32, u32)>) {
    let mut open: Option<u32> = None;
    let mut x = left;
    while x < right {
        let byte = row.get(to_usize(x / 8)).copied().unwrap_or(0);
        if x.is_multiple_of(8) && x.saturating_add(8) <= right {
            let skip = if open.is_some() {
                byte == u8::MAX
            } else {
                byte == 0
            };
            if skip {
                x = x.saturating_add(8);
                continue;
            }
        }
        let black = byte & (0x80 >> (x % 8)) != 0;
        match (black, open) {
            (true, None) => open = Some(x),
            (false, Some(start)) => {
                runs.push((start, x));
                open = None;
            }
            _ => {}
        }
        x = x.saturating_add(1);
    }
    if let Some(start) = open {
        runs.push((start, right));
    }
}

#[cfg(test)]
mod tests {
    use super::row_runs;

    fn runs(row: &[u8], left: u32, right: u32) -> Vec<(u32, u32)> {
        let mut out = Vec::new();
        row_runs(row, left, right, &mut out);
        out
    }

    #[test]
    fn finds_runs_across_byte_boundaries() {
        let row = [0b0000_0111, 0xFF, 0b1000_0001, 0x00, 0b1100_0000];
        assert_eq!(
            runs(&row, 0, 40),
            vec![(5, 17), (23, 24), (32, 34)],
            "full row"
        );
        assert_eq!(
            runs(&row, 6, 33),
            vec![(6, 17), (23, 24), (32, 33)],
            "clipped"
        );
        assert!(runs(&row, 24, 32).is_empty(), "white byte");
    }

    #[test]
    fn run_reaching_the_right_edge_is_closed() {
        assert_eq!(runs(&[0xFF, 0xFF], 0, 12), vec![(0, 12)], "edge run");
    }
}
