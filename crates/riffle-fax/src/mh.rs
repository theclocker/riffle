//! ITU-T T.4 one-dimensional (Modified Huffman) decoding.
//!
//! The decoder is deliberately tolerant: real-world fax files carry line
//! noise, so a scan line that fails to decode is concealed by repeating the
//! previous line (the behaviour fax machines use) and counted in the
//! [`DecodeReport`] rather than aborting the page.

use crate::bitmap::{Bitmap, MAX_DIMENSION};
use crate::bits::{BitOrder, BitReader};
use crate::error::FaxError;
use crate::tables::{BLACK_LOOKUP, Entry, LOOKUP_BITS, WHITE_LOOKUP};

/// Consecutive empty lines that mark return-to-control (RTC is six EOLs).
const RTC_EMPTY_LINES: u32 = 5;

/// Caller overrides for [`decode_mh`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DecodeOptions {
    /// Force a bit order instead of detecting it.
    pub bit_order: Option<BitOrder>,
    /// Force the page width instead of using the most common line width.
    pub width: Option<u32>,
}

/// What the decoder observed while decoding a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeReport {
    /// Bit order of a Huffman-coded page; `None` for byte-oriented formats.
    pub bit_order: Option<BitOrder>,
    /// Scan lines that failed to decode and were concealed.
    pub damaged_lines: u32,
    /// Scan lines whose width differed from the page width.
    pub irregular_lines: u32,
}

/// A decoded page together with its [`DecodeReport`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedPage {
    /// The page image.
    pub bitmap: Bitmap,
    /// Decoding diagnostics.
    pub report: DecodeReport,
}

/// One scan line: the cumulative end positions of its alternating
/// white/black runs, or a line that could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    Runs(Vec<u32>),
    Damaged,
}

impl Line {
    fn width(&self) -> Option<u32> {
        match self {
            Self::Runs(ends) => ends.last().copied(),
            Self::Damaged => None,
        }
    }
}

/// Decodes a raw T.4 1-D bitstream (EOL-delimited scan lines) into a page.
///
/// # Errors
/// [`FaxError::NoScanLines`] when nothing decodes, and
/// [`FaxError::TooManyDamagedLines`] when more than half the lines are
/// damaged or disagree on the page width (the data is almost certainly
/// not MH-coded).
pub fn decode_mh(data: &[u8], options: DecodeOptions) -> Result<DecodedPage, FaxError> {
    let (bit_order, lines) = options.bit_order.map_or_else(
        || detect_order(data),
        |order| (order, scan_lines(data, order)),
    );
    let total = u32::try_from(lines.len()).map_err(|_overflow| FaxError::InvalidDimensions {
        width: 0,
        height: u32::MAX,
    })?;
    let damaged = u32::try_from(lines.iter().filter(|line| **line == Line::Damaged).count())
        .unwrap_or(u32::MAX);
    if total == damaged {
        return Err(FaxError::NoScanLines);
    }
    if damaged.saturating_mul(2) > total {
        return Err(FaxError::TooManyDamagedLines { damaged, total });
    }
    let width = match options.width {
        Some(width) => width,
        None => most_common_width(&lines).ok_or(FaxError::NoScanLines)?,
    };
    // Every scan line of a genuine page has the same width; noise that
    // happens to contain EOL patterns decodes into lines of random widths.
    let consistent = lines
        .iter()
        .filter(|line| line.width() == Some(width))
        .count();
    if consistent.saturating_mul(2) < lines.len() {
        let inconsistent =
            u32::try_from(lines.len().saturating_sub(consistent)).unwrap_or(u32::MAX);
        return Err(FaxError::TooManyDamagedLines {
            damaged: inconsistent,
            total,
        });
    }
    let mut bitmap = Bitmap::new(width, total)?;
    let mut irregular_lines = 0_u32;
    for (y, line) in (0_u32..).zip(&lines) {
        match line {
            Line::Runs(ends) => {
                if ends.last().copied() != Some(width) {
                    irregular_lines = irregular_lines.saturating_add(1);
                }
                // Run ends alternate white/black, so each pair bounds a black run.
                let (black_runs, _) = ends.as_chunks::<2>();
                for &[start, end] in black_runs {
                    bitmap.fill_black(y, start, end);
                }
            }
            Line::Damaged => {
                if let Some(previous) = y.checked_sub(1) {
                    bitmap.copy_row(previous, y);
                }
            }
        }
    }
    Ok(DecodedPage {
        bitmap,
        report: DecodeReport {
            bit_order: Some(bit_order),
            damaged_lines: damaged,
            irregular_lines,
        },
    })
}

/// Tries LSB-first (the PC fax-board convention) and falls back to
/// MSB-first when that decodes more lines cleanly.
fn detect_order(data: &[u8]) -> (BitOrder, Vec<Line>) {
    let good = |lines: &[Line]| lines.iter().filter(|line| **line != Line::Damaged).count();
    let lsb = scan_lines(data, BitOrder::LsbFirst);
    let lsb_good = good(&lsb);
    // Accept LSB-first when at least 90% of its lines decode cleanly.
    if lsb_good > 0 && lsb_good.saturating_mul(10) >= lsb.len().saturating_mul(9) {
        return (BitOrder::LsbFirst, lsb);
    }
    let msb = scan_lines(data, BitOrder::MsbFirst);
    if good(&msb) > lsb_good {
        (BitOrder::MsbFirst, msb)
    } else {
        (BitOrder::LsbFirst, lsb)
    }
}

/// Splits the stream into scan lines, trimming damaged lines from both
/// ends (leading headers and trailing padding commonly fail to decode).
fn scan_lines(data: &[u8], order: BitOrder) -> Vec<Line> {
    let mut reader = BitReader::new(data, order);
    let mut lines = Vec::new();
    if !reader.skip_past_eol() {
        return lines;
    }
    let mut empty_run = 0_u32;
    loop {
        match decode_line(&mut reader) {
            Some(ends) if ends.is_empty() => {
                empty_run = empty_run.saturating_add(1);
                if empty_run >= RTC_EMPTY_LINES && !lines.is_empty() {
                    break;
                }
            }
            Some(ends) => {
                empty_run = 0;
                lines.push(Line::Runs(ends));
            }
            None => {
                empty_run = 0;
                lines.push(Line::Damaged);
            }
        }
        if !reader.skip_past_eol() {
            break;
        }
    }
    let first = lines
        .iter()
        .position(|line| *line != Line::Damaged)
        .unwrap_or(lines.len());
    let last = lines
        .iter()
        .rposition(|line| *line != Line::Damaged)
        .map_or(first, |i| i.saturating_add(1));
    lines.truncate(last);
    lines.drain(..first);
    lines
}

/// Decodes runs until the next EOL/fill. `None` marks a damaged line.
fn decode_line(reader: &mut BitReader) -> Option<Vec<u32>> {
    let mut ends = Vec::new();
    let mut position = 0_u32;
    let mut white = true;
    // Nine zeros cannot start any run code (white codes have at most seven
    // leading zeros, black at most six), so they mark fill or EOL.
    while reader.remaining() > 0 && reader.peek(9) != 0 {
        let table = if white { &WHITE_LOOKUP } else { &BLACK_LOOKUP };
        position = position.checked_add(decode_run(reader, table)?)?;
        if position > MAX_DIMENSION {
            return None;
        }
        ends.push(position);
        white = !white;
    }
    Some(ends)
}

/// Decodes one run: any make-up codes followed by a terminating code.
fn decode_run(reader: &mut BitReader, table: &[Entry]) -> Option<u32> {
    let mut total = 0_u32;
    loop {
        let index = usize::try_from(reader.peek(LOOKUP_BITS)).ok()?;
        let entry = table.get(index).copied().filter(|entry| entry.length > 0)?;
        if usize::from(entry.length) > reader.remaining() {
            return None;
        }
        reader.consume(usize::from(entry.length));
        total = total.checked_add(u32::from(entry.run))?;
        if entry.run < 64 {
            return Some(total);
        }
    }
}

fn most_common_width(lines: &[Line]) -> Option<u32> {
    let mut widths: Vec<u32> = lines.iter().filter_map(Line::width).collect();
    widths.sort_unstable();
    widths
        .chunk_by(|a, b| a == b)
        .max_by_key(|group| group.len())
        .and_then(|group| group.first().copied())
}

#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "fixtures compute expected values"
)]
mod tests {
    use super::{DecodeOptions, decode_mh};
    use crate::bits::BitOrder;
    use crate::error::FaxError;

    /// Packs a string of '0'/'1' (spaces ignored) into MSB-first bytes.
    fn pack(bits: &str) -> Vec<u8> {
        let bits: Vec<u8> = bits.bytes().filter(|b| *b != b' ').collect();
        bits.chunks(8)
            .map(|chunk| {
                chunk.iter().enumerate().fold(0_u8, |acc, (i, bit)| {
                    acc | (u8::from(*bit == b'1') << (7 - i))
                })
            })
            .collect()
    }

    const EOL: &str = "000000000001";

    #[test]
    fn decodes_two_simple_lines() {
        // Line 1: white 2 (0111), black 3 (10), white 3 (1000) => width 8.
        // Line 2: white 8 (10011).
        let stream = format!("{EOL} 0111 10 1000 {EOL} 10011 {EOL}");
        let options = DecodeOptions {
            bit_order: Some(BitOrder::MsbFirst),
            width: None,
        };
        let page = decode_mh(&pack(&stream), options).unwrap();
        assert_eq!((page.bitmap.width(), page.bitmap.height()), (8, 2));
        let row: Vec<bool> = (0..8).map(|x| page.bitmap.is_black(x, 0)).collect();
        assert_eq!(row, [false, false, true, true, true, false, false, false]);
        assert_eq!(page.bitmap.black_pixel_count(), 3);
        assert_eq!(page.report.damaged_lines, 0);
    }

    #[test]
    fn detects_lsb_first_streams() {
        let stream = format!("{EOL} 0111 10 1000 {EOL} 10011 {EOL} ");
        let reversed: Vec<u8> = pack(&stream)
            .iter()
            .map(|byte| byte.reverse_bits())
            .collect();
        let page = decode_mh(&reversed, DecodeOptions::default()).unwrap();
        assert_eq!(page.report.bit_order, Some(BitOrder::LsbFirst));
        assert_eq!(page.bitmap.black_pixel_count(), 3);
    }

    #[test]
    fn conceals_damaged_lines_with_previous_line() {
        // The second line holds white 2 followed by "000000001": no black
        // code starts with eight zeros, so the line is damaged.
        let stream = format!(
            "{EOL} 0111 10 1000 {EOL} 0111 000000001 {EOL} 0111 10 1000 {EOL} 0111 10 1000 {EOL}"
        );
        let options = DecodeOptions {
            bit_order: Some(BitOrder::MsbFirst),
            width: None,
        };
        let page = decode_mh(&pack(&stream), options).unwrap();
        assert_eq!(page.bitmap.height(), 4);
        assert_eq!(page.report.damaged_lines, 1);
        assert!(
            page.bitmap.is_black(2, 1),
            "damaged line repeats the previous one"
        );
    }

    #[test]
    fn rejects_non_fax_data() {
        // xorshift32 noise: unlike a repeating byte cycle it cannot produce
        // a run of identical "lines".
        let mut state = 0x9E37_79B9_u32;
        let noise: Vec<u8> = (0..16_384)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state.to_le_bytes()[0]
            })
            .collect();
        assert!(decode_mh(&noise, DecodeOptions::default()).is_err());
        assert_eq!(
            decode_mh(&[], DecodeOptions::default()),
            Err(FaxError::NoScanLines)
        );
    }
}
