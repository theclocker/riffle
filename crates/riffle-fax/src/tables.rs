//! ITU-T T.4 Modified Huffman run-length code tables.
//!
//! The tables are expanded at compile time into 13-bit direct lookup tables:
//! the next 13 bits of the stream index an [`Entry`] holding the code length
//! and the run length it encodes.

/// Longest code word in the tables (black make-up codes).
pub(crate) const LOOKUP_BITS: u32 = 13;
const LOOKUP_SIZE: usize = 1 << LOOKUP_BITS;

/// One decoded code word; `length == 0` marks an invalid bit pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Entry {
    /// Number of bits in the code word.
    pub(crate) length: u8,
    /// Run length the code encodes (make-up codes are multiples of 64).
    pub(crate) run: u16,
}

const INVALID: Entry = Entry { length: 0, run: 0 };

/// T.4 Table 2 — white terminating codes and Table 3 — white make-up codes.
const WHITE: &[(u16, &str)] = &[
    (0, "00110101"),
    (1, "000111"),
    (2, "0111"),
    (3, "1000"),
    (4, "1011"),
    (5, "1100"),
    (6, "1110"),
    (7, "1111"),
    (8, "10011"),
    (9, "10100"),
    (10, "00111"),
    (11, "01000"),
    (12, "001000"),
    (13, "000011"),
    (14, "110100"),
    (15, "110101"),
    (16, "101010"),
    (17, "101011"),
    (18, "0100111"),
    (19, "0001100"),
    (20, "0001000"),
    (21, "0010111"),
    (22, "0000011"),
    (23, "0000100"),
    (24, "0101000"),
    (25, "0101011"),
    (26, "0010011"),
    (27, "0100100"),
    (28, "0011000"),
    (29, "00000010"),
    (30, "00000011"),
    (31, "00011010"),
    (32, "00011011"),
    (33, "00010010"),
    (34, "00010011"),
    (35, "00010100"),
    (36, "00010101"),
    (37, "00010110"),
    (38, "00010111"),
    (39, "00101000"),
    (40, "00101001"),
    (41, "00101010"),
    (42, "00101011"),
    (43, "00101100"),
    (44, "00101101"),
    (45, "00000100"),
    (46, "00000101"),
    (47, "00001010"),
    (48, "00001011"),
    (49, "01010010"),
    (50, "01010011"),
    (51, "01010100"),
    (52, "01010101"),
    (53, "00100100"),
    (54, "00100101"),
    (55, "01011000"),
    (56, "01011001"),
    (57, "01011010"),
    (58, "01011011"),
    (59, "01001010"),
    (60, "01001011"),
    (61, "00110010"),
    (62, "00110011"),
    (63, "00110100"),
    (64, "11011"),
    (128, "10010"),
    (192, "010111"),
    (256, "0110111"),
    (320, "00110110"),
    (384, "00110111"),
    (448, "01100100"),
    (512, "01100101"),
    (576, "01101000"),
    (640, "01100111"),
    (704, "011001100"),
    (768, "011001101"),
    (832, "011010010"),
    (896, "011010011"),
    (960, "011010100"),
    (1024, "011010101"),
    (1088, "011010110"),
    (1152, "011010111"),
    (1216, "011011000"),
    (1280, "011011001"),
    (1344, "011011010"),
    (1408, "011011011"),
    (1472, "010011000"),
    (1536, "010011001"),
    (1600, "010011010"),
    (1664, "011000"),
    (1728, "010011011"),
];

/// T.4 Table 2 — black terminating codes and Table 3 — black make-up codes.
const BLACK: &[(u16, &str)] = &[
    (0, "0000110111"),
    (1, "010"),
    (2, "11"),
    (3, "10"),
    (4, "011"),
    (5, "0011"),
    (6, "0010"),
    (7, "00011"),
    (8, "000101"),
    (9, "000100"),
    (10, "0000100"),
    (11, "0000101"),
    (12, "0000111"),
    (13, "00000100"),
    (14, "00000111"),
    (15, "000011000"),
    (16, "0000010111"),
    (17, "0000011000"),
    (18, "0000001000"),
    (19, "00001100111"),
    (20, "00001101000"),
    (21, "00001101100"),
    (22, "00000110111"),
    (23, "00000101000"),
    (24, "00000010111"),
    (25, "00000011000"),
    (26, "000011001010"),
    (27, "000011001011"),
    (28, "000011001100"),
    (29, "000011001101"),
    (30, "000001101000"),
    (31, "000001101001"),
    (32, "000001101010"),
    (33, "000001101011"),
    (34, "000011010010"),
    (35, "000011010011"),
    (36, "000011010100"),
    (37, "000011010101"),
    (38, "000011010110"),
    (39, "000011010111"),
    (40, "000001101100"),
    (41, "000001101101"),
    (42, "000011011010"),
    (43, "000011011011"),
    (44, "000001010100"),
    (45, "000001010101"),
    (46, "000001010110"),
    (47, "000001010111"),
    (48, "000001100100"),
    (49, "000001100101"),
    (50, "000001010010"),
    (51, "000001010011"),
    (52, "000000100100"),
    (53, "000000110111"),
    (54, "000000111000"),
    (55, "000000100111"),
    (56, "000000101000"),
    (57, "000001011000"),
    (58, "000001011001"),
    (59, "000000101011"),
    (60, "000000101100"),
    (61, "000001011010"),
    (62, "000001100110"),
    (63, "000001100111"),
    (64, "0000001111"),
    (128, "000011001000"),
    (192, "000011001001"),
    (256, "000001011011"),
    (320, "000000110011"),
    (384, "000000110100"),
    (448, "000000110101"),
    (512, "0000001101100"),
    (576, "0000001101101"),
    (640, "0000001001010"),
    (704, "0000001001011"),
    (768, "0000001001100"),
    (832, "0000001001101"),
    (896, "0000001110010"),
    (960, "0000001110011"),
    (1024, "0000001110100"),
    (1088, "0000001110101"),
    (1152, "0000001110110"),
    (1216, "0000001110111"),
    (1280, "0000001010010"),
    (1344, "0000001010011"),
    (1408, "0000001010100"),
    (1472, "0000001010101"),
    (1536, "0000001011010"),
    (1600, "0000001011011"),
    (1664, "0000001100100"),
    (1728, "0000001100101"),
];

/// T.4 extended make-up codes (shared by both colours, for widths > 1728).
const EXTENDED: &[(u16, &str)] = &[
    (1792, "00000001000"),
    (1856, "00000001100"),
    (1920, "00000001101"),
    (1984, "000000010010"),
    (2048, "000000010011"),
    (2112, "000000010100"),
    (2176, "000000010101"),
    (2240, "000000010110"),
    (2304, "000000010111"),
    (2368, "000000011100"),
    (2432, "000000011101"),
    (2496, "000000011110"),
    (2560, "000000011111"),
];

/// Fills every lookup slot whose 13-bit prefix starts with `code`.
#[expect(
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::as_conversions,
    reason = "only evaluated at compile time; any overflow or bad index fails the build"
)]
const fn insert(table: &mut [Entry; LOOKUP_SIZE], codes: &[(u16, &str)]) {
    let mut index = 0;
    while index < codes.len() {
        let (run, pattern) = codes[index];
        let bits = pattern.as_bytes();
        let mut code: usize = 0;
        let mut bit = 0;
        while bit < bits.len() {
            code = (code << 1) | (bits[bit] == b'1') as usize;
            bit += 1;
        }
        let spare = LOOKUP_BITS as usize - bits.len();
        let first = code << spare;
        let last = (code + 1) << spare;
        let mut slot = first;
        while slot < last {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "code lengths are at most 13"
            )]
            let length = bits.len() as u8;
            table[slot] = Entry { length, run };
            slot += 1;
        }
        index += 1;
    }
}

#[expect(
    clippy::large_stack_arrays,
    reason = "only evaluated at compile time into a static"
)]
const fn build(codes: &[(u16, &str)]) -> [Entry; LOOKUP_SIZE] {
    let mut table = [INVALID; LOOKUP_SIZE];
    insert(&mut table, codes);
    insert(&mut table, EXTENDED);
    table
}

/// Direct lookup table for white runs.
pub(crate) static WHITE_LOOKUP: [Entry; LOOKUP_SIZE] = build(WHITE);
/// Direct lookup table for black runs.
pub(crate) static BLACK_LOOKUP: [Entry; LOOKUP_SIZE] = build(BLACK);

#[cfg(test)]
#[expect(
    clippy::arithmetic_side_effects,
    reason = "fixtures compute expected values"
)]
mod tests {
    use super::{BLACK_LOOKUP, Entry, WHITE_LOOKUP};

    fn lookup(table: &[Entry], pattern: &str) -> Option<Entry> {
        let mut index = 0_usize;
        for ch in pattern.chars() {
            index = (index << 1) | usize::from(ch == '1');
        }
        index <<= 13 - pattern.len();
        table.get(index).copied()
    }

    #[test]
    fn white_codes_resolve() {
        assert_eq!(
            lookup(&WHITE_LOOKUP, "0111"),
            Some(Entry { length: 4, run: 2 })
        );
        assert_eq!(
            lookup(&WHITE_LOOKUP, "010011011"),
            Some(Entry {
                length: 9,
                run: 1728
            })
        );
    }

    #[test]
    fn black_codes_resolve() {
        assert_eq!(
            lookup(&BLACK_LOOKUP, "11"),
            Some(Entry { length: 2, run: 2 })
        );
        assert_eq!(
            lookup(&BLACK_LOOKUP, "0000001100101"),
            Some(Entry {
                length: 13,
                run: 1728
            })
        );
    }

    #[test]
    fn extended_codes_are_shared() {
        assert_eq!(
            lookup(&WHITE_LOOKUP, "000000011111"),
            Some(Entry {
                length: 12,
                run: 2560
            })
        );
        assert_eq!(
            lookup(&BLACK_LOOKUP, "000000011111"),
            Some(Entry {
                length: 12,
                run: 2560
            })
        );
    }

    #[test]
    fn every_code_round_trips() {
        // A prefix collision would let a later code overwrite an earlier one's
        // slots, so every code must still resolve to itself.
        for (table, codes) in [(&WHITE_LOOKUP, super::WHITE), (&BLACK_LOOKUP, super::BLACK)] {
            for &(run, pattern) in codes.iter().chain(super::EXTENDED) {
                let expected = u8::try_from(pattern.len())
                    .ok()
                    .map(|length| Entry { length, run });
                assert_eq!(lookup(table, pattern), expected, "code {pattern}");
            }
        }
    }
}
