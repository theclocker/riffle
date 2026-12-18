//! Bit-level reading of fax bitstreams.

/// Bit order of the code words inside each byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BitOrder {
    /// The first code bit is the least significant bit of a byte
    /// (TIFF `FillOrder = 2`; what PC fax boards and the samples use).
    LsbFirst,
    /// The first code bit is the most significant bit of a byte
    /// (TIFF `FillOrder = 1`).
    MsbFirst,
}

/// Reverses the bit order of every byte value, built at compile time.
#[expect(
    clippy::indexing_slicing,
    clippy::as_conversions,
    reason = "evaluated at compile time; an out-of-range index fails the build"
)]
const REVERSED: [u8; 256] = {
    let mut table = [0_u8; 256];
    let mut value: usize = 0;
    while value < 256 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "value is always < 256 inside the loop"
        )]
        let byte = value as u8;
        table[value] = byte.reverse_bits();
        value += 1;
    }
    table
};

/// An MSB-first bit cursor over a byte buffer.
///
/// Reads past the end yield zero bits, which the decoder interprets as fill,
/// so truncated input degrades gracefully instead of panicking.
#[derive(Debug)]
pub(crate) struct BitReader {
    data: Vec<u8>,
    position: usize,
}

impl BitReader {
    /// Creates a reader, normalising the buffer to MSB-first order.
    pub(crate) fn new(data: &[u8], order: BitOrder) -> Self {
        let data = match order {
            BitOrder::MsbFirst => data.to_vec(),
            BitOrder::LsbFirst => data
                .iter()
                .map(|&byte| REVERSED.get(usize::from(byte)).copied().unwrap_or(byte))
                .collect(),
        };
        Self { data, position: 0 }
    }

    /// Number of unread bits.
    pub(crate) const fn remaining(&self) -> usize {
        self.data
            .len()
            .saturating_mul(8)
            .saturating_sub(self.position)
    }

    /// Returns the next `count` bits (1..=24) as the low bits of a `u32`,
    /// without consuming them.
    pub(crate) fn peek(&self, count: u32) -> u32 {
        debug_assert!((1..=24).contains(&count), "peek width out of range");
        let byte_index = self.position / 8;
        let window = (0..4).fold(0_u32, |acc, offset| {
            let byte = self
                .data
                .get(byte_index.saturating_add(offset))
                .copied()
                .unwrap_or(0);
            (acc << 8) | u32::from(byte)
        });
        let shift = u32::try_from(self.position % 8).unwrap_or(0);
        (window << shift)
            .checked_shr(32_u32.saturating_sub(count))
            .unwrap_or(0)
    }

    /// Advances the cursor by `count` bits.
    pub(crate) const fn consume(&mut self, count: usize) {
        self.position = self.position.saturating_add(count);
    }

    /// Skips to the bit following the next EOL code (`0000 0000 0001`,
    /// i.e. at least eleven zeros followed by a one; extra zeros are fill).
    ///
    /// Returns `false` when the data ends before an EOL is found.
    pub(crate) fn skip_past_eol(&mut self) -> bool {
        let mut zeros = 0_usize;
        while self.remaining() > 0 {
            // Fast path: whole zero bytes on a byte boundary are fill.
            if self.position.is_multiple_of(8)
                && self.data.get(self.position / 8).copied() == Some(0)
            {
                zeros = zeros.saturating_add(8);
                self.position = self.position.saturating_add(8);
                continue;
            }
            let bit = self.peek(1);
            self.position = self.position.saturating_add(1);
            if bit == 0 {
                zeros = zeros.saturating_add(1);
            } else if zeros >= 11 {
                return true;
            } else {
                zeros = 0;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{BitOrder, BitReader};

    #[test]
    fn peek_reads_msb_first() {
        let reader = BitReader::new(&[0b1010_0000, 0xFF], BitOrder::MsbFirst);
        assert_eq!(reader.peek(3), 0b101);
        assert_eq!(reader.peek(12), 0b1010_0000_1111);
    }

    #[test]
    fn lsb_order_is_normalised() {
        let reader = BitReader::new(&[0b0000_0101], BitOrder::LsbFirst);
        assert_eq!(reader.peek(3), 0b101);
    }

    #[test]
    fn reading_past_the_end_yields_zero() {
        let mut reader = BitReader::new(&[0xFF], BitOrder::MsbFirst);
        reader.consume(4);
        assert_eq!(reader.peek(8), 0b1111_0000);
        assert_eq!(reader.remaining(), 4);
    }

    #[test]
    fn finds_eol_with_fill() {
        // 4 bits of junk, then 0000_0000 0000_0001 (fill + EOL), then 1.
        let mut reader = BitReader::new(&[0xF0, 0x00, 0x01, 0x80], BitOrder::MsbFirst);
        assert!(reader.skip_past_eol());
        assert_eq!(reader.peek(1), 1);
    }

    #[test]
    fn missing_eol_is_reported() {
        let mut reader = BitReader::new(&[0xFF, 0x0F], BitOrder::MsbFirst);
        assert!(!reader.skip_past_eol());
    }
}
