//! PDF export and printing.
//!
//! Riffle renders the pages into a PDF (bilevel scans embedded losslessly
//! as 1-bit images, scaled to the paper). To print, Windows' own print
//! window opens over Riffle and the PDF's pages go to the printer chosen
//! there. GPUI has no printing API, so that part talks to Windows directly.
//! Riffle ships for Windows only; development builds on other systems open
//! the PDF in the default viewer instead.

use std::path::Path;
#[cfg(not(windows))]
use std::process::Command;

use miniz_oxide::deflate::{CompressionLevel, compress_to_vec_zlib};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use riffle_fax::{Bitmap, Resolution};

#[cfg(any(windows, test))]
mod sheet;
#[cfg(windows)]
mod system_dialog;

#[cfg(windows)]
pub use system_dialog::print_with_system_dialog;

/// Points per inch in PDF user space.
const POINTS_PER_INCH: f32 = 72.0;
/// Height reserved above the page for the title line, in points.
const TITLE_BAND: f32 = 26.0;
/// Size of the title line, in points.
const TITLE_SIZE: f32 = 12.0;

/// Failures while exporting or handing off a print job.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PrintError {
    /// Nothing to print.
    #[error("there are no pages to print")]
    NoPages,
    /// Too many pages for the object numbering of one PDF.
    #[error("too many pages ({0}) for one document")]
    TooManyPages(usize),
    /// The PDF could not be written.
    #[error("could not write {path}: {source}")]
    Write {
        /// Destination.
        path: String,
        /// Cause.
        #[source]
        source: std::io::Error,
    },
    /// The print window or the system viewer could not be started.
    #[error("could not start printing: {0}")]
    Launch(#[source] std::io::Error),
    /// The system refused a printing step.
    #[error("could not print: {0}")]
    System(String),
    /// A page could not be drawn for the printer.
    #[error("could not print a page: {0}")]
    Page(String),
}

/// How a visit to the system's print window ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The pages are with the printer.
    Printed,
    /// The user closed the window without printing.
    Cancelled,
}

/// Draws page `index` at a resolution in dots per inch.
pub type DrawPage<'a> = dyn Fn(usize, f64) -> Result<Bitmap, String> + Sync + 'a;

/// What to print through the system's print window.
pub struct SystemPrint<'a> {
    /// The job's name in the printer queue.
    pub name: &'a str,
    /// How many pages there are.
    pub pages: usize,
    /// The window the print window belongs to (an `HWND`).
    pub owner: isize,
    /// Draws one page.
    pub draw: &'a DrawPage<'a>,
}

impl std::fmt::Debug for SystemPrint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SystemPrint")
            .field("name", &self.name)
            .field("pages", &self.pages)
            .finish_non_exhaustive()
    }
}

/// Paper sizes offered in the print sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PaperSize {
    /// ISO A4, 210 × 297 mm.
    #[default]
    A4,
    /// US Letter, 8.5 × 11 in.
    Letter,
}

impl PaperSize {
    /// Width and height in points.
    #[must_use]
    pub const fn points(self) -> (f32, f32) {
        match self {
            Self::A4 => (595.276, 841.89),
            Self::Letter => (612.0, 792.0),
        }
    }

    /// The conventional paper for the user's locale: Letter in the US and
    /// Canada (from `LC_PAPER`/`LANG`), A4 elsewhere.
    #[must_use]
    pub fn for_locale() -> Self {
        let locale = ["LC_PAPER", "LC_ALL", "LANG"]
            .iter()
            .find_map(|name| std::env::var(name).ok())
            .unwrap_or_default();
        if locale.contains("_US") || locale.contains("_CA") {
            Self::Letter
        } else {
            Self::A4
        }
    }
}

/// How a page is sized on paper.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scaling {
    /// Scale up or down to fill the printable area.
    #[default]
    Fit,
    /// Print at the scan's physical size (shrunk only if it would not fit).
    ActualSize,
}

/// Layout options for an export.
#[derive(Debug, Clone, PartialEq)]
pub struct PrintOptions {
    /// Paper size.
    pub paper: PaperSize,
    /// Sizing rule.
    pub scaling: Scaling,
    /// Blank margin on every side, in points.
    pub margin: f32,
    /// A title printed at the top of every sheet and stored as the PDF's
    /// document title. Characters outside Latin-1 print as `?` (the title
    /// uses the PDF reader's built-in Helvetica, so nothing is embedded).
    pub title: Option<String>,
}

impl Default for PrintOptions {
    fn default() -> Self {
        Self {
            paper: PaperSize::for_locale(),
            scaling: Scaling::Fit,
            margin: 18.0,
            title: None,
        }
    }
}

impl PrintOptions {
    /// The title, if one was given and is not blank.
    fn title_text(&self) -> Option<&str> {
        self.title
            .as_deref()
            .map(str::trim)
            .filter(|title| !title.is_empty())
    }
}

/// One page to export.
#[derive(Debug, Clone)]
pub struct PrintPage {
    /// The decoded scan.
    pub bitmap: Bitmap,
    /// Its resolution (for actual-size printing).
    pub resolution: Resolution,
    /// Clockwise quarter turns to apply, 0..=3.
    pub quarter_turns: u8,
}

/// Renders `pages` into a PDF document, one sheet per page.
///
/// # Errors
/// [`PrintError::NoPages`] for an empty list.
pub fn render_pdf(pages: &[PrintPage], options: &PrintOptions) -> Result<Vec<u8>, PrintError> {
    if pages.is_empty() {
        return Err(PrintError::NoPages);
    }
    let mut ids = RefAllocator::default();
    let catalog = ids.next()?;
    let tree = ids.next()?;
    let mut pdf = Pdf::new();
    let mut page_ids = Vec::with_capacity(pages.len());
    let (paper_width, paper_height) = options.paper.points();
    let image_name = Name(b"Scan");
    let font_name = Name(b"Title");
    let title = options.title_text().map(win_ansi);
    let font_id = if title.is_some() {
        Some(ids.next()?)
    } else {
        None
    };

    for page in pages {
        let (page_id, image_id, content_id) = (ids.next()?, ids.next()?, ids.next()?);
        page_ids.push(page_id);

        let mut sheet = pdf.page(page_id);
        sheet.media_box(Rect::new(0.0, 0.0, paper_width, paper_height));
        sheet.parent(tree);
        sheet.contents(content_id);
        let mut resources = sheet.resources();
        resources.x_objects().pair(image_name, image_id);
        if let Some(font_id) = font_id {
            resources.fonts().pair(font_name, font_id);
        }
        resources.finish();
        sheet.finish();

        write_image(&mut pdf, image_id, &page.bitmap);

        let placement = place(page, options);
        let mut content = Content::new();
        content.save_state();
        content.transform(placement.matrix());
        content.x_object(image_name);
        content.restore_state();
        if let Some(text) = &title {
            content.begin_text();
            content.set_font(font_name, TITLE_SIZE);
            content.next_line(options.margin, paper_height - options.margin - TITLE_SIZE);
            content.show(Str(text));
            content.end_text();
        }
        pdf.stream(content_id, &content.finish());
    }

    let count =
        i32::try_from(page_ids.len()).map_err(|_overflow| PrintError::TooManyPages(pages.len()))?;
    pdf.pages(tree).kids(page_ids).count(count);
    pdf.catalog(catalog).pages(tree);
    if let (Some(font_id), Some(name)) = (font_id, options.title_text()) {
        pdf.type1_font(font_id)
            .base_font(Name(b"Helvetica-Bold"))
            .encoding_predefined(Name(b"WinAnsiEncoding"));
        let info = ids.next()?;
        pdf.document_info(info).title(TextStr(name));
    }
    Ok(pdf.finish())
}

/// Renders and writes a PDF to `path`.
///
/// # Errors
/// Rendering errors, or [`PrintError::Write`].
pub fn export_pdf(
    pages: &[PrintPage],
    options: &PrintOptions,
    path: &Path,
) -> Result<(), PrintError> {
    let bytes = render_pdf(pages, options)?;
    std::fs::write(path, bytes).map_err(|source| PrintError::Write {
        path: path.display().to_string(),
        source,
    })
}

/// Opens `path` with the system's default viewer, for systems without
/// `print_with_system_dialog`.
///
/// # Errors
/// [`PrintError::Launch`] when the viewer cannot be started.
#[cfg(not(windows))]
pub fn open_with_system_viewer(path: &Path) -> Result<(), PrintError> {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    // The viewer outlives this call; the child handle is intentionally dropped.
    Command::new(opener)
        .arg(path)
        .spawn()
        .map(drop)
        .map_err(PrintError::Launch)
}

/// `text` in the `WinAnsiEncoding` used by the title font: Latin-1 passes
/// through, anything else becomes `?`.
fn win_ansi(text: &str) -> Vec<u8> {
    text.chars()
        .map(|character| match u8::try_from(u32::from(character)) {
            // 0x80–0x9F are other glyphs in WinAnsi; keep them out.
            Ok(byte) if !(0x80..0xA0).contains(&byte) && byte >= 0x20 => byte,
            _ => b'?',
        })
        .collect()
}

/// Sequential PDF object references.
#[derive(Debug, Default)]
struct RefAllocator(i32);

impl RefAllocator {
    fn next(&mut self) -> Result<Ref, PrintError> {
        self.0 = self
            .0
            .checked_add(1)
            .ok_or(PrintError::TooManyPages(usize::MAX))?;
        Ok(Ref::new(self.0))
    }
}

/// Embeds a page as a Flate-compressed 1-bit `DeviceGray` image.
///
/// PDF's `DeviceGray` treats 0 as black, the opposite of [`Bitmap`], so the bits are
/// inverted on the way in.
fn write_image(pdf: &mut Pdf, id: Ref, bitmap: &Bitmap) {
    let inverted: Vec<u8> = bitmap.as_bytes().iter().map(|byte| !byte).collect();
    let compressed = compress_to_vec_zlib(&inverted, CompressionLevel::DefaultLevel as u8);
    let mut image = pdf.image_xobject(id, &compressed);
    image.filter(Filter::FlateDecode);
    image.width(i32::try_from(bitmap.width()).unwrap_or(i32::MAX));
    image.height(i32::try_from(bitmap.height()).unwrap_or(i32::MAX));
    image.color_space().device_gray();
    image.bits_per_component(1);
    image.finish();
}

/// Where a page's image lands on the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placement {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    quarter_turns: u8,
}

impl Placement {
    /// Maps the image's unit square onto the placement box, rotated
    /// clockwise by the requested quarter turns.
    fn matrix(self) -> [f32; 6] {
        let Self {
            x,
            y,
            width,
            height,
            ..
        } = self;
        match self.quarter_turns % 4 {
            1 => [0.0, -height, width, 0.0, x, y + height],
            2 => [-width, 0.0, 0.0, -height, x + width, y + height],
            3 => [0.0, height, -width, 0.0, x + width, y],
            _ => [width, 0.0, 0.0, height, x, y],
        }
    }
}

/// Centres the (possibly rotated) page inside the printable area.
#[expect(
    clippy::cast_precision_loss,
    reason = "page dimensions are far below f32's exact range"
)]
fn place(page: &PrintPage, options: &PrintOptions) -> Placement {
    let (paper_width, paper_height) = options.paper.points();
    let band = if options.title_text().is_some() {
        TITLE_BAND
    } else {
        0.0
    };
    let usable_width = options.margin.mul_add(-2.0, paper_width).max(1.0);
    let usable_height = (options.margin.mul_add(-2.0, paper_height) - band).max(1.0);
    let dpi = |value: u16| if value == 0 { 200.0 } else { f32::from(value) };
    let natural_width =
        page.bitmap.width() as f32 * POINTS_PER_INCH / dpi(page.resolution.horizontal_dpi);
    let natural_height =
        page.bitmap.height() as f32 * POINTS_PER_INCH / dpi(page.resolution.vertical_dpi);
    let sideways = page.quarter_turns % 2 == 1;
    let (box_width, box_height) = if sideways {
        (natural_height, natural_width)
    } else {
        (natural_width, natural_height)
    };
    let fit = (usable_width / box_width).min(usable_height / box_height);
    let scale = match options.scaling {
        Scaling::Fit => fit,
        Scaling::ActualSize => fit.min(1.0),
    };
    let (width, height) = (box_width * scale, box_height * scale);
    Placement {
        x: (paper_width - width) / 2.0,
        // Centred in the area below the title band.
        y: (paper_height - band - height) / 2.0,
        width,
        height,
        quarter_turns: page.quarter_turns,
    }
}

#[cfg(test)]
mod tests {
    use super::{PaperSize, PrintOptions, PrintPage, Scaling, place, render_pdf};
    use riffle_fax::{Bitmap, Resolution};

    fn page(width: u32, height: u32, quarter_turns: u8) -> PrintPage {
        PrintPage {
            bitmap: Bitmap::new(width, height).unwrap(),
            resolution: Resolution {
                horizontal_dpi: 200,
                vertical_dpi: 200,
            },
            quarter_turns,
        }
    }

    fn options(scaling: Scaling) -> PrintOptions {
        PrintOptions {
            paper: PaperSize::A4,
            scaling,
            margin: 18.0,
            title: None,
        }
    }

    #[test]
    fn title_reserves_a_band_and_is_written() {
        let titled = PrintOptions {
            title: Some("  Blues in E — solo  ".into()),
            ..options(Scaling::Fit)
        };
        // A tall page is height-limited, so the title band shrinks it.
        let plain = place(&page(1000, 3000, 0), &options(Scaling::Fit));
        let with_title = place(&page(1000, 3000, 0), &titled);
        assert!(with_title.height < plain.height);
        let pdf = render_pdf(&[page(64, 64, 0)], &titled).unwrap();
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("Helvetica-Bold"));
        assert!(
            text.contains("Blues in E ? solo"),
            "non-Latin-1 dash becomes ?"
        );
        let blank = PrintOptions {
            title: Some("   ".into()),
            ..options(Scaling::Fit)
        };
        let untitled =
            String::from_utf8_lossy(&render_pdf(&[page(64, 64, 0)], &blank).unwrap()).into_owned();
        assert!(!untitled.contains("Helvetica"));
    }

    #[test]
    fn fit_fills_the_limiting_dimension_and_centres() {
        // The sample scans are narrower than A4, so width is the limit.
        let placement = place(&page(1688, 2330, 0), &options(Scaling::Fit));
        let (paper_width, paper_height) = PaperSize::A4.points();
        assert!(
            (placement.width - (paper_width - 36.0)).abs() < 0.01,
            "{placement:?}"
        );
        assert!(placement.height <= paper_height - 36.0);
        assert!((placement.y.mul_add(2.0, placement.height) - paper_height).abs() < 0.01);
    }

    #[test]
    fn actual_size_matches_the_scan_and_rotation_swaps_axes() {
        let actual = place(&page(1000, 1200, 0), &options(Scaling::ActualSize));
        assert!(
            (actual.width - 360.0).abs() < 0.01,
            "1000 px at 200 dpi = 5 in = 360 pt"
        );
        let turned = place(&page(1000, 1200, 1), &options(Scaling::ActualSize));
        assert!((turned.width - 432.0).abs() < 0.01);
        assert!((turned.height - 360.0).abs() < 0.01);
    }

    #[test]
    fn renders_a_multi_page_pdf() {
        let pages = vec![page(64, 80, 0), page(64, 80, 1), page(80, 64, 2)];
        let bytes = render_pdf(&pages, &options(Scaling::Fit)).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-"));
        assert!(text.contains("/Count 3"));
        assert_eq!(text.matches("/BitsPerComponent 1").count(), 3);
        assert!(render_pdf(&[], &options(Scaling::Fit)).is_err());
    }

    #[test]
    fn exports_a_real_sample() {
        if !std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/1.001"))
            .exists()
        {
            return;
        }
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/1.001");
        let bytes = std::fs::read(path).unwrap();
        let document = riffle_fax::FaxDocument::parse(&bytes).unwrap();
        let decoded = document.decode_page(0).unwrap();
        let pages = [PrintPage {
            bitmap: decoded.bitmap,
            resolution: document.resolution(),
            quarter_turns: 0,
        }];
        let pdf = render_pdf(&pages, &options(Scaling::Fit)).unwrap();
        assert!(
            pdf.len() < 400_000,
            "1-bit Flate keeps a page small: {} bytes",
            pdf.len()
        );
        let directory = tempfile::tempdir().unwrap();
        super::export_pdf(
            &pages,
            &options(Scaling::Fit),
            &directory.path().join("out.pdf"),
        )
        .unwrap();
    }
}
