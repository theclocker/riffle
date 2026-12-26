//! The persistent frame: top bar, sidebar and bottom bar.
//!
//! The Back/Forward/Up cluster and the search field never move; only the
//! contextual tools on the right change between the library and the reader.

use gpui_component::{Disableable as _, Selectable as _, Sizable as _};
use std::path::{Path, PathBuf};

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::Input;
use gpui_component::menu::{ContextMenuExt as _, DropdownMenu as _};
use gpui_component::slider::Slider;
use gpui_component::{Icon, TitleBar, h_flex, v_flex};
use gpui_kit_assets::IconName;
use riffle_library::Preparation;
use riffle_library::Route;
use riffle_library::settings::{ReaderLayout, ViewMode};

use super::tour::spotlight;
use super::widgets::kicker;
use crate::actions::{
    AddLibrary, CheckForUpdates, ExportPdf, FitPage, FitWidth, GoBack, GoForward, GoUp, NextPage,
    OpenSettings, PreviousPage, Print, Refresh, RotateLeft, RotateRight, ShowShortcuts, StartTour,
    ToggleFullscreen, ToggleInvert, TogglePreview, ToggleSidebar, WORKSPACE, ZoomIn, ZoomOut,
};
use crate::theme::{Palette, metrics};
use crate::tour::TourTarget;
use crate::workspace::{Workspace, display_name};

impl Workspace {
    // ----- Top bar -------------------------------------------------------

    pub(super) fn render_top_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let reader = self.is_reader();
        let tools: AnyElement = if reader {
            self.render_reader_tools(window, cx).into_any_element()
        } else {
            self.render_library_tools(cx).into_any_element()
        };
        TitleBar::new()
            .h(metrics::TOP_BAR)
            .bg(palette.chrome)
            .border_b_1()
            .border_color(palette.hairline)
            .child(
                h_flex()
                    .id("top-bar")
                    .flex_1()
                    .h_full()
                    .gap_1()
                    .pr_2()
                    .items_center()
                    .when(!reader, |bar| {
                        bar.child(clickable(
                            "sidebar",
                            div().child(self.render_sidebar_toggle(cx)),
                        ))
                    })
                    .child(clickable(
                        "history",
                        spotlight(
                            self.render_history_buttons(cx),
                            self.tour_highlights(TourTarget::Back),
                            &palette,
                        ),
                    ))
                    .child(div().w(px(10.0)))
                    .child(clickable(
                        "breadcrumb",
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .child(self.render_breadcrumb(cx)),
                    ))
                    .child(div().flex_1().min_w(px(12.0)))
                    .when(reader, |bar| {
                        bar.child(clickable(
                            "pages",
                            spotlight(
                                self.render_page_control(cx),
                                self.tour_highlights(TourTarget::PageControl),
                                &palette,
                            ),
                        ))
                        .child(div().flex_1())
                    })
                    .when(!reader, |bar| {
                        bar.child(clickable(
                            "search",
                            spotlight(
                                div().w(px(280.0)).child(
                                    Input::new(&self.search_input)
                                        .small()
                                        .cleanable(true)
                                        .prefix(
                                            Icon::new(IconName::Search)
                                                .small()
                                                .text_color(palette.text_muted),
                                        ),
                                ),
                                self.tour_highlights(TourTarget::Search),
                                &palette,
                            ),
                        ))
                    })
                    .children(
                        self.render_update_button(cx)
                            .map(|button| clickable("update", div().child(button))),
                    )
                    .child(clickable("tools", div().child(tools)))
                    .child(clickable("menu", div().child(overflow_menu()))),
            )
    }

    fn render_sidebar_toggle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.settings.show_sidebar;
        Button::new("sidebar-toggle")
            .ghost()
            .small()
            .icon(IconName::PanelLeft)
            .selected(open)
            .tooltip_with_action(
                if open { "Hide sidebar" } else { "Show sidebar" },
                &ToggleSidebar,
                Some(WORKSPACE),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.settings.show_sidebar = !this.settings.show_sidebar;
                this.save_settings();
                cx.notify();
            }))
    }

    fn render_history_buttons(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let back = self.history.can_go_back() || self.quick_look || self.shortcuts_open;
        let forward = self.history.can_go_forward();
        let up = self.history.route().folder().is_some();
        h_flex()
            .gap_0p5()
            .child(
                Button::new("back")
                    .ghost()
                    .small()
                    .icon(IconName::ArrowLeft)
                    .disabled(!back)
                    .tooltip_with_action("Back", &GoBack, Some(WORKSPACE))
                    .on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx))),
            )
            .child(
                Button::new("forward")
                    .ghost()
                    .small()
                    .icon(IconName::ArrowRight)
                    .disabled(!forward)
                    .tooltip_with_action("Forward", &GoForward, Some(WORKSPACE))
                    .on_click(cx.listener(|this, _, window, cx| this.go_forward(window, cx))),
            )
            .child(
                Button::new("up")
                    .ghost()
                    .small()
                    .icon(IconName::ArrowUp)
                    .disabled(!up)
                    .tooltip_with_action("Up to parent folder", &GoUp, Some(WORKSPACE))
                    .on_click(cx.listener(|this, _, window, cx| this.go_up(window, cx))),
            )
    }

    fn render_breadcrumb(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let route = self.history.route().clone();
        let mut crumbs = Breadcrumb::new();
        let folder = route.folder().map(Path::to_path_buf);
        if let Some(folder) = folder {
            for (label, path) in self.breadcrumb(&folder) {
                let target = path;
                crumbs = crumbs.child(BreadcrumbItem::new(label).on_click(cx.listener(
                    move |this, _, window, cx| {
                        this.navigate(
                            Route::Folder {
                                path: target.clone(),
                            },
                            window,
                            cx,
                        );
                    },
                )));
            }
        }
        let tail: Option<SharedString> = match &route {
            Route::Home => Some("Home".into()),
            Route::Recent => Some("Recent".into()),
            Route::Favorites => Some("Favorites".into()),
            Route::Settings => Some("Settings".into()),
            Route::Search { query } => Some(format!("Search “{query}”").into()),
            Route::Reader { .. } => self
                .reader
                .as_ref()
                .map(|reader| reader.document.title.clone().into()),
            Route::Folder { .. } => None,
        };
        if let Some(tail) = tail {
            crumbs = crumbs.child(BreadcrumbItem::new(tail));
        }
        crumbs
    }

    fn render_library_tools(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let grid = self.settings.view_mode == ViewMode::Grid;
        h_flex()
            .gap_0p5()
            .pl_2()
            .child(
                Button::new("grid")
                    .ghost()
                    .small()
                    .icon(IconName::LayoutGrid)
                    .selected(grid)
                    .tooltip("Grid view")
                    .on_click(cx.listener(|this, _, _, cx| this.set_view_mode(ViewMode::Grid, cx))),
            )
            .child(
                Button::new("list")
                    .ghost()
                    .small()
                    .icon(IconName::LayoutList)
                    .selected(!grid)
                    .tooltip("List view")
                    .on_click(cx.listener(|this, _, _, cx| this.set_view_mode(ViewMode::List, cx))),
            )
            .child(
                Button::new("preview-toggle")
                    .ghost()
                    .small()
                    .icon(IconName::PanelRight)
                    .selected(self.settings.show_preview)
                    .tooltip_with_action("Preview panel", &TogglePreview, Some(WORKSPACE))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.settings.show_preview = !this.settings.show_preview;
                        this.save_settings();
                        cx.notify();
                    })),
            )
    }

    fn render_page_control(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let label = self
            .reader
            .as_ref()
            .map_or_else(String::new, crate::reader::ReaderState::position_label);
        let (first, last) = self.reader.as_ref().map_or((true, true), |reader| {
            (
                reader.page == 0,
                reader.page.saturating_add(1) >= reader.pages.len(),
            )
        });
        h_flex()
            .gap_1()
            .items_center()
            .child(
                Button::new("previous-page")
                    .ghost()
                    .small()
                    .icon(IconName::ChevronLeft)
                    .disabled(first)
                    .tooltip_with_action(
                        "Previous page",
                        &PreviousPage,
                        Some(crate::actions::READER),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.turn_page(-1, cx))),
            )
            .child(
                div()
                    .min_w(px(64.0))
                    .text_center()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(label),
            )
            .child(
                Button::new("next-page")
                    .ghost()
                    .small()
                    .icon(IconName::ChevronRight)
                    .disabled(last)
                    .tooltip_with_action("Next page", &NextPage, Some(crate::actions::READER))
                    .on_click(cx.listener(|this, _, _, cx| this.turn_page(1, cx))),
            )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one screen"
    )]
    fn render_reader_tools(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = *self.palette();
        let zoom = format!("{:.0}%", self.effective_zoom(window) * 100.0);
        let invert = self.settings.invert;
        let context = Some(crate::actions::READER);
        h_flex()
            .gap_0p5()
            .child(
                h_flex()
                    .gap_0p5()
                    .px_1()
                    .rounded(metrics::CONTROL_RADIUS)
                    .border_1()
                    .border_color(palette.hairline)
                    .child(
                        Button::new("zoom-out")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Minus)
                            .tooltip_with_action("Zoom out", &ZoomOut, context)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.zoom_reader(0.8, window, cx);
                            })),
                    )
                    .child(Self::zoom_menu(zoom, cx))
                    .child(
                        Button::new("zoom-in")
                            .ghost()
                            .xsmall()
                            .icon(IconName::Plus)
                            .tooltip_with_action("Zoom in", &ZoomIn, context)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.zoom_reader(1.25, window, cx);
                            })),
                    ),
            )
            .child(div().w(px(6.0)))
            .child(self.layout_menu(cx))
            .child(self.cleanup_menu(cx))
            .child(
                Button::new("fit-width")
                    .ghost()
                    .small()
                    .icon(IconName::MoveHorizontal)
                    .tooltip_with_action("Fit width", &FitWidth, context)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_fit(riffle_library::settings::FitMode::Width, cx);
                    })),
            )
            .child(
                Button::new("fit-page")
                    .ghost()
                    .small()
                    .icon(IconName::Scan)
                    .tooltip_with_action("Fit page", &FitPage, context)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_fit(riffle_library::settings::FitMode::Page, cx);
                    })),
            )
            .child(
                Button::new("rotate-left")
                    .ghost()
                    .small()
                    .icon(IconName::RotateCcw)
                    .tooltip_with_action("Rotate left", &RotateLeft, context)
                    .on_click(cx.listener(|this, _, _, cx| this.rotate(-1, cx))),
            )
            .child(
                Button::new("rotate")
                    .ghost()
                    .small()
                    .icon(IconName::RotateCw)
                    .tooltip_with_action("Rotate right", &RotateRight, context)
                    .on_click(cx.listener(|this, _, _, cx| this.rotate(1, cx))),
            )
            .child(
                Button::new("invert")
                    .ghost()
                    .small()
                    .icon(IconName::Contrast)
                    .selected(invert)
                    .tooltip_with_action("Night reading (invert)", &ToggleInvert, context)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_invert(cx))),
            )
            .child(self.reader_favorite_button(cx))
            .child(
                Button::new("print")
                    .ghost()
                    .small()
                    .icon(IconName::Printer)
                    .loading(self.printing)
                    .tooltip_with_action("Print", &Print, Some(WORKSPACE))
                    .on_click(cx.listener(|this, _, window, cx| this.print(window, cx))),
            )
    }

    // ----- Sidebar -------------------------------------------------------

    pub(super) fn render_sidebar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let rail = self.is_reader() || !self.settings.show_sidebar;
        let route = self.history.route().clone();
        let current_folder = route.folder().map(Path::to_path_buf);
        let mut column = v_flex()
            .id("sidebar")
            .h_full()
            .flex_shrink_0()
            .w(if rail {
                metrics::RAIL
            } else {
                metrics::SIDEBAR
            })
            .bg(palette.chrome)
            .border_r_1()
            .border_color(palette.hairline)
            .py_3()
            .gap_0p5()
            .overflow_y_scroll();

        column = column.child(super::brand::brand(rail, window, cx));
        for (id, icon, label, target) in [
            ("nav-home", IconName::House, "Home", Route::Home),
            ("nav-recent", IconName::Clock, "Recent", Route::Recent),
            (
                "nav-favorites",
                IconName::Star,
                "Favorites",
                Route::Favorites,
            ),
        ] {
            let active = route == target;
            column = column.child(
                nav_row(id, icon, label.into(), active, rail, 0, &palette).on_click(cx.listener(
                    move |this, _, window, cx| this.navigate(target.clone(), window, cx),
                )),
            );
        }

        if !rail {
            column = column.child(self.render_pinned(current_folder.as_deref(), &palette, cx));
            column = column.child(self.render_libraries(current_folder.as_deref(), &palette, cx));
        } else if let Some(folder) = current_folder.clone() {
            column = column.child(div().h(px(8.0))).child(
                nav_row(
                    "nav-folder",
                    IconName::FolderOpen,
                    display_name(&folder).into(),
                    true,
                    true,
                    0,
                    &palette,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.navigate(
                        Route::Folder {
                            path: folder.clone(),
                        },
                        window,
                        cx,
                    );
                })),
            );
        }

        column.child(div().flex_1()).child(
            nav_row(
                "nav-settings",
                IconName::Settings,
                "Settings".into(),
                route == Route::Settings,
                rail,
                0,
                &palette,
            )
            .on_click(
                cx.listener(|this, _, window, cx| this.navigate(Route::Settings, window, cx)),
            ),
        )
    }

    fn render_pinned(
        &self,
        current: Option<&Path>,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pinned = self.settings.pinned.clone();
        let mut section = v_flex().pt_4().gap_0p5();
        if pinned.is_empty() {
            return section;
        }
        section = section.child(div().px_4().pb_1().child(kicker("Pinned", palette)));
        for (index, folder) in pinned.into_iter().enumerate() {
            let active = current == Some(folder.as_path());
            let target = folder.clone();
            let menu_path = folder.clone();
            let is_root = self.settings.libraries.contains(&folder);
            let workspace = cx.entity().downgrade();
            section = section.child(
                nav_row(
                    ("pinned", index),
                    IconName::Pin,
                    display_name(&folder).into(),
                    active,
                    false,
                    0,
                    palette,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.navigate(
                        Route::Folder {
                            path: target.clone(),
                        },
                        window,
                        cx,
                    );
                }))
                .context_menu(move |menu, _, _| {
                    super::menus::folder_menu(menu, &menu_path, true, is_root, &workspace)
                }),
            );
        }
        section
    }

    fn render_libraries(
        &mut self,
        current: Option<&Path>,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut section = v_flex().pt_4().gap_0p5().child(
            h_flex()
                .px_4()
                .pb_1()
                .justify_between()
                .items_center()
                .child(kicker("Libraries", palette))
                .child(
                    Button::new("add-library")
                        .ghost()
                        .xsmall()
                        .icon(IconName::Plus)
                        .tooltip_with_action("Add tab folder", &AddLibrary, Some(WORKSPACE))
                        .on_click(cx.listener(|this, _, window, cx| this.add_library(window, cx))),
                ),
        );
        let roots = self.settings.libraries.clone();
        if roots.is_empty() {
            return section
                .child(
                    div()
                        .px_4()
                        .py_1()
                        .text_sm()
                        .text_color(palette.text_faint)
                        .child("Add a folder of tabs to get started."),
                )
                .child(add_folder_row(
                    palette,
                    self.tour_highlights(TourTarget::AddFolder),
                    cx,
                ));
        }
        let mut rows: Vec<(PathBuf, usize)> = Vec::new();
        for root in &roots {
            self.collect_tree(root, 0, current, &mut rows, cx);
        }
        for (index, (path, depth)) in rows.into_iter().enumerate() {
            let active = current == Some(path.as_path());
            let icon = if depth == 0 {
                IconName::Library
            } else {
                IconName::Folder
            };
            let target = path.clone();
            let menu_path = path.clone();
            let pinned = self.settings.is_pinned(&path);
            let workspace = cx.entity().downgrade();
            section = section.child(
                nav_row(
                    ("library", index),
                    icon,
                    display_name(&path).into(),
                    active,
                    false,
                    depth,
                    palette,
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.navigate(
                        Route::Folder {
                            path: target.clone(),
                        },
                        window,
                        cx,
                    );
                }))
                .context_menu(move |menu, _, _| {
                    super::menus::folder_menu(menu, &menu_path, pinned, depth == 0, &workspace)
                }),
            );
        }
        section.child(add_folder_row(
            palette,
            self.tour_highlights(TourTarget::AddFolder),
            cx,
        ))
    }

    /// Flattens the sidebar tree: a root, then — along the path to the
    /// current folder only — one level of children at each step.
    fn collect_tree(
        &mut self,
        folder: &Path,
        depth: usize,
        current: Option<&Path>,
        rows: &mut Vec<(PathBuf, usize)>,
        cx: &mut Context<Self>,
    ) {
        rows.push((folder.to_path_buf(), depth));
        let on_path = current.is_some_and(|current| current.starts_with(folder));
        if !on_path || depth >= 4 {
            return;
        }
        let Some(children) = self.subfolders(folder, cx) else {
            return;
        };
        for child in children {
            self.collect_tree(&child.path, depth.saturating_add(1), current, rows, cx);
        }
    }

    // ----- Bottom bar ----------------------------------------------------

    pub(super) fn render_bottom_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.is_reader() {
            return self.render_page_strip(window, cx).into_any_element();
        }
        let palette = *self.palette();
        let status = self.status_text();
        let grid_route = matches!(
            self.history.route(),
            Route::Folder { .. } | Route::Search { .. } | Route::Favorites
        ) && self.settings.view_mode == ViewMode::Grid;
        h_flex()
            .h(metrics::STATUS_BAR)
            .flex_shrink_0()
            .px_4()
            .gap_3()
            .items_center()
            .bg(palette.chrome)
            .border_t_1()
            .border_color(palette.hairline)
            .text_xs()
            .text_color(palette.text_muted)
            .child(div().flex_1().child(status))
            .when(grid_route, |bar| {
                bar.child(
                    Icon::new(IconName::Image)
                        .xsmall()
                        .text_color(palette.text_faint),
                )
                .child(div().w(px(120.0)).child(Slider::new(&self.thumb_slider)))
                .child(
                    Icon::new(IconName::Image)
                        .small()
                        .text_color(palette.text_faint),
                )
            })
            .into_any_element()
    }

    fn status_text(&self) -> String {
        match self.history.route() {
            Route::Folder { .. } => self.listing.as_ref().map_or_else(
                || {
                    if self.loading {
                        "Loading…".to_owned()
                    } else {
                        String::new()
                    }
                },
                |listing| {
                    let mut parts = Vec::new();
                    if !listing.folders.is_empty() {
                        parts.push(plural(listing.folders.len(), "folder"));
                    }
                    parts.push(plural(listing.documents.len(), "document"));
                    parts.push(plural(listing.known_pages(), "page"));
                    if self.selected_path().is_some() {
                        parts.push("1 selected".to_owned());
                    }
                    parts.join("  ·  ")
                },
            ),
            Route::Search { .. } => {
                if self.searching {
                    "Searching…".to_owned()
                } else {
                    plural(self.search_results.len(), "result")
                }
            }
            Route::Home => plural(self.settings.libraries.len(), "library"),
            Route::Recent => plural(self.settings.recents.len(), "recent document"),
            Route::Favorites => plural(self.settings.favorites.len(), "favorite"),
            Route::Settings | Route::Reader { .. } => String::new(),
        }
    }
}

impl Workspace {
    /// The zoom percentage, clickable for presets (mouse-only zooming).
    fn zoom_menu(zoom: String, cx: &mut Context<Self>) -> impl IntoElement {
        let workspace = cx.entity().downgrade();
        Button::new("zoom-presets")
            .ghost()
            .xsmall()
            .label(zoom)
            .tooltip("Zoom presets")
            .dropdown_menu(move |menu, _, _| {
                let mut menu = menu
                    .item(super::menus::command(
                        "Fit page",
                        IconName::Scan,
                        &workspace,
                        |this, _, cx| {
                            this.set_fit(riffle_library::settings::FitMode::Page, cx);
                        },
                    ))
                    .item(super::menus::command(
                        "Fit width",
                        IconName::MoveHorizontal,
                        &workspace,
                        |this, _, cx| {
                            this.set_fit(riffle_library::settings::FitMode::Width, cx);
                        },
                    ))
                    .separator();
                for percent in [50.0_f32, 75.0, 100.0, 150.0, 200.0] {
                    let label = format!("{percent:.0}%");
                    menu = menu.item(super::menus::command(
                        &label,
                        IconName::ZoomIn,
                        &workspace,
                        move |this, _, cx| {
                            this.set_zoom_percent(percent, cx);
                        },
                    ));
                }
                menu
            })
    }

    /// Single page, two pages or continuous scrolling.
    fn layout_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.settings.reader_layout;
        let workspace = cx.entity().downgrade();
        Button::new("reader-layout")
            .ghost()
            .small()
            .icon(layout_icon(current))
            .tooltip("Page layout")
            .dropdown_menu(move |mut menu, _, _| {
                for layout in ReaderLayout::ALL {
                    menu = menu.item(
                        super::menus::command(
                            layout.label(),
                            layout_icon(layout),
                            &workspace,
                            move |this, _, cx| this.set_reader_layout(layout, cx),
                        )
                        .checked(layout == current),
                    );
                }
                menu
            })
    }

    /// The two scan cleanup switches, right where the page is.
    fn cleanup_menu(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let preparation = self.settings.preparation();
        let workspace = cx.entity().downgrade();
        Button::new("reader-cleanup")
            .ghost()
            .small()
            .icon(IconName::WandSparkles)
            .selected(preparation.crop || preparation.upright)
            .tooltip("Scan cleanup")
            .dropdown_menu(move |menu, _, _| {
                menu.item(
                    super::menus::command(
                        "Crop scanner borders",
                        IconName::Crop,
                        &workspace,
                        move |this, window, cx| {
                            let next = Preparation {
                                crop: !preparation.crop,
                                ..preparation
                            };
                            this.set_preparation(next, window, cx);
                        },
                    )
                    .checked(preparation.crop),
                )
                .item(
                    super::menus::command(
                        "Fix upside-down pages",
                        IconName::RotateCw,
                        &workspace,
                        move |this, window, cx| {
                            let next = Preparation {
                                upright: !preparation.upright,
                                ..preparation
                            };
                            this.set_preparation(next, window, cx);
                        },
                    )
                    .checked(preparation.upright),
                )
            })
    }

    /// Star or un-star the open document.
    fn reader_favorite_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let path = self
            .reader
            .as_ref()
            .map(|reader| reader.document.path().to_path_buf());
        let favorite = path
            .as_deref()
            .is_some_and(|path| self.settings.is_favorite(path));
        Button::new("reader-favorite")
            .ghost()
            .small()
            .icon(if favorite {
                IconName::StarOff
            } else {
                IconName::Star
            })
            .selected(favorite)
            .tooltip(if favorite {
                "Remove from Favorites"
            } else {
                "Add to Favorites"
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                if let Some(path) = &path {
                    this.toggle_favorite(path, window, cx);
                }
            }))
    }
}

/// The always-visible "Add tab folder…" button under the libraries, so a
/// new library is one click away without visiting Settings.
/// `highlight` lights it up while the first-run tour points at it.
fn add_folder_row(
    palette: &Palette,
    highlight: bool,
    cx: &mut Context<Workspace>,
) -> gpui::Stateful<Div> {
    div()
        .id("sidebar-add-folder")
        .mx_2()
        .mt_2()
        .h(px(36.0))
        .px_3()
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(metrics::CONTROL_RADIUS)
        .border_1()
        .border_dashed()
        .border_color(palette.control_border)
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(palette.accent)
        .cursor_pointer()
        .hover(|row| row.bg(palette.accent_wash))
        .when(highlight, |row| {
            row.border_2()
                .border_color(palette.accent)
                .bg(palette.accent_wash)
                .shadow_md()
        })
        .child(
            Icon::new(IconName::FolderPlus)
                .small()
                .text_color(palette.accent),
        )
        .child("Add tab folder…")
        .on_click(cx.listener(|this, _, window, cx| this.add_library(window, cx)))
}

/// The ⋯ menu.
fn overflow_menu() -> impl IntoElement {
    Button::new("more")
        .ghost()
        .small()
        .icon(IconName::Ellipsis)
        .dropdown_menu(|menu, _, _| {
            menu.menu_with_icon(
                "Add tab folder…",
                IconName::FolderPlus,
                Box::new(AddLibrary),
            )
            .separator()
            .menu_with_icon("Print…", IconName::Printer, Box::new(Print))
            .menu_with_icon("Export as PDF…", IconName::FileDown, Box::new(ExportPdf))
            .separator()
            .menu_with_icon("Refresh", IconName::RefreshCw, Box::new(Refresh))
            .menu_with_icon(
                "Full screen",
                IconName::Maximize,
                Box::new(ToggleFullscreen),
            )
            .separator()
            .menu_with_icon(
                "Keyboard shortcuts",
                IconName::Keyboard,
                Box::new(ShowShortcuts),
            )
            .menu_with_icon("Take the tour", IconName::Sparkles, Box::new(StartTour))
            .menu_with_icon(
                "Check for updates",
                IconName::CircleArrowUp,
                Box::new(CheckForUpdates),
            )
            .menu_with_icon("Settings", IconName::Settings, Box::new(OpenSettings))
        })
}

/// Makes a control in the top bar clickable on Windows.
///
/// The top bar doubles as the window's title bar. Windows treats a press
/// there as the start of a window move, and its move loop swallows the
/// release, so anything that acts on a completed click (buttons,
/// breadcrumbs) would never fire. `occlude` takes the control out of the
/// drag area; stopping the press covers a click that lands before the
/// pointer's new position is known (a tap, say). The gaps between controls
/// still move the window. Tests find the control by `name`.
fn clickable<E: InteractiveElement>(name: &'static str, control: E) -> E {
    control
        .debug_selector(|| name.to_owned())
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// The icon that stands for a reader layout.
const fn layout_icon(layout: ReaderLayout) -> IconName {
    match layout {
        ReaderLayout::Single => IconName::File,
        ReaderLayout::Spread => IconName::Columns2,
        ReaderLayout::Vertical => IconName::GalleryVerticalEnd,
        ReaderLayout::Horizontal => IconName::GalleryHorizontalEnd,
    }
}

/// "3 documents", "1 library"; nouns ending in `y` become `-ies`.
pub(super) fn plural(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else if let Some(stem) = noun.strip_suffix('y') {
        format!("{count} {stem}ies")
    } else {
        format!("{count} {noun}s")
    }
}

/// A sidebar row: icon and label, with the accent bar when active.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "two independent visual states of one row"
)]
fn nav_row(
    id: impl Into<gpui::ElementId>,
    icon: IconName,
    label: SharedString,
    active: bool,
    rail: bool,
    depth: usize,
    palette: &Palette,
) -> gpui::Stateful<Div> {
    let indent = px(14.0f32.mul_add(f32::from(u8::try_from(depth.min(6)).unwrap_or(6)), 16.0));
    let tooltip_label = label.clone();
    div()
        .id(id)
        .relative()
        .h(metrics::ROW)
        .mx_2()
        .rounded(metrics::CONTROL_RADIUS)
        .flex()
        .items_center()
        .gap(px(10.0))
        .pl(if rail { px(12.0) } else { indent - px(8.0) })
        .pr_2()
        .cursor_pointer()
        .text_sm()
        .text_color(if active {
            palette.text
        } else {
            palette.text_muted
        })
        .when(active, |row| {
            row.bg(palette.hover).font_weight(FontWeight::SEMIBOLD)
        })
        .hover(|row| row.bg(palette.hover))
        .child(
            div()
                .absolute()
                .left(px(-8.0))
                .top(px(6.0))
                .bottom(px(6.0))
                .w(px(3.0))
                .rounded(px(2.0))
                .when(active, |bar| bar.bg(palette.accent)),
        )
        .child(Icon::new(icon).small().text_color(if active {
            palette.accent
        } else {
            palette.text_muted
        }))
        .when(!rail, |row| row.child(div().truncate().child(label)))
        .when(rail, |row| {
            row.tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(tooltip_label.clone()).build(window, cx)
            })
        })
}

#[cfg(test)]
mod tests {
    use super::plural;

    #[test]
    fn pluralises() {
        assert_eq!(plural(1, "page"), "1 page");
        assert_eq!(plural(3, "page"), "3 pages");
        assert_eq!(plural(2, "library"), "2 libraries");
        assert_eq!(plural(0, "result"), "0 results");
    }
}

#[cfg(test)]
mod top_bar_tests {
    use std::path::Path;

    use gpui::{
        AppContext as _, Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels,
        PlatformInput, Point, TestAppContext, VisualTestContext, point, px,
    };
    use riffle_library::{Route, Settings};

    use crate::workspace::{AppPaths, Workspace};

    /// Opens the app on a tab two folders deep in a library.
    fn open_tab(home: &Path, cx: &mut TestAppContext) -> (Entity<Workspace>, VisualTestContext) {
        let library = home.join("Tabs");
        let folder = library.join("Blues");
        std::fs::create_dir_all(&folder).unwrap();
        let tab = folder.join("riff.png");
        image::GrayImage::from_pixel(120, 160, image::Luma([255]))
            .save(&tab)
            .unwrap();
        let paths = AppPaths {
            settings: home.join("settings.toml"),
            thumbnails: home.join("thumbnails"),
            print_spool: home.join("print"),
        };
        Settings {
            libraries: vec![library],
            check_updates: false,
            tour_seen: true,
            ..Settings::default()
        }
        .save(&paths.settings)
        .unwrap();
        cx.update(gpui_component::init);
        let (root, window) = cx.add_window_view(|window, cx| {
            let workspace = cx.new(|cx| Workspace::new(paths, Some(tab), window, cx));
            gpui_component::Root::new(workspace, window, cx)
        });
        let workspace = root.read_with(window, |root, _| {
            root.view().clone().downcast::<Workspace>().unwrap()
        });
        window.run_until_parked();
        let window = window.clone();
        (workspace, window)
    }

    fn bounds(name: &'static str, cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.debug_bounds(name)
            .unwrap_or_else(|| panic!("{name} is not drawn"))
    }

    /// Whether Riffle keeps a press at `at` for itself. If not, Windows
    /// takes it as the start of a window move and the click is lost.
    fn keeps_press(at: Point<Pixels>, cx: &mut VisualTestContext) -> bool {
        cx.simulate_mouse_move(at, None, Modifiers::default());
        let press = PlatformInput::MouseDown(MouseDownEvent {
            button: MouseButton::Left,
            position: at,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        });
        cx.update(|window, cx| !window.dispatch_event(press, cx).propagate)
    }

    fn release(at: Point<Pixels>, cx: &mut VisualTestContext) {
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        cx.run_until_parked();
    }

    /// A click as Windows delivers it: without the press, no release.
    fn click(at: Point<Pixels>, cx: &mut VisualTestContext) {
        if keeps_press(at, cx) {
            release(at, cx);
        }
    }

    fn along(bounds: Bounds<Pixels>, fraction: f32) -> Point<Pixels> {
        point(
            bounds.left() + bounds.size.width * fraction,
            bounds.center().y,
        )
    }

    #[gpui::test]
    fn no_control_in_the_top_bar_drags_the_window(cx: &mut TestAppContext) {
        let home = tempfile::tempdir().unwrap();
        let (workspace, mut cx) = open_tab(home.path(), cx);
        // Released away from the control, so nothing is clicked.
        let away = point(px(400.0), px(400.0));
        for name in ["history", "breadcrumb", "pages", "tools", "menu"] {
            let at = bounds(name, &mut cx).center();
            assert!(keeps_press(at, &mut cx), "reader: {name}");
            release(away, &mut cx);
        }
        workspace.update_in(&mut cx, |workspace, window, cx| {
            workspace.navigate(Route::Home, window, cx);
        });
        for name in [
            "sidebar",
            "history",
            "breadcrumb",
            "search",
            "tools",
            "menu",
        ] {
            let at = bounds(name, &mut cx).center();
            assert!(keeps_press(at, &mut cx), "library: {name}");
            release(away, &mut cx);
        }
        let crumbs = bounds("breadcrumb", &mut cx);
        let gap = point(crumbs.right() + px(30.0), crumbs.center().y);
        assert!(!keeps_press(gap, &mut cx), "the empty bar moves the window");
    }

    #[gpui::test]
    fn up_breadcrumbs_and_print_work_from_an_open_tab(cx: &mut TestAppContext) {
        let home = tempfile::tempdir().unwrap();
        let library = home.path().join("Tabs");
        let folder = library.join("Blues");
        let (workspace, mut cx) = open_tab(home.path(), cx);
        let route = |cx: &mut VisualTestContext| {
            workspace.read_with(cx, |workspace, _| workspace.history.route().clone())
        };
        assert!(matches!(route(&mut cx), Route::Reader { .. }));

        // Print is the last of the reader's tools.
        let tools = bounds("tools", &mut cx);
        let print = point(tools.right() - px(12.0), tools.center().y);
        click(print, &mut cx);
        workspace.update(&mut cx, |workspace, cx| {
            assert!(workspace.print_dialog.is_some());
            workspace.close_print_dialog(cx);
        });

        // Up is the last of the three history buttons.
        let up = along(bounds("history", &mut cx), 5.0 / 6.0);
        click(up, &mut cx);
        assert_eq!(
            route(&mut cx),
            Route::Folder {
                path: folder.clone()
            }
        );
        workspace.read_with(&cx, |workspace, _| {
            assert_eq!(
                workspace.selected_path(),
                Some(folder.join("riff.png").as_path())
            );
        });

        // Back returns to the tab.
        let back = along(bounds("history", &mut cx), 1.0 / 6.0);
        click(back, &mut cx);
        assert!(matches!(route(&mut cx), Route::Reader { .. }));

        // The first breadcrumb is the library.
        let crumbs = bounds("breadcrumb", &mut cx);
        let first = point(crumbs.left() + px(6.0), crumbs.center().y);
        click(first, &mut cx);
        assert_eq!(route(&mut cx), Route::Folder { path: library });
    }
}
