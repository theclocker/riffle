//! Pages from image files and PDFs, as 1-bit pages like the fax formats.
//!
//! Image files (PNG, JPEG, TIFF, GIF, BMP, WebP) and PDFs become the same
//! pages the fax formats produce, so cleanup, thumbnails, the reader and
//! printing treat every tab alike.
//!
//! Images are decoded by the pure-Rust `image` crate; PDF pages are drawn
//! by `hayro`, a pure-Rust PDF renderer, at the 200 dpi of the original fax
//! scans. Grey or colour pixels become black or white with Otsu's
//! threshold, which separates ink from paper on scanned and digital tabs.

use std::path::Path;
use std::sync::Arc;

use riffle_fax::Bitmap;

use crate::error::LibraryError;

/// PDF pages are drawn at this resolution, matching the fax scans.
const PDF_DPI: f32 = 200.0;
/// PDF user space has 72 points per inch.
const PDF_POINTS_PER_INCH: f32 = 72.0;

/// Loads one image file as a page.
///
/// # Errors
/// I/O errors, or [`LibraryError::Raster`] for an unreadable image.
pub fn image_page(path: &Path) -> Result<Bitmap, LibraryError> {
    let image = image::open(path).map_err(|error| raster_error(path, error))?;
    let gray = image.to_luma8();
    let (width, height) = gray.dimensions();
    threshold(path, width, height, gray.as_raw())
}

/// How many pages a PDF has.
///
/// # Errors
/// I/O errors, or [`LibraryError::Raster`] for an unreadable PDF.
pub fn pdf_page_count(path: &Path) -> Result<usize, LibraryError> {
    Ok(open_pdf(path)?.pages().len())
}

/// Draws page `index` of a PDF at the resolution of the fax scans.
///
/// # Errors
/// I/O errors, a missing page, or [`LibraryError::Raster`].
pub fn pdf_page(path: &Path, index: usize) -> Result<Bitmap, LibraryError> {
    pdf_page_at(path, index, PDF_DPI)
}

/// Draws page `index` of a PDF at `dpi` dots per inch, for a printer.
///
/// # Errors
/// I/O errors, a missing page, or [`LibraryError::Raster`].
pub fn pdf_page_at(path: &Path, index: usize, dpi: f32) -> Result<Bitmap, LibraryError> {
    let pdf = open_pdf(path)?;
    let page = pdf
        .pages()
        .get(index)
        .ok_or_else(|| raster_error(path, format!("it has no page {}", index.saturating_add(1))))?;
    let scale = dpi / PDF_POINTS_PER_INCH;
    let pixmap = hayro::render(
        page,
        &hayro::RenderCache::new(),
        &hayro::hayro_interpret::InterpreterSettings::default(),
        &hayro::RenderSettings::default(),
        &hayro::PixmapSettings {
            x_scale: scale,
            y_scale: scale,
            bg_color: hayro::vello_cpu::color::palette::css::WHITE,
        },
    );
    let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
    // Over a white background every pixel is opaque, so premultiplied RGBA
    // is plain RGBA here.
    let gray: Vec<u8> = pixmap
        .data_as_u8_slice()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[red, green, blue, _]| luma(*red, *green, *blue))
        .collect();
    threshold(path, width, height, &gray)
}

fn open_pdf(path: &Path) -> Result<hayro::hayro_syntax::Pdf, LibraryError> {
    let bytes = std::fs::read(path).map_err(|source| LibraryError::io("reading", path, source))?;
    hayro::hayro_syntax::Pdf::new(Arc::new(bytes))
        .map_err(|error| raster_error(path, format!("{error:?}")))
}

/// Rec. 601 luma of an sRGB pixel.
fn luma(red: u8, green: u8, blue: u8) -> u8 {
    let weighted = u32::from(red) * 299 + u32::from(green) * 587 + u32::from(blue) * 114;
    u8::try_from(weighted / 1000).unwrap_or(u8::MAX)
}

/// Packs grey pixels into a 1-bit page: darker than Otsu's threshold is ink.
fn threshold(path: &Path, width: u32, height: u32, gray: &[u8]) -> Result<Bitmap, LibraryError> {
    let cut = otsu(gray);
    let stride = usize::try_from(width.div_ceil(8)).unwrap_or(usize::MAX);
    let columns = usize::try_from(width).unwrap_or(usize::MAX);
    let mut packed = Vec::with_capacity(stride.saturating_mul(gray.len() / columns.max(1)));
    for row in gray.chunks(columns.max(1)) {
        let mut bytes = vec![0_u8; stride];
        for (column, &value) in row.iter().enumerate() {
            if value < cut
                && let Some(byte) = bytes.get_mut(column / 8)
            {
                *byte |= 0x80 >> (column % 8);
            }
        }
        packed.extend_from_slice(&bytes);
    }
    Bitmap::from_packed(width, height, packed).map_err(|source| LibraryError::Fax {
        path: path.to_path_buf(),
        source,
    })
}

/// Otsu's threshold: the grey level that best splits the histogram into
/// ink and paper. Pages that are all one shade fall back to mid-grey.
fn otsu(gray: &[u8]) -> u8 {
    let mut histogram = [0_u64; 256];
    for &value in gray {
        if let Some(count) = histogram.get_mut(usize::from(value)) {
            *count = count.saturating_add(1);
        }
    }
    let total: u64 = histogram.iter().sum();
    let weighted_total: u64 = histogram
        .iter()
        .zip(0_u64..)
        .map(|(count, level)| count.saturating_mul(level))
        .sum();
    let (mut below, mut below_weighted) = (0_u64, 0_u64);
    let (mut best, mut best_variance) = (128_u8, 0.0_f64);
    for (level, count) in (0_u8..=u8::MAX).zip(histogram) {
        below = below.saturating_add(count);
        below_weighted = below_weighted.saturating_add(count.saturating_mul(u64::from(level)));
        let above = total.saturating_sub(below);
        if below == 0 || above == 0 {
            continue;
        }
        let mean_below = to_f64(below_weighted) / to_f64(below);
        let mean_above = to_f64(weighted_total.saturating_sub(below_weighted)) / to_f64(above);
        let variance = to_f64(below) * to_f64(above) * (mean_below - mean_above).powi(2);
        if variance > best_variance {
            best_variance = variance;
            best = level.saturating_add(1);
        }
    }
    best
}

#[expect(clippy::cast_precision_loss, reason = "pixel counts, statistics only")]
const fn to_f64(value: u64) -> f64 {
    value as f64
}

fn raster_error(path: &Path, message: impl std::fmt::Display) -> LibraryError {
    LibraryError::Raster {
        path: path.to_path_buf(),
        message: message.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{image_page, luma, otsu, pdf_page, pdf_page_count, threshold};
    use std::path::Path;

    #[test]
    fn otsu_splits_ink_from_paper() {
        let mut pixels = vec![240_u8; 900];
        pixels.extend(vec![20_u8; 100]);
        let cut = otsu(&pixels);
        assert!(cut > 20 && cut <= 240, "cut {cut}");
        assert_eq!(otsu(&[200; 10]), 128);
    }

    #[test]
    fn dark_pixels_become_ink() {
        let gray = [0, 255, 255, 0, 255, 255, 255, 255, 255, 0];
        let bitmap = threshold(Path::new("x"), 10, 1, &gray).unwrap();
        assert!(bitmap.is_black(0, 0) && bitmap.is_black(3, 0) && bitmap.is_black(9, 0));
        assert!(!bitmap.is_black(1, 0));
        assert_eq!(luma(255, 255, 255), 255);
        assert_eq!(luma(0, 0, 0), 0);
    }

    #[test]
    fn png_files_load_as_pages() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tab.png");
        let mut image = image::GrayImage::from_pixel(40, 20, image::Luma([255]));
        for x in 5..35 {
            image.put_pixel(x, 10, image::Luma([0]));
        }
        image.save(&path).unwrap();
        let page = image_page(&path).unwrap();
        assert_eq!((page.width(), page.height()), (40, 20));
        assert!(page.is_black(20, 10) && !page.is_black(20, 3));
        assert!(image_page(&directory.path().join("missing.png")).is_err());
    }

    #[test]
    fn pdfs_open_page_by_page() {
        // A two-page PDF made by Riffle's own exporter: a black bar on page 1.
        let stride = 400 / 8;
        let mut packed = vec![0_u8; stride * 560];
        for row in packed.chunks_mut(stride).skip(200).take(60) {
            row[6..44].fill(0xFF);
        }
        let ink = riffle_fax::Bitmap::from_packed(400, 560, packed).unwrap();
        let page = |bitmap| riffle_print::PrintPage {
            bitmap,
            resolution: riffle_fax::Resolution {
                horizontal_dpi: 200,
                vertical_dpi: 200,
            },
            quarter_turns: 0,
        };
        let pages = [page(ink), page(riffle_fax::Bitmap::new(400, 560).unwrap())];
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tab.pdf");
        riffle_print::export_pdf(&pages, &riffle_print::PrintOptions::default(), &path).unwrap();

        assert_eq!(pdf_page_count(&path).unwrap(), 2);
        let first = pdf_page(&path, 0).unwrap();
        let second = pdf_page(&path, 1).unwrap();
        assert!(
            first.width() > 1000,
            "drawn at 200 dpi, got {}",
            first.width()
        );
        assert!(first.black_pixel_count() > 50_000);
        assert!(second.black_pixel_count() < first.black_pixel_count() / 100);
        assert!(pdf_page(&path, 2).is_err());
    }
}
