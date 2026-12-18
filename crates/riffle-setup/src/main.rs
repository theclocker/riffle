//! Riffle Setup: installs, updates and removes Riffle on Windows.
//!
//! ```text
//! riffle-setup                     install, with a window
//! riffle-setup --update --wait N   update in place after process N closes
//! riffle-setup --uninstall         remove Riffle (this is uninstall.exe)
//!   --silent                       no window (install or uninstall)
//!   --dir PATH                     install somewhere else
//!   --no-desktop                   no desktop shortcut
//! ```
//!
//! The installer carries a deflate-compressed copy of `riffle.exe`, embedded
//! at build time from `RIFFLE_SETUP_PAYLOAD` (see `build.rs`).

// The installer is a GUI app without a console window, even in debug builds,
// so it behaves like the shipped one when tested.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![expect(
    clippy::needless_pass_by_ref_mut,
    clippy::shadow_unrelated,
    reason = "gpui view-method and listener conventions"
)]

mod install;
mod ui;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicU8;
use std::time::Duration;

use gpui::TaskExt as _;
use gpui::{AppContext as _, Bounds, WindowBounds, WindowOptions, px, size};
use gpui_component::{Root, TitleBar};

use crate::install::{InstallOptions, default_dir};
use crate::ui::{Mode, Setup};

/// The embedded, compressed `riffle.exe` (empty in development builds).
pub(crate) static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.deflate"));

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Request {
    mode: Mode,
    silent: bool,
    dir: Option<PathBuf>,
    desktop: bool,
}

impl Request {
    fn parse(arguments: impl IntoIterator<Item = String>) -> Self {
        let mut request = Self {
            mode: Mode::Install,
            silent: false,
            dir: None,
            desktop: true,
        };
        let mut arguments = arguments.into_iter();
        while let Some(argument) = arguments.next() {
            match argument.as_str() {
                "--update" => request.mode = Mode::Update,
                "--uninstall" => request.mode = Mode::Uninstall,
                "--silent" => request.silent = true,
                "--no-desktop" => request.desktop = false,
                "--dir" => request.dir = arguments.next().map(PathBuf::from),
                // `--wait <pid>`: the updater passes Riffle's process id; the
                // install step waits for its file to be free, so the id
                // itself is only informative.
                "--wait" => {
                    arguments.next();
                }
                _ => {}
            }
        }
        request
    }
}

fn main() -> ExitCode {
    let request = Request::parse(std::env::args().skip(1));
    let dir = request.dir.clone().unwrap_or_else(default_dir);
    if request.silent {
        return run_silent(&request, dir);
    }
    gpui_platform::application()
        .with_assets(gpui_kit_assets::Assets)
        .run(move |cx| {
            gpui_component::init(cx);
            riffle_brand::load_fonts(cx);
            ui::apply_theme(cx);
            let bounds = Bounds::centered(None, size(px(720.0), px(480.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                is_resizable: false,
                is_minimizable: true,
                app_id: Some("riffle-setup".to_owned()),
                ..TitleBar::window_options()
            };
            let mode = request.mode;
            let desktop = request.desktop;
            cx.open_window(options, move |window, cx| {
                window.set_window_title(mode.window_title());
                let setup = cx.new(|cx| Setup::new(mode, dir, desktop, cx));
                cx.new(|cx| Root::new(setup, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
    ExitCode::SUCCESS
}

/// Installs or removes without a window; the exit code says how it went.
fn run_silent(request: &Request, dir: PathBuf) -> ExitCode {
    let result = match request.mode {
        Mode::Install | Mode::Update => install::install(
            &InstallOptions {
                dir,
                desktop_shortcut: request.desktop && request.mode == Mode::Install,
                wait: Duration::from_secs(60),
            },
            PAYLOAD,
            &AtomicU8::new(0),
        ),
        Mode::Uninstall => install::uninstall(&dir, false),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "setup failed");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Mode, Request};

    fn parse(line: &str) -> Request {
        Request::parse(line.split_whitespace().map(ToOwned::to_owned))
    }

    #[test]
    fn command_lines() {
        assert_eq!(parse("").mode, Mode::Install);
        let update = parse("--update --wait 1234");
        assert_eq!(update.mode, Mode::Update);
        assert!(!update.silent);
        let quiet = parse("--uninstall --silent");
        assert_eq!(quiet.mode, Mode::Uninstall);
        assert!(quiet.silent);
        let custom = parse("--dir D:\\Apps\\Riffle --no-desktop");
        assert_eq!(
            custom.dir.as_deref(),
            Some(std::path::Path::new("D:\\Apps\\Riffle"))
        );
        assert!(!custom.desktop);
    }
}
