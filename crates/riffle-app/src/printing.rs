//! Turns a document into a PDF or PNG images and, for printing, hands the
//! PDF to the system viewer whose print dialog knows the user's printers.
//! Every output applies the same choices: scan cleanup, the user's rotation,
//! which pages, paper size and an optional title.

use std::path::{Path, PathBuf};

use riffle_fax::{GrayImage, Resolution};
use riffle_library::{Document, PageRef, Preparation, prepare_page};
use riffle_print::{PaperSize, PrintOptions, PrintPage, export_pdf, open_with_system_viewer};

use crate::pixels::rotate;

/// Every supported format is treated as a 200 × 200 dpi scan.
const SCAN_RESOLUTION: Resolution = Resolution {
    horizontal_dpi: 200,
    vertical_dpi: 200,
};

/// What to output, and how.
#[derive(Debug, Clone)]
pub(crate) struct Job {
    pub(crate) document: Document,
    /// Only this page (zero-based), or every page.
    pub(crate) only_page: Option<usize>,
    pub(crate) quarter_turns: u8,
    pub(crate) preparation: Preparation,
    pub(crate) paper: PaperSize,
    /// Printed above each page and stored as the PDF's title.
    pub(crate) title: Option<String>,
}

impl Job {
    /// The name files are saved under: the title, or the document's name.
    pub(crate) fn file_stem(&self) -> String {
        crate::workspace::sanitize(
            self.title
                .as_deref()
                .map(str::trim)
                .filter(|title| !title.is_empty())
                .unwrap_or(&self.document.title),
        )
    }

    fn pages(&self) -> Result<Vec<PageRef>, String> {
        let pages = self.document.pages().map_err(|error| error.to_string())?;
        Ok(match self.only_page {
            Some(index) => pages.into_iter().skip(index).take(1).collect(),
            None => pages,
        })
    }
}

/// Writes the job as a PDF at `destination`; with `open`, then opens it in
/// the system viewer for printing. Returns a user-facing message.
///
/// # Errors
/// A readable sentence describing what failed.
pub(crate) fn save_pdf(job: &Job, destination: &Path, open: bool) -> Result<String, String> {
    let pages = job
        .pages()?
        .iter()
        .map(|page| {
            let bitmap = prepare_page(page, job.preparation).map_err(|error| error.to_string())?;
            Ok(PrintPage {
                bitmap,
                resolution: SCAN_RESOLUTION,
                quarter_turns: job.quarter_turns,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    create_parent(destination)?;
    let options = PrintOptions {
        paper: job.paper,
        title: job.title.clone(),
        ..PrintOptions::default()
    };
    export_pdf(&pages, &options, destination).map_err(|error| error.to_string())?;
    if open {
        open_with_system_viewer(destination).map_err(|error| error.to_string())?;
        Ok(format!(
            "“{}” opened in your PDF viewer — print it from there.",
            job.document.title
        ))
    } else {
        Ok(format!("Saved {}.", destination.display()))
    }
}

/// Writes each page as a full-resolution greyscale PNG into `folder`.
///
/// # Errors
/// A readable sentence describing what failed.
pub(crate) fn save_images(job: &Job, folder: &Path) -> Result<String, String> {
    let pages = job.pages()?;
    let stem = job.file_stem();
    let mut written: Vec<PathBuf> = Vec::new();
    for (number, page) in pages.iter().enumerate() {
        let gray = full_page(job, page)?;
        let path = if pages.len() == 1 {
            folder.join(format!("{stem}.png"))
        } else {
            folder.join(format!("{stem} - page {}.png", number.saturating_add(1)))
        };
        let image = image::GrayImage::from_raw(gray.width, gray.height, gray.pixels)
            .ok_or_else(|| "A page could not be converted to an image.".to_owned())?;
        image
            .save_with_format(&path, image::ImageFormat::Png)
            .map_err(|error| format!("Could not save {}: {error}", path.display()))?;
        written.push(path);
    }
    Ok(match written.as_slice() {
        [one] => format!("Saved {}.", one.display()),
        _ => format!("Saved {} images in {}.", written.len(), folder.display()),
    })
}

/// A small rendering of one page with the job's cleanup and rotation, for
/// the dialog's preview.
///
/// # Errors
/// A readable sentence if the page cannot be read.
pub(crate) fn preview(
    job: &Job,
    index: usize,
    max_width: u32,
    max_height: u32,
) -> Result<GrayImage, String> {
    let page = job
        .document
        .pages()
        .map_err(|error| error.to_string())?
        .into_iter()
        .nth(index)
        .ok_or_else(|| "That page no longer exists.".to_owned())?;
    let bitmap = prepare_page(&page, job.preparation).map_err(|error| error.to_string())?;
    let sideways = job.quarter_turns % 2 == 1;
    let (box_width, box_height) = if sideways {
        (max_height, max_width)
    } else {
        (max_width, max_height)
    };
    Ok(rotate(
        &bitmap.render_gray(box_width, box_height, 1.0),
        job.quarter_turns,
    ))
}

/// One page at the scan's full resolution, prepared and turned.
fn full_page(job: &Job, page: &PageRef) -> Result<GrayImage, String> {
    let bitmap = prepare_page(page, job.preparation).map_err(|error| error.to_string())?;
    Ok(rotate(
        &bitmap.render_gray(bitmap.width(), bitmap.height(), 1.0),
        job.quarter_turns,
    ))
}

fn create_parent(path: &Path) -> Result<(), String> {
    match path.parent() {
        Some(parent) => std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {}: {error}", parent.display())),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Job, save_images, save_pdf};
    use riffle_library::{Document, Preparation};
    use riffle_print::PaperSize;

    #[test]
    fn image_tabs_save_as_pdf_and_png() {
        let directory = tempfile::tempdir().unwrap();
        let source = directory.path().join("riff.png");
        let mut image = image::GrayImage::from_pixel(120, 160, image::Luma([255]));
        for x in 10..110 {
            image.put_pixel(x, 80, image::Luma([0]));
        }
        image.save(&source).unwrap();
        let job = Job {
            document: Document::from_file(&source).unwrap(),
            only_page: None,
            quarter_turns: 1,
            preparation: Preparation::CLEANED,
            paper: PaperSize::A4,
            title: Some("Riff in A".into()),
        };
        let pdf = directory.path().join("out").join("riff.pdf");
        assert!(save_pdf(&job, &pdf, false).unwrap().contains("Saved"));
        let bytes = std::fs::read(&pdf).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(String::from_utf8_lossy(&bytes).contains("Riff in A"));

        save_images(&job, directory.path()).unwrap();
        let png = image::open(directory.path().join("Riff in A.png")).unwrap();
        // Cropping keeps a wide strip around the line; the quarter turn
        // then stands it on end.
        assert!(png.height() > png.width());
        assert_eq!(job.file_stem(), "Riff in A");
    }
}
