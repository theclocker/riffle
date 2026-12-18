//! One-bit PCX pages, as stored inside Intel SatisFAXtion DCX files.

use crate::bitmap::Bitmap;
use crate::error::FaxError;
use crate::mh::{DecodeReport, DecodedPage};

/// Size of the fixed PCX header.
const HEADER_LEN: usize = 128;

/// The fields of a PCX header that a bilevel fax page needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PcxHeader {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) bytes_per_line: usize,
    pub(crate) horizontal_dpi: u16,
    pub(crate) vertical_dpi: u16,
}

fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_le_bytes([*bytes.first()?, *bytes.get(1)?]))
}

fn i16_at(data: &[u8], offset: usize) -> Option<i32> {
    u16_at(data, offset).map(|value| i32::from(value.cast_signed()))
}

/// Validates a PCX header the way `U32FAX.FIO` does (manufacturer `0x0A`,
/// RLE, one bit per pixel, one plane), but takes the height from
/// `Ymax - Ymin + 1` instead of scanning to the end of the file, which
/// would run into the next page of a multi-page DCX.
pub(crate) fn parse_header(page: &[u8]) -> Result<PcxHeader, FaxError> {
    let truncated = FaxError::Truncated {
        needed: HEADER_LEN,
        found: page.len(),
    };
    let header = page.get(..HEADER_LEN).ok_or(truncated)?;
    let field = |offset: usize| header.get(offset).copied();
    let is_bilevel_rle_pcx = field(0) == Some(0x0A)
        && field(1).is_some_and(|version| version <= 5)
        && field(2) == Some(1)
        && field(3) == Some(1)
        && field(65) == Some(1);
    if !is_bilevel_rle_pcx {
        return Err(FaxError::UnrecognisedFormat);
    }
    let coordinate = |offset| i16_at(header, offset).ok_or(FaxError::UnrecognisedFormat);
    let (x_min, y_min, x_max, y_max) = (
        coordinate(4)?,
        coordinate(6)?,
        coordinate(8)?,
        coordinate(10)?,
    );
    // Coordinates are i16 widened to i32, so these spans cannot overflow.
    let span = |low: i32, high: i32| u32::try_from(high.saturating_sub(low).saturating_add(1));
    let width = span(x_min, x_max).unwrap_or(0);
    let height = span(y_min, y_max).unwrap_or(0);
    let bytes_per_line = usize::from(u16_at(header, 66).unwrap_or(0));
    let minimum_line = usize::try_from(width.div_ceil(8)).unwrap_or(usize::MAX);
    if width == 0 || height == 0 || bytes_per_line < minimum_line {
        return Err(FaxError::InvalidDimensions { width, height });
    }
    // The plugin falls back to 200 dpi when a resolution field is unset.
    let dpi = |offset| {
        u16_at(header, offset)
            .filter(|&dpi| dpi > 0 && dpi < 10_000)
            .unwrap_or(200)
    };
    Ok(PcxHeader {
        width,
        height,
        bytes_per_line,
        horizontal_dpi: dpi(12),
        vertical_dpi: dpi(14),
    })
}

/// Decodes the RLE body of a page. PCX stores 1 = white, so rows are
/// inverted into the crate's 1 = black convention. Rows missing at the end
/// of a truncated page are left white and reported as damaged.
pub(crate) fn decode(page: &[u8], header: &PcxHeader) -> Result<DecodedPage, FaxError> {
    let mut bitmap = Bitmap::new(header.width, header.height)?;
    let body = page.get(HEADER_LEN..).unwrap_or_default();
    let mut stream = RleBytes {
        data: body,
        position: 0,
        pending: None,
    };
    let mut row = vec![0_u8; header.bytes_per_line];
    let mut complete_rows = 0_u32;
    for y in 0..header.height {
        let filled = row
            .iter_mut()
            .map_while(|slot| stream.next().map(|byte| *slot = byte))
            .count();
        if filled < row.len() {
            break;
        }
        bitmap.write_row_inverted(y, &row);
        complete_rows = complete_rows.saturating_add(1);
    }
    let damaged_lines = header.height.saturating_sub(complete_rows);
    if complete_rows == 0 {
        return Err(FaxError::NoScanLines);
    }
    Ok(DecodedPage {
        bitmap,
        report: DecodeReport {
            bit_order: None,
            damaged_lines,
            irregular_lines: 0,
        },
    })
}

/// Iterates the bytes produced by PCX run-length encoding: a byte with the
/// top two bits set repeats the following byte `b & 0x3F` times; any other
/// byte is a literal. Runs may cross row boundaries, which some encoders do.
struct RleBytes<'a> {
    data: &'a [u8],
    position: usize,
    pending: Option<(u8, u8)>,
}

impl Iterator for RleBytes<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        loop {
            if let Some((value, count)) = self.pending {
                self.pending = count
                    .checked_sub(1)
                    .filter(|&left| left > 0)
                    .map(|left| (value, left));
                return Some(value);
            }
            let byte = *self.data.get(self.position)?;
            self.position = self.position.saturating_add(1);
            if byte & 0xC0 != 0xC0 {
                return Some(byte);
            }
            let value = *self.data.get(self.position)?;
            self.position = self.position.saturating_add(1);
            let count = byte & 0x3F;
            if count > 0 {
                self.pending = Some((value, count));
            }
        }
    }
}

#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "fixtures compute expected values"
)]
pub(crate) mod tests {
    use super::{decode, parse_header};
    use crate::error::FaxError;

    /// Builds a 1-bpp PCX page; `rows` hold packed bits with 1 = black.
    pub(crate) fn pcx_page(width: u16, rows: &[Vec<u8>]) -> Vec<u8> {
        let bytes_per_line = width.div_ceil(8);
        let height = u16::try_from(rows.len()).unwrap_or(u16::MAX);
        let mut page = vec![0_u8; 128];
        let header = [0x0A_u8, 5, 1, 1];
        page.splice(0..4, header);
        let mut put = |offset: usize, value: u16| {
            page.splice(offset..offset + 2, value.to_le_bytes());
        };
        put(8, width - 1);
        put(10, height - 1);
        put(12, 200);
        put(14, 200);
        put(66, bytes_per_line);
        if let Some(planes) = page.get_mut(65) {
            *planes = 1;
        }
        for row in rows {
            for &byte in row {
                let stored = !byte;
                if stored & 0xC0 == 0xC0 {
                    page.extend([0xC1, stored]);
                } else {
                    page.push(stored);
                }
            }
        }
        page
    }

    #[test]
    fn decodes_and_inverts_rows() {
        let page = pcx_page(12, &[vec![0b1000_0000, 0b0001_0000], vec![0, 0]]);
        let header = parse_header(&page).unwrap();
        assert_eq!(
            (header.width, header.height, header.bytes_per_line),
            (12, 2, 2)
        );
        let decoded = decode(&page, &header).unwrap();
        assert!(decoded.bitmap.is_black(0, 0));
        assert!(decoded.bitmap.is_black(11, 0));
        assert!(!decoded.bitmap.is_black(1, 0));
        assert_eq!(
            decoded.bitmap.black_pixel_count(),
            2,
            "padding bits stay white"
        );
    }

    #[test]
    fn expands_runs_across_rows() {
        let mut page = pcx_page(8, &[vec![0], vec![0], vec![0]]);
        page.truncate(128);
        page.extend([0xC3, 0x00]); // three stored 0x00 bytes = three black rows
        let decoded = decode(&page, &parse_header(&page).unwrap()).unwrap();
        assert_eq!(decoded.bitmap.black_pixel_count(), 24);
    }

    #[test]
    fn truncated_pages_report_missing_rows() {
        let mut page = pcx_page(8, &[vec![0xFF], vec![0xFF], vec![0xFF]]);
        page.truncate(129);
        let decoded = decode(&page, &parse_header(&page).unwrap()).unwrap();
        assert_eq!(decoded.report.damaged_lines, 2);
    }

    #[test]
    fn rejects_colour_pcx() {
        let mut page = pcx_page(8, &[vec![0]]);
        if let Some(bits) = page.get_mut(3) {
            *bits = 8;
        }
        assert_eq!(parse_header(&page), Err(FaxError::UnrecognisedFormat));
    }
}
