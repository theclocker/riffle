//! Rendering. The shell (top bar, sidebar, content, preview panel, bottom
//! bar) is laid out here once; each screen lives in its own module.

mod brand;
mod collections;
mod folder;
mod home;
mod menus;
mod overlays;
mod preview;
pub(crate) mod print;
mod reader;
mod search;
mod settings;
mod shell;
mod tour;
pub(crate) mod update;
pub(crate) mod widgets;

use gpui::{
    Context, ExternalPaths, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    NavigationDirection, ParentElement as _, Render, Styled as _, Window, div,
    prelude::FluentBuilder as _,
};
use gpui_component::{h_flex, v_flex};
use riffle_library::Route;
use riffle_library::settings::{FitMode, ViewMode};

use crate::actions::{
    ActualSize, AddLibrary, CONTENT, CheckForUpdates, Dismiss, ExportPdf, FirstPage, FitPage,
    FitWidth, FocusSearch, GoBack, GoForward, GoHome, GoUp, LargerThumbnails, LastPage, NextPage,
    OpenFavorites, OpenRecent, OpenSelection, OpenSettings, PreviousPage, Print, QuickLook, READER,
    Refresh, RotateLeft, RotateRight, SelectDown, SelectLeft, SelectRight, SelectUp, ShowGrid,
    ShowList, ShowShortcuts, SmallerThumbnails, StartTour, ToggleFavorite, ToggleFullscreen,
    ToggleInvert, TogglePreview, ToggleSidebar, WORKSPACE, ZoomIn, ZoomOut,
};
use crate::workspace::Workspace;

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = *self.palette();
        let reader = self.is_reader();
        let content_context = if reader {
            format!("{CONTENT} {READER}")
        } else {
            CONTENT.to_owned()
        };
        let show_preview = self.settings.show_preview
            && !reader
            && matches!(
                self.history.route(),
                Route::Folder { .. } | Route::Search { .. } | Route::Favorites
            );

        let content = div()
            .id("content")
            .key_context(content_context.as_str())
            .track_focus(&self.focus)
            .flex_1()
            .min_w_0()
            .h_full()
            .bg(palette.canvas)
            .child(self.render_route(window, cx));

        let root = v_flex()
            .id("workspace")
            .key_context(WORKSPACE)
            .size_full()
            .bg(palette.canvas)
            .text_color(palette.text)
            .font_family(crate::theme::fonts::UI)
            .font_features(gpui::FontFeatures(std::sync::Arc::new(vec![(
                "tnum".into(),
                1,
            )])))
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Back),
                cx.listener(|this, _: &MouseDownEvent, window, cx| this.go_back(window, cx)),
            )
            .on_mouse_down(
                MouseButton::Navigate(NavigationDirection::Forward),
                cx.listener(|this, _: &MouseDownEvent, window, cx| this.go_forward(window, cx)),
            )
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.handle_drop(paths.paths(), window, cx);
            }))
            .child(self.render_top_bar(window, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.render_sidebar(window, cx))
                    .child(content)
                    .when(show_preview, |row| {
                        row.child(self.render_preview_panel(window, cx))
                    }),
            )
            .child(self.render_bottom_bar(window, cx))
            .children(self.render_overlays(window, cx));

        register_actions(root, cx)
    }
}

impl Workspace {
    fn render_route(&mut self, window: &mut Window, cx: &mut Context<Self>) -> gpui::AnyElement {
        match self.history.route().clone() {
            Route::Home => self.render_home(window, cx).into_any_element(),
            Route::Folder { .. } => self.render_folder(window, cx).into_any_element(),
            Route::Reader { .. } => self.render_reader(window, cx).into_any_element(),
            Route::Search { .. } => self.render_search(window, cx).into_any_element(),
            Route::Recent => self.render_recent(window, cx).into_any_element(),
            Route::Favorites => self.render_favorites(window, cx).into_any_element(),
            Route::Settings => self.render_settings(window, cx).into_any_element(),
        }
    }

    fn handle_drop(
        &mut self,
        paths: &[std::path::PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(first) = paths.first() else { return };
        if first.is_dir() {
            self.add_library_folder(first.clone(), window, cx);
        } else {
            self.open_path(first, window, cx);
        }
    }
}

/// Wires every action to its handler on the root element.
#[expect(
    clippy::too_many_lines,
    reason = "a flat, readable table of action bindings"
)]
fn register_actions(
    root: gpui::Stateful<gpui::Div>,
    cx: &mut Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    {
        root.on_action(cx.listener(|this, _: &GoBack, window, cx| this.go_back(window, cx)))
            .on_action(cx.listener(|this, _: &GoForward, window, cx| this.go_forward(window, cx)))
            .on_action(cx.listener(|this, _: &GoUp, window, cx| this.go_up(window, cx)))
            .on_action(
                cx.listener(|this, _: &GoHome, window, cx| this.navigate(Route::Home, window, cx)),
            )
            .on_action(cx.listener(|this, _: &OpenRecent, window, cx| {
                this.navigate(Route::Recent, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenFavorites, window, cx| {
                this.navigate(Route::Favorites, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenSettings, window, cx| {
                this.navigate(Route::Settings, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                if this.dismiss_overlay(cx) {
                    return;
                }
                if this.tour.is_some() {
                    this.end_tour(cx);
                    return;
                }
                if this.is_reader() || matches!(this.history.route(), Route::Search { .. }) {
                    this.go_back(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &OpenSelection, window, cx| {
                if let Some(path) = this.selected_path().map(std::path::Path::to_path_buf) {
                    this.activate(&path, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SelectLeft, _, cx| this.move_selection(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectRight, _, cx| this.move_selection(1, cx)))
            .on_action(cx.listener(|this, _: &SelectUp, _, cx| {
                let step = this.grid_columns();
                this.move_selection(-step, cx);
            }))
            .on_action(cx.listener(|this, _: &SelectDown, _, cx| {
                let step = this.grid_columns();
                this.move_selection(step, cx);
            }))
            .on_action(cx.listener(|this, _: &QuickLook, _, cx| {
                this.quick_look = !this.quick_look && this.selected_document().is_some();
                cx.notify();
            }))
            .on_action(
                cx.listener(|this, _: &FocusSearch, window, cx| this.focus_search(window, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.settings.show_sidebar = !this.settings.show_sidebar;
                this.save_settings();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &TogglePreview, _, cx| {
                this.settings.show_preview = !this.settings.show_preview;
                this.save_settings();
                cx.notify();
            }))
            .on_action(
                cx.listener(|this, _: &ShowGrid, _, cx| this.set_view_mode(ViewMode::Grid, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ShowList, _, cx| this.set_view_mode(ViewMode::List, cx)),
            )
            .on_action(cx.listener(|this, _: &LargerThumbnails, window, cx| {
                this.step_thumbnail_size(true, window, cx);
            }))
            .on_action(cx.listener(|this, _: &SmallerThumbnails, window, cx| {
                this.step_thumbnail_size(false, window, cx);
            }))
            .on_action(cx.listener(|this, _: &AddLibrary, window, cx| this.add_library(window, cx)))
            .on_action(cx.listener(|this, _: &Refresh, _, cx| this.refresh(cx)))
            .on_action(cx.listener(|this, _: &ToggleFavorite, window, cx| {
                let target = this
                    .print_target()
                    .map(|document| document.path().to_path_buf());
                if let Some(path) = target {
                    this.toggle_favorite(&path, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &NextPage, _, cx| this.turn_page(1, cx)))
            .on_action(cx.listener(|this, _: &PreviousPage, _, cx| this.turn_page(-1, cx)))
            .on_action(cx.listener(|this, _: &FirstPage, _, cx| this.go_to_page(0, cx)))
            .on_action(cx.listener(|this, _: &LastPage, _, cx| this.go_to_page(usize::MAX, cx)))
            .on_action(
                cx.listener(|this, _: &ZoomIn, window, cx| this.zoom_reader(1.25, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &ZoomOut, window, cx| this.zoom_reader(0.8, window, cx)),
            )
            .on_action(cx.listener(|this, _: &FitPage, _, cx| this.set_fit(FitMode::Page, cx)))
            .on_action(cx.listener(|this, _: &FitWidth, _, cx| this.set_fit(FitMode::Width, cx)))
            .on_action(cx.listener(|this, _: &ActualSize, _, cx| this.actual_size(cx)))
            .on_action(cx.listener(|this, _: &RotateLeft, _, cx| this.rotate(-1, cx)))
            .on_action(cx.listener(|this, _: &RotateRight, _, cx| this.rotate(1, cx)))
            .on_action(cx.listener(|this, _: &ToggleInvert, _, cx| this.toggle_invert(cx)))
            .on_action(cx.listener(|_, _: &ToggleFullscreen, window, _| window.toggle_fullscreen()))
            .on_action(cx.listener(|this, _: &Print, window, cx| this.print(window, cx)))
            .on_action(cx.listener(|this, _: &ExportPdf, window, cx| this.print(window, cx)))
            .on_action(cx.listener(|this, _: &StartTour, _, cx| this.start_tour(cx)))
            .on_action(cx.listener(|this, _: &CheckForUpdates, _, cx| {
                this.check_for_updates(true, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowShortcuts, _, cx| {
                this.shortcuts_open = !this.shortcuts_open;
                cx.notify();
            }))
    }
}
