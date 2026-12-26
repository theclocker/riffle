//! Windows' own print window.
//!
//! `PrintDlgExW` opens the print experience of the Windows version Riffle
//! runs on: the full print page on Windows 11, the Print window on Windows
//! 10. The pages then go to the chosen printer through GDI, as 1-bit images
//! at the printer's own resolution.

#![expect(
    unsafe_code,
    reason = "Windows offers its print window only through the Win32 API"
)]

use std::ffi::c_void;
use std::mem::size_of;

use riffle_fax::Bitmap;
use windows::Win32::Foundation::{ERROR_CANCELLED, GlobalFree, HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteDC, GET_DEVICE_CAPS_INDEX,
    GetDeviceCaps, HDC, HORZRES, LOGPIXELSX, LOGPIXELSY, PHYSICALHEIGHT, PHYSICALOFFSETX,
    PHYSICALOFFSETY, PHYSICALWIDTH, RGBQUAD, SRCCOPY, StretchDIBits, VERTRES,
};
use windows::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Controls::Dialogs::{
    PD_ALLPAGES, PD_NOCURRENTPAGE, PD_NOPAGENUMS, PD_NOSELECTION, PD_RESULT_PRINT, PD_RETURNDC,
    PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGEXW, PrintDlgExW, START_PAGE_GENERAL,
};
use windows::core::{Error, HRESULT, HSTRING, PCWSTR};

use crate::sheet::{Axis, Target, place};
use crate::{Outcome, PrintError, SystemPrint};

/// Pages are drawn at the printer's resolution up to this; beyond it the
/// file grows and the paper looks the same.
const MAX_DPI: i32 = 600;

/// Opens the print window over `job.owner` and prints what the user asks
/// for. Blocks until the window closes and the pages are with the printer;
/// the owner's thread must keep handling messages meanwhile.
///
/// # Errors
/// [`PrintError::System`] when Windows refuses a step, or whatever drawing
/// a page returns.
pub fn print_with_system_dialog(job: &SystemPrint<'_>) -> Result<Outcome, PrintError> {
    // The window runs its own message loop and needs a COM apartment of its
    // own, so it gets a fresh thread.
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name("print-window".to_owned())
            .spawn_scoped(scope, || {
                let _apartment = Apartment::enter()?;
                match choose_printer(job.owner)? {
                    Some(printer) => printer.print(job),
                    None => Ok(Outcome::Cancelled),
                }
            })
            .map_err(PrintError::Launch)?
            .join()
            .unwrap_or_else(|_panic| Err(PrintError::System("printing stopped".to_owned())))
    })
}

/// COM for the current thread, until dropped.
struct Apartment;

impl Apartment {
    fn enter() -> Result<Self, PrintError> {
        // SAFETY: called on a fresh thread and balanced by `Drop`.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|error| system(&error))?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: balances the successful `CoInitializeEx` in `enter`.
        unsafe { CoUninitialize() };
    }
}

/// Shows the print window; `None` when the user cancels.
fn choose_printer(owner: isize) -> Result<Option<Printer>, PrintError> {
    let mut dialog = PRINTDLGEXW {
        lStructSize: size_of_u32::<PRINTDLGEXW>(),
        hwndOwner: HWND(owner as *mut c_void),
        // Which pages to print is chosen in Riffle's own dialog; copies and
        // collation are left to the printer driver.
        Flags: PD_ALLPAGES
            | PD_NOPAGENUMS
            | PD_NOSELECTION
            | PD_NOCURRENTPAGE
            | PD_RETURNDC
            | PD_USEDEVMODECOPIESANDCOLLATE,
        nCopies: 1,
        nStartPage: START_PAGE_GENERAL,
        ..PRINTDLGEXW::default()
    };
    // SAFETY: the structure is fully initialised, its size field is set, and
    // it outlives the call.
    let shown = unsafe { PrintDlgExW(&raw mut dialog) };
    for settings in [dialog.hDevMode, dialog.hDevNames] {
        release(settings);
    }
    let printer = (!dialog.hDC.is_invalid()).then_some(Printer(dialog.hDC));
    shown.map_err(|error| system(&error))?;
    if dialog.dwResultAction != PD_RESULT_PRINT {
        return Ok(None);
    }
    printer
        .map(Some)
        .ok_or_else(|| PrintError::System("the printer is not available".to_owned()))
}

/// Frees a settings block the print window handed over.
fn release(memory: HGLOBAL) {
    if !memory.is_invalid() {
        // SAFETY: the print window gave this block to us and nothing else
        // refers to it.
        drop(unsafe { GlobalFree(Some(memory)) });
    }
}

/// The chosen printer's device context.
struct Printer(HDC);

impl Drop for Printer {
    fn drop(&mut self) {
        // SAFETY: this value owns the context, which is not used again. A
        // failure leaves nothing to clean up.
        let _deleted = unsafe { DeleteDC(self.0) };
    }
}

impl Printer {
    fn print(&self, job: &SystemPrint<'_>) -> Result<Outcome, PrintError> {
        let name = HSTRING::from(job.name);
        let document = DOCINFOW {
            cbSize: i32::try_from(size_of::<DOCINFOW>()).unwrap_or(i32::MAX),
            lpszDocName: PCWSTR(name.as_ptr()),
            ..DOCINFOW::default()
        };
        // SAFETY: the context is valid, and the structure and the name it
        // points to outlive the call.
        if unsafe { StartDocW(self.0, &raw const document) } <= 0 {
            let error = Error::from_thread();
            // "Microsoft Print to PDF" asks for a file name here, and the
            // user may change their mind.
            return if error.code() == HRESULT::from_win32(ERROR_CANCELLED.0) {
                Ok(Outcome::Cancelled)
            } else {
                Err(system(&error))
            };
        }
        for index in 0..job.pages {
            if let Err(error) = self.print_page(job, index) {
                // SAFETY: a document is open on this valid context. The
                // first error is the one worth reporting.
                let _aborted = unsafe { AbortDoc(self.0) };
                return Err(error);
            }
        }
        // SAFETY: the document opened above is still open.
        check(unsafe { EndDoc(self.0) })?;
        Ok(Outcome::Printed)
    }

    fn print_page(&self, job: &SystemPrint<'_>, index: usize) -> Result<(), PrintError> {
        let across = self.axis(LOGPIXELSX, PHYSICALWIDTH, PHYSICALOFFSETX, HORZRES);
        let down = self.axis(LOGPIXELSY, PHYSICALHEIGHT, PHYSICALOFFSETY, VERTRES);
        let dpi = f64::from(across.dpi.min(down.dpi).min(MAX_DPI));
        let page = (job.draw)(index, dpi).map_err(PrintError::Page)?;
        let inches = (
            f64::from(page.width()) / dpi,
            f64::from(page.height()) / dpi,
        );
        let target = place(inches, across, down);
        // SAFETY: a document is open on this valid context.
        check(unsafe { StartPage(self.0) })?;
        self.draw(&page, target)?;
        // SAFETY: the page started above is still open.
        check(unsafe { EndPage(self.0) })
    }

    fn axis(
        &self,
        dpi: GET_DEVICE_CAPS_INDEX,
        sheet: GET_DEVICE_CAPS_INDEX,
        offset: GET_DEVICE_CAPS_INDEX,
        printable: GET_DEVICE_CAPS_INDEX,
    ) -> Axis {
        // SAFETY: the context is valid; the call only reads from it.
        let read = |index| unsafe { GetDeviceCaps(Some(self.0), index) };
        Axis {
            dpi: read(dpi).max(1),
            sheet: read(sheet).max(1),
            offset: read(offset),
            printable: read(printable).max(1),
        }
    }

    /// Draws a 1-bit page into `target`.
    fn draw(&self, page: &Bitmap, target: Target) -> Result<(), PrintError> {
        let rows = dword_rows(page);
        let (Ok(width), Ok(height)) = (i32::try_from(page.width()), i32::try_from(page.height()))
        else {
            return Err(PrintError::System("the page is too large".to_owned()));
        };
        let header = MonochromeHeader {
            header: BITMAPINFOHEADER {
                biSize: size_of_u32::<BITMAPINFOHEADER>(),
                biWidth: width,
                // Negative: rows run from the top.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 1,
                biCompression: BI_RGB.0,
                ..BITMAPINFOHEADER::default()
            },
            colors: [PAPER, RGBQUAD::default()],
        };
        // SAFETY: the context is valid. The header describes 1-bit rows
        // padded to four bytes, which is what `rows` holds, and its two
        // colours follow it directly, as `BITMAPINFO` requires.
        let drawn = unsafe {
            StretchDIBits(
                self.0,
                target.x,
                target.y,
                target.width,
                target.height,
                0,
                0,
                width,
                height,
                Some(rows.as_ptr().cast()),
                (&raw const header).cast::<BITMAPINFO>(),
                DIB_RGB_COLORS,
                SRCCOPY,
            )
        };
        check(drawn)
    }
}

/// `BITMAPINFO` with room for both colours of a 1-bit image.
#[repr(C)]
struct MonochromeHeader {
    header: BITMAPINFOHEADER,
    /// What a 0 bit (paper) and a 1 bit (ink) look like.
    colors: [RGBQUAD; 2],
}

const PAPER: RGBQUAD = RGBQUAD {
    rgbBlue: 255,
    rgbGreen: 255,
    rgbRed: 255,
    rgbReserved: 0,
};

/// The page's rows, each padded to a multiple of four bytes for GDI.
fn dword_rows(page: &Bitmap) -> Vec<u8> {
    let stride = page.stride().max(1);
    let padding = stride.next_multiple_of(4).saturating_sub(stride);
    page.as_bytes()
        .chunks(stride)
        .flat_map(|row| row.iter().copied().chain(std::iter::repeat_n(0, padding)))
        .collect()
}

/// GDI calls return zero or less when they fail.
fn check(result: i32) -> Result<(), PrintError> {
    if result > 0 {
        Ok(())
    } else {
        Err(system(&Error::from_thread()))
    }
}

fn system(error: &Error) -> PrintError {
    PrintError::System(error.message())
}

fn size_of_u32<T>() -> u32 {
    u32::try_from(size_of::<T>()).unwrap_or(u32::MAX)
}
