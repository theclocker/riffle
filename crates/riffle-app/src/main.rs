//! Riffle: a calm, fast library and reader for scanned guitar-tab pages
//! stored as 1990s PC fax files (Hayes JT FAX, SciFAX, DCX, G3).
//!
//! Usage: `riffle [FOLDER | FILE]`. A folder opens for browsing, a fax
//! file opens in the reader. Setting `RIFFLE_HOME` keeps settings and cache
//! in that directory instead of the per-user locations (useful for tests
//! and portable installs).

// Release builds on Windows are GUI apps without a console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
// gpui idioms, accepted crate-wide:
// - view methods share the `(&mut Window, &mut Context<Self>)` signature so
//   render code and listeners can call them uniformly, used mutably or not;
// - listener closures deliberately rebind `window` and `cx`.
#![expect(
    clippy::needless_pass_by_ref_mut,
    clippy::shadow_unrelated,
    reason = "gpui view-method and listener conventions"
)]

mod actions;
mod assets;
mod pixels;
mod printing;
mod reader;
mod theme;
mod thumbs;
mod tour;
mod update;
mod views;
mod workspace;

use std::path::PathBuf;

use gpui::TaskExt as _;
use gpui::{
    App, AppContext as _, Bounds, Focusable as _, Menu, MenuItem, WindowBounds, WindowOptions, px,
    size,
};
use gpui_component::{Root, TitleBar};

use crate::actions::{
    AddLibrary, ExportPdf, OpenSettings, Print, Quit, ShowShortcuts, ToggleFullscreen,
};
use crate::assets::AppAssets;
use crate::workspace::{AppPaths, Workspace};

fn main() {
    init_logging();
    let paths = app_paths();
    let initial = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .filter(|path| path.exists());
    tracing::info!(settings = %paths.settings.display(), "starting Riffle");

    gpui_platform::application()
        .with_assets(AppAssets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
            riffle_brand::load_fonts(cx);
            actions::bind_keys(cx);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.set_menus(vec![
                Menu::new("Riffle").items([
                    MenuItem::action("Settings…", OpenSettings),
                    MenuItem::separator(),
                    MenuItem::action("Quit Riffle", Quit),
                ]),
                Menu::new("File").items([
                    MenuItem::action("Add Tab Folder…", AddLibrary),
                    MenuItem::separator(),
                    MenuItem::action("Print…", Print),
                    MenuItem::action("Export as PDF…", ExportPdf),
                ]),
                Menu::new("View").items([MenuItem::action("Full Screen", ToggleFullscreen)]),
                Menu::new("Help").items([MenuItem::action("Keyboard Shortcuts", ShowShortcuts)]),
            ]);

            let bounds = Bounds::centered(None, size(px(1440.0), px(900.0)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(860.0), px(560.0))),
                app_id: Some("riffle".to_owned()),
                ..TitleBar::window_options()
            };
            let paths = paths.clone();
            let initial = initial;
            cx.open_window(options, move |window, cx| {
                window.set_window_title("Riffle");
                let workspace = cx.new(|cx| Workspace::new(paths, initial, window, cx));
                let focus = workspace.focus_handle(cx);
                window.focus(&focus, cx);
                cx.new(|cx| Root::new(workspace, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}

/// Per-user locations, or everything under `RIFFLE_HOME` when set.
fn app_paths() -> AppPaths {
    if let Some(home) = std::env::var_os("RIFFLE_HOME").map(PathBuf::from) {
        return AppPaths {
            settings: home.join("settings.toml"),
            thumbnails: home.join("cache").join("thumbnails"),
            print_spool: home.join("cache").join("print"),
        };
    }
    let project = directories::ProjectDirs::from("app", "Riffle", "Riffle");
    let (config, cache) = project.map_or_else(
        || (PathBuf::from("."), std::env::temp_dir().join("riffle")),
        |dirs| {
            (
                dirs.config_dir().to_path_buf(),
                dirs.cache_dir().to_path_buf(),
            )
        },
    );
    AppPaths {
        settings: config.join("settings.toml"),
        thumbnails: cache.join("thumbnails"),
        print_spool: std::env::temp_dir().join("riffle-print"),
    }
}

fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_unset| tracing_subscriber::EnvFilter::new("riffle=info,warn"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}
