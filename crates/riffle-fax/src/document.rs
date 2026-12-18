//! Fax containers: format recognition, page lists and resolution.
//!
//! Signatures and layouts follow the reverse-engineered `U32FAX.FIO`
//! (see `docs/re/fax-formats.md`). Where the original was fragile this
//! implementation is deliberately more tolerant: Huffman-coded pages accept
//! EOLs at any bit alignment and conceal damaged lines instead of cutting
//! the page short, and DCX files expose every page instead of only the first.

use crate::error::FaxError;
use crate::mh::{DecodeOptions, DecodedPage, decode_mh};
use crate::pcx::{self, PcxHeader};

/// Hayes JT FAX header: an EOL, 167 fill bits and a byte-aligned EOL.
const HAYES_SIGNATURE: [u8; 23] = {
    let mut signature = [0_u8; 23];
    signature[1] = 0x40;
    signature[22] = 0x80;
    signature
};

/// SciFAX header: `"DT="` followed by a byte-aligned EOL.
const SCIFAX_SIGNATURE: [u8; 5] = *b"DT=\x00\x80";

/// DCX container magic, little-endian `0x3ADE68B1`.
const DCX_MAGIC: [u8; 4] = [0xB1, 0x68, 0xDE, 0x3A];

/// A DCX page table holds at most 1023 offsets followed by a zero.
const DCX_MAX_PAGES: usize = 1023;

/// Every Huffman-coded variant is fixed at 200 x 200 dpi by the plugin.
const PLUGIN_RESOLUTION: Resolution = Resolution {
    horizontal_dpi: 200,
    vertical_dpi: 200,
};

/// The fax container formats this crate understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FaxFormat {
    /// Hayes JT FAX (`.001`, `.002`, … one page per file).
    HayesJt,
    /// SciFAX (`.sci`).
    SciFax,
    /// Intel SatisFAXtion DCX: a page table of one-bit PCX images (`.dcx`).
    Dcx,
    /// Headerless T.4 1-D bitstream (`.fax`).
    GenericG3,
}

impl FaxFormat {
    /// Human-readable name, as the original plugin labelled it.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::HayesJt => "Hayes JT FAX",
            Self::SciFax => "SciFAX",
            Self::Dcx => "Intel SatisFAXtion (DCX)",
            Self::GenericG3 => "Generic FAX (G3 1-D)",
        }
    }

    /// Compression name for information panels.
    #[must_use]
    pub const fn compression(self) -> &'static str {
        match self {
            Self::HayesJt | Self::SciFax | Self::GenericG3 => "CCITT G3 1-D (Modified Huffman)",
            Self::Dcx => "PCX run-length",
        }
    }
}

/// Scan resolution in dots per inch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Resolution {
    /// Horizontal resolution.
    pub horizontal_dpi: u16,
    /// Vertical resolution.
    pub vertical_dpi: u16,
}

impl Resolution {
    /// Vertical stretch needed to display pixels with the right shape.
    #[must_use]
    pub fn aspect_ratio(self) -> f64 {
        if self.vertical_dpi == 0 || self.horizontal_dpi == 0 {
            return 1.0;
        }
        f64::from(self.horizontal_dpi) / f64::from(self.vertical_dpi)
    }

    /// Physical size in millimetres of a page `width` x `height` pixels.
    #[must_use]
    pub fn physical_size_mm(self, width: u32, height: u32) -> (f64, f64) {
        let millimetres = |pixels: u32, dpi: u16| {
            if dpi == 0 {
                0.0
            } else {
                f64::from(pixels) * 25.4 / f64::from(dpi)
            }
        };
        (
            millimetres(width, self.horizontal_dpi),
            millimetres(height, self.vertical_dpi),
        )
    }
}

#[derive(Debug, Clone)]
enum Page<'data> {
    Huffman(&'data [u8]),
    Pcx {
        data: &'data [u8],
        header: PcxHeader,
    },
}

/// A parsed fax file: its format, pages and resolution.
#[derive(Debug, Clone)]
pub struct FaxDocument<'data> {
    format: FaxFormat,
    resolution: Resolution,
    pages: Vec<Page<'data>>,
}

impl<'data> FaxDocument<'data> {
    /// Recognises the container and indexes its pages. Pixel data is only
    /// decoded by [`FaxDocument::decode_page`].
    ///
    /// # Errors
    /// [`FaxError::UnrecognisedFormat`] when no supported format matches, or
    /// a header error for a damaged DCX container.
    pub fn parse(data: &'data [u8]) -> Result<Self, FaxError> {
        // Both signatures end in an EOL, so the decoder can start at byte 0
        // and the first scan line is found exactly where the plugin starts.
        let huffman = |format| Self {
            format,
            resolution: PLUGIN_RESOLUTION,
            pages: vec![Page::Huffman(data)],
        };
        if data.starts_with(&HAYES_SIGNATURE) {
            return Ok(huffman(FaxFormat::HayesJt));
        }
        if data.starts_with(&SCIFAX_SIGNATURE) {
            return Ok(huffman(FaxFormat::SciFax));
        }
        if data.starts_with(&DCX_MAGIC) {
            return parse_dcx(data);
        }
        if looks_like_generic_g3(data) {
            return Ok(huffman(FaxFormat::GenericG3));
        }
        Err(FaxError::UnrecognisedFormat)
    }

    /// The detected container format.
    #[must_use]
    pub const fn format(&self) -> FaxFormat {
        self.format
    }

    /// The scan resolution (of the first page, for DCX).
    #[must_use]
    pub const fn resolution(&self) -> Resolution {
        self.resolution
    }

    /// Vertical stretch for display; see [`Resolution::aspect_ratio`].
    #[must_use]
    pub fn aspect_ratio(&self) -> f64 {
        self.resolution.aspect_ratio()
    }

    /// Number of pages.
    #[must_use]
    pub const fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Decodes page `index` (zero-based).
    ///
    /// # Errors
    /// [`FaxError::PageOutOfRange`] for a bad index, or any decoding error.
    pub fn decode_page(&self, index: usize) -> Result<DecodedPage, FaxError> {
        match self.pages.get(index) {
            Some(Page::Huffman(data)) => decode_mh(data, DecodeOptions::default()),
            Some(Page::Pcx { data, header }) => pcx::decode(data, header),
            None => Err(FaxError::PageOutOfRange {
                index,
                count: self.pages.len(),
            }),
        }
    }
}

/// Reads the DCX page table (little-endian offsets, zero-terminated) and
/// validates every page header up front.
fn parse_dcx(data: &[u8]) -> Result<FaxDocument<'_>, FaxError> {
    let offsets: Vec<usize> = data
        .get(4..)
        .unwrap_or_default()
        .as_chunks::<4>()
        .0
        .iter()
        .take(DCX_MAX_PAGES)
        .map(|&bytes| u32::from_le_bytes(bytes))
        .take_while(|&offset| offset != 0)
        .filter_map(|offset| usize::try_from(offset).ok())
        .collect();
    let mut pages = Vec::with_capacity(offsets.len());
    for (index, &start) in offsets.iter().enumerate() {
        let end = offsets
            .get(index.saturating_add(1))
            .copied()
            .filter(|&next| next > start)
            .unwrap_or(data.len());
        let page = data
            .get(start..end.min(data.len()))
            .ok_or(FaxError::Truncated {
                needed: start,
                found: data.len(),
            })?;
        pages.push(Page::Pcx {
            data: page,
            header: pcx::parse_header(page)?,
        });
    }
    let resolution = match pages.first() {
        Some(Page::Pcx { header, .. }) => Resolution {
            horizontal_dpi: header.horizontal_dpi,
            vertical_dpi: header.vertical_dpi,
        },
        _ => return Err(FaxError::NoScanLines),
    };
    Ok(FaxDocument {
        format: FaxFormat::Dcx,
        resolution,
        pages,
    })
}

/// A headerless G3 stream begins with an EOL within its first bytes:
/// at least eleven zero bits followed by a one, in either bit order.
fn looks_like_generic_g3(data: &[u8]) -> bool {
    let head = data.get(..16).unwrap_or(data);
    let leading_zero_bits = |lsb_first: bool| -> u32 {
        let mut zeros = 0_u32;
        for &byte in head {
            let byte = if lsb_first { byte.reverse_bits() } else { byte };
            if byte != 0 {
                return zeros.saturating_add(byte.leading_zeros());
            }
            zeros = zeros.saturating_add(8);
        }
        zeros
    };
    head.len() >= 2 && (leading_zero_bits(true) >= 11 || leading_zero_bits(false) >= 11)
}

#[cfg(test)]
mod tests {
    use super::{DCX_MAGIC, FaxDocument, FaxFormat, HAYES_SIGNATURE, looks_like_generic_g3};
    use crate::error::FaxError;
    use crate::pcx::tests::pcx_page;

    #[test]
    fn recognises_each_signature() {
        let hayes = [HAYES_SIGNATURE.as_slice(), &[0x00, 0x80]].concat();
        assert_eq!(
            FaxDocument::parse(&hayes).unwrap().format(),
            FaxFormat::HayesJt
        );
        assert_eq!(
            FaxDocument::parse(b"DT=\x00\x80\x00").unwrap().format(),
            FaxFormat::SciFax
        );
        assert_eq!(
            FaxDocument::parse(&[0x00, 0x08, 0x00]).unwrap().format(),
            FaxFormat::GenericG3
        );
    }

    #[test]
    fn generic_sniffing_needs_an_eol() {
        assert!(looks_like_generic_g3(&[0x00, 0x40, 0x00]));
        assert!(looks_like_generic_g3(&[0x00, 0x10, 0xFF]));
        assert!(!looks_like_generic_g3(b"GIF89a"));
        assert!(!looks_like_generic_g3(&[0x00]));
    }

    #[test]
    fn rejects_unknown_data() {
        assert_eq!(
            FaxDocument::parse(b"%PDF-1.7").err(),
            Some(FaxError::UnrecognisedFormat)
        );
    }

    #[test]
    fn page_index_is_checked() {
        let document = FaxDocument::parse(&[0x00, 0x40, 0x00, 0x80]).unwrap();
        assert_eq!(
            document.decode_page(3).err(),
            Some(FaxError::PageOutOfRange { index: 3, count: 1 })
        );
    }

    #[test]
    fn reads_every_dcx_page() {
        let first = pcx_page(16, &vec![vec![0xFF, 0x00]; 4]);
        let second = pcx_page(8, &vec![vec![0x0F]; 2]);
        let first_offset: u32 = 16;
        let second_offset = first_offset + u32::try_from(first.len()).unwrap_or(0);
        let mut file = DCX_MAGIC.to_vec();
        for value in [first_offset, second_offset, 0] {
            file.extend(value.to_le_bytes());
        }
        file.extend(&first);
        file.extend(&second);
        let document = FaxDocument::parse(&file).unwrap();
        assert_eq!(document.format(), FaxFormat::Dcx);
        assert_eq!(document.page_count(), 2);
        assert_eq!(document.resolution().horizontal_dpi, 200);
        let page_one = document.decode_page(0).unwrap();
        assert_eq!((page_one.bitmap.width(), page_one.bitmap.height()), (16, 4));
        assert_eq!(page_one.bitmap.black_pixel_count(), 32);
        let page_two = document.decode_page(1).unwrap();
        assert_eq!((page_two.bitmap.width(), page_two.bitmap.height()), (8, 2));
        assert_eq!(page_two.bitmap.black_pixel_count(), 8);
    }
}
