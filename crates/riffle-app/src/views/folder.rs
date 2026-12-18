//! A folder's contents as a thumbnail grid or a list.
//!
//! The grid is virtualised by hand: only rows intersecting the viewport
//! render real tiles (and request thumbnails); the rest are fixed-height
//! spacers, so a folder of thousands of pages scrolls smoothly and loads
//! only what is seen.

use std::path::Path;

use gpui::{
    AnyElement, ClickEvent, Context, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div,
    prelude::FluentBuilder as _, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::{ContextMenuExt as _, DropdownMenu as _};
use gpui_component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit_assets::IconName;
use riffle_library::settings::ViewMode;
use riffle_library::{Document, FolderEntry, SortKey, SortOrder};

use super::home::page_at;
use super::widgets::{PAGE_ASPECT, caption, empty_state, paper, selectable, serif_title};
use crate::theme::{Palette, metrics};
use crate::thumbs::ThumbKey;
use crate::workspace::{Workspace, display_name, human_size, pixels};

/// Caption block under each thumbnail.
const CAPTION: f32 = 46.0;
/// Horizontal gap between tiles.
const GAP: f32 = 24.0;
/// Extra rows rendered above and below the viewport.
const OVERSCAN: usize = 2;

impl Workspace {
    pub(super) fn render_folder(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = *self.palette();
        if let Some(error) = self.listing_error.clone() {
            return empty_state(
                IconName::FolderSearch,
                "This folder can’t be opened",
                &error,
                vec![
                    Button::new("folder-retry")
                        .label("Try again")
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx)))
                        .into_any_element(),
                ],
                &palette,
            )
            .into_any_element();
        }
        let Some(listing) = self.listing.clone() else {
            return div().size_full().into_any_element();
        };
        if listing.folders.is_empty() && listing.documents.is_empty() {
            return empty_state(
                IconName::FileMusic,
                "No tabs here yet",
                "This folder has no fax pages (.001, .sci, .dcx or .fax) and no subfolders.",
                Vec::new(),
                &palette,
            )
            .into_any_element();
        }
        let title = display_name(&listing.path);
        let caption_text = format!(
            "{} · {}",
            super::shell::plural(listing.documents.len(), "document"),
            super::shell::plural(listing.known_pages(), "page")
        );
        let header = h_flex()
            .pb(px(20.0))
            .gap_3()
            .items_end()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(serif_title(title, px(36.0), &palette))
                    .child(caption(caption_text, &palette)),
            )
            .child(self.sort_button(cx))
            .child(
                Button::new("refresh-folder")
                    .ghost()
                    .small()
                    .icon(IconName::RefreshCw)
                    .tooltip("Refresh")
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
            );
        let folders = self.render_folder_cards(&listing.folders, window, cx);
        let documents = match self.settings.view_mode {
            ViewMode::Grid => self
                .render_document_grid(&listing.documents, window, cx)
                .into_any_element(),
            ViewMode::List => self
                .render_document_list(&listing.documents, cx)
                .into_any_element(),
        };
        div()
            .id("folder-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.grid_scroll)
            .child(
                v_flex()
                    .px(metrics::GUTTER)
                    .py(px(26.0))
                    .child(header)
                    .child(folders)
                    .child(documents),
            )
            .into_any_element()
    }

    fn render_folder_cards(
        &mut self,
        folders: &[FolderEntry],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if folders.is_empty() {
            return div().into_any_element();
        }
        let palette = *self.palette();
        let selected = self.selected_path().map(Path::to_path_buf);
        let mut row = h_flex().gap(px(16.0)).flex_wrap().pb(px(28.0));
        for (index, folder) in folders.iter().enumerate() {
            let is_selected = selected.as_deref() == Some(folder.path.as_path());
            let card = self.folder_card(("folder-card", index), &folder.path, window, cx);
            let path = folder.path.clone();
            let pinned = self.settings.is_pinned(&path);
            let menu_path = path.clone();
            let workspace = cx.entity().downgrade();
            row = row.child(
                div()
                    .id(("folder-wrap", index))
                    .rounded(px(13.0))
                    .border_2()
                    .border_color(if is_selected {
                        palette.accent
                    } else {
                        gpui::transparent_black()
                    })
                    .child(card)
                    .on_mouse_down(
                        gpui::MouseButton::Right,
                        cx.listener(move |this, _, _, cx| {
                            this.select(&path, cx);
                        }),
                    )
                    .context_menu(move |menu, _, _| {
                        super::menus::folder_menu(menu, &menu_path, pinned, false, &workspace)
                    }),
            );
        }
        v_flex()
            .child(
                div()
                    .pb_2()
                    .child(super::widgets::kicker("Folders", &palette)),
            )
            .child(row)
            .into_any_element()
    }

    fn render_document_grid(
        &mut self,
        documents: &[Document],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if documents.is_empty() {
            return div().into_any_element();
        }
        let palette = *self.palette();
        let thumb_height = crate::workspace::as_f32(self.settings.thumbnail_size);
        let tile_width = thumb_height.mul_add(PAGE_ASPECT, 12.0);
        let row_height = thumb_height + 12.0 + CAPTION + 18.0;
        let available = 2.0f32.mul_add(-pixels(metrics::GUTTER), self.content_width(window));
        let columns = columns_for(available, tile_width);
        self.last_columns = columns;
        let rows = documents.len().div_ceil(columns);

        // Which rows are on screen, from the scroll position.
        let viewport = pixels(self.grid_scroll.bounds().size.height)
            .max(pixels(window.viewport_size().height));
        let scrolled = -pixels(self.grid_scroll.offset().y);
        let header_allowance = 120.0;
        let first_visible =
            to_index(((scrolled - header_allowance) / row_height).floor()).saturating_sub(OVERSCAN);
        let last_visible = to_index(((scrolled + viewport) / row_height).ceil())
            .saturating_add(OVERSCAN)
            .min(rows);

        let selected = self.selected_path().map(Path::to_path_buf);
        let scale = window.scale_factor();
        let mut grid = v_flex().gap(px(0.0));
        for row_index in 0..rows {
            if row_index < first_visible || row_index >= last_visible {
                grid = grid.child(div().h(px(row_height)));
                continue;
            }
            let start = row_index.saturating_mul(columns);
            let end = start.saturating_add(columns).min(documents.len());
            let mut row = h_flex().h(px(row_height)).gap(px(GAP)).items_start();
            for (offset, document) in documents
                .get(start..end)
                .unwrap_or_default()
                .iter()
                .enumerate()
            {
                let index = start.saturating_add(offset);
                let is_selected = selected.as_deref() == Some(document.path());
                let thumb =
                    self.thumbs
                        .get(&ThumbKey::new(page_at(document, 0), thumb_height, scale));
                row = row.child(self.document_tile(
                    index,
                    document,
                    &thumb,
                    thumb_height,
                    is_selected,
                    &palette,
                    cx,
                ));
            }
            grid = grid.child(row);
        }
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        grid.into_any_element()
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "a tile needs its data, state and styling"
    )]
    pub(super) fn document_tile(
        &self,
        index: usize,
        document: &Document,
        thumb: &crate::thumbs::Thumb,
        thumb_height: f32,
        selected: bool,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let width = px(thumb_height * PAGE_ASPECT);
        let path = document.path().to_path_buf();
        let favorite = self.settings.is_favorite(&path);
        let pages = document.known_page_count();
        let detail = format!(
            "{} · {}",
            pages.map_or_else(
                || document.kind.label().to_owned(),
                |pages| super::shell::plural(pages, "page")
            ),
            human_size(document.size)
        );
        let open_path = path.clone();
        let menu_path = path.clone();
        let right_click_path = path;
        let workspace = cx.entity().downgrade();
        v_flex()
            .id(("tile", index))
            .w(width + px(12.0))
            .gap_1()
            .cursor_pointer()
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                window.focus(&this.focus, cx);
                if event.click_count() >= 2 {
                    this.activate(&open_path, window, cx);
                } else {
                    this.select(&open_path, cx);
                }
            }))
            .child(selectable(
                paper(thumb, width, px(thumb_height), palette),
                selected,
                palette,
            ))
            .child(
                h_flex()
                    .px_1()
                    .gap_1()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(document.title.clone()),
                    )
                    .when(favorite, |row| {
                        row.child(
                            Icon::new(IconName::Star)
                                .xsmall()
                                .text_color(palette.accent),
                        )
                    }),
            )
            .child(
                div()
                    .px_1()
                    .text_xs()
                    .text_color(palette.text_muted)
                    .truncate()
                    .child(detail),
            )
            .on_mouse_down(
                gpui::MouseButton::Right,
                cx.listener(move |this, _, _, cx| this.select(&right_click_path, cx)),
            )
            .context_menu(move |menu, _, _| {
                super::menus::document_menu(menu, &menu_path, favorite, &workspace)
            })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one screen"
    )]
    fn render_document_list(
        &mut self,
        documents: &[Document],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let selected = self.selected_path().map(Path::to_path_buf);
        let header = h_flex()
            .px_3()
            .py_2()
            .gap_3()
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(palette.text_faint)
            .border_b_1()
            .border_color(palette.hairline)
            .child(div().flex_1().child("NAME"))
            .child(div().w(px(90.0)).child("PAGES"))
            .child(div().w(px(130.0)).child("FORMAT"))
            .child(div().w(px(80.0)).text_right().child("SIZE"));
        let mut list = v_flex().child(header);
        for (index, document) in documents.iter().enumerate() {
            let is_selected = selected.as_deref() == Some(document.path());
            let path = document.path().to_path_buf();
            let menu_path = path.clone();
            let right_click_path = path.clone();
            let favorite = self.settings.is_favorite(&path);
            let workspace = cx.entity().downgrade();
            list = list.child(
                h_flex()
                    .id(("row", index))
                    .h(metrics::ROW)
                    .px_3()
                    .gap_3()
                    .items_center()
                    .rounded(metrics::CONTROL_RADIUS)
                    .text_sm()
                    .cursor_pointer()
                    .when(is_selected, |row| row.bg(palette.accent_wash))
                    .hover(|row| row.bg(palette.hover))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        window.focus(&this.focus, cx);
                        if event.click_count() >= 2 {
                            this.activate(&path, window, cx);
                        } else {
                            this.select(&path, cx);
                        }
                    }))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(
                                Icon::new(IconName::FileMusic)
                                    .small()
                                    .text_color(palette.text_muted),
                            )
                            .child(div().truncate().child(document.title.clone())),
                    )
                    .child(
                        div().w(px(90.0)).text_color(palette.text_muted).child(
                            document
                                .known_page_count()
                                .map_or_else(|| "—".to_owned(), |pages| pages.to_string()),
                        ),
                    )
                    .child(
                        div()
                            .w(px(130.0))
                            .text_color(palette.text_muted)
                            .child(document.kind.label()),
                    )
                    .child(
                        div()
                            .w(px(80.0))
                            .text_right()
                            .text_color(palette.text_muted)
                            .child(human_size(document.size)),
                    )
                    .on_mouse_down(
                        gpui::MouseButton::Right,
                        cx.listener(move |this, _, _, cx| this.select(&right_click_path, cx)),
                    )
                    .context_menu(move |menu, _, _| {
                        super::menus::document_menu(menu, &menu_path, favorite, &workspace)
                    }),
            );
        }
        list
    }

    /// The sort menu: field and direction, both clickable.
    fn sort_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (key, order) = (self.settings.sort_key, self.settings.sort_order);
        let label = format!(
            "Sort: {} {}",
            sort_label(key),
            if order == SortOrder::Ascending {
                "↑"
            } else {
                "↓"
            }
        );
        let workspace = cx.entity().downgrade();
        Button::new("sort")
            .ghost()
            .small()
            .icon(IconName::ArrowDownWideNarrow)
            .label(label)
            .dropdown_menu(move |menu, _, _| {
                let mut menu = menu;
                for choice in [SortKey::Name, SortKey::Modified, SortKey::Size] {
                    menu = menu.item(
                        super::menus::command(
                            sort_label(choice),
                            IconName::ArrowDownWideNarrow,
                            &workspace,
                            move |this, _, cx| {
                                this.set_sort(choice, order, cx);
                            },
                        )
                        .checked(choice == key),
                    );
                }
                menu = menu.separator();
                for (direction, text) in [
                    (SortOrder::Ascending, "Ascending"),
                    (SortOrder::Descending, "Descending"),
                ] {
                    menu = menu.item(
                        super::menus::command(
                            text,
                            IconName::ArrowDownWideNarrow,
                            &workspace,
                            move |this, _, cx| {
                                this.set_sort(key, direction, cx);
                            },
                        )
                        .checked(direction == order),
                    );
                }
                menu
            })
    }

    /// Width of the content area, measured when possible, else estimated.
    pub(crate) fn content_width(&self, window: &Window) -> f32 {
        let measured = pixels(self.grid_scroll.bounds().size.width);
        if measured > 1.0 {
            return measured;
        }
        let sidebar = if self.settings.show_sidebar {
            metrics::SIDEBAR
        } else {
            metrics::RAIL
        };
        let preview = if self.settings.show_preview {
            metrics::PREVIEW_PANEL
        } else {
            px(0.0)
        };
        pixels(window.viewport_size().width - sidebar - preview)
    }

    /// Columns in the current grid (for Up/Down keyboard moves).
    pub(crate) fn grid_columns(&self) -> isize {
        if self.settings.view_mode == ViewMode::List {
            return 1;
        }
        isize::try_from(self.last_columns.max(1)).unwrap_or(1)
    }
}

/// Menu label for a sort field.
const fn sort_label(key: SortKey) -> &'static str {
    match key {
        SortKey::Name => "Name",
        SortKey::Modified => "Date modified",
        SortKey::Size => "Size",
    }
}

/// How many tiles of `tile` width fit in `available` width.
fn columns_for(available: f32, tile: f32) -> usize {
    let per_tile = tile + GAP;
    to_index(((available + GAP) / per_tile).floor()).max(1)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to a non-negative row index first"
)]
const fn to_index(value: f32) -> usize {
    if value.is_finite() {
        value.max(0.0) as usize
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{columns_for, to_index};

    #[test]
    fn columns_fill_the_width() {
        assert_eq!(columns_for(1000.0, 176.0), 5);
        assert_eq!(columns_for(10.0, 176.0), 1);
        assert_eq!(to_index(-4.0), 0);
        assert_eq!(to_index(f32::NAN), 0);
    }
}
