//! Home: pick up where you left off, pinned folders and libraries.

use std::path::{Path, PathBuf};

use gpui::{
    Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px, relative,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::menu::ContextMenuExt as _;
use gpui_component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit_assets::IconName;
use riffle_library::{Document, PageRef, Route};

use super::widgets::{PAGE_ASPECT, caption, empty_state, fanned_pages, paper, serif_title};
use crate::theme::{Palette, metrics};
use crate::thumbs::{Thumb, ThumbKey};
use crate::workspace::{Workspace, display_name};

/// Continue-reading cards shown on Home.
const CONTINUE_READING: usize = 6;
const CARD_HEIGHT: f32 = 210.0;

impl Workspace {
    pub(super) fn render_home(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        if self.settings.libraries.is_empty() && self.settings.recents.is_empty() {
            return div().size_full().child(empty_state(
                IconName::Guitar,
                "Your tab library starts here",
                "Add a folder of scanned tab pages (.001, .sci, .dcx or .fax files). \
                 Riffle never changes your files.",
                vec![
                    Button::new("first-folder")
                        .primary()
                        .label("Add a tab folder…")
                        .icon(IconName::FolderPlus)
                        .on_click(cx.listener(|this, _, window, cx| this.add_library(window, cx)))
                        .into_any_element(),
                ],
                &palette,
            ));
        }
        let headline = if self.settings.recents.is_empty() {
            "Your tab library"
        } else {
            "Pick up where you left off"
        };
        let continue_row = self.render_continue_reading(window, cx);
        let pinned = self.render_pinned_cards(window, cx);
        let libraries = self.render_library_rows(cx);
        div().size_full().child(
            v_flex()
                .id("home")
                .size_full()
                .overflow_y_scroll()
                .px(metrics::GUTTER)
                .py(px(28.0))
                .gap(px(28.0))
                .child(serif_title(headline, px(38.0), &palette))
                .child(continue_row)
                .child(pinned)
                .child(libraries),
        )
    }

    fn render_continue_reading(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = *self.palette();
        let recents: Vec<_> = self
            .settings
            .recents
            .iter()
            .take(CONTINUE_READING)
            .cloned()
            .collect();
        let mut row = h_flex().gap(px(24.0)).flex_wrap();
        let height = px(CARD_HEIGHT);
        let width = height * PAGE_ASPECT;
        let scale = window.scale_factor();
        let mut shown = 0_usize;
        for (index, recent) in recents.into_iter().enumerate() {
            let Some(document) = self.resolved_document(&recent.path, cx) else {
                continue;
            };
            shown = shown.saturating_add(1);
            let page = page_at(&document, recent.page);
            let thumb = self.thumbs.get(&ThumbKey::new(page, CARD_HEIGHT, scale));
            let count = recent.page_count.max(1);
            let progress = ratio(recent.page.saturating_add(1), count);
            let target = document.clone();
            let menu_path = document.path().to_path_buf();
            let right_click_path = menu_path.clone();
            let favorite = self.settings.is_favorite(&menu_path);
            let workspace = cx.entity().downgrade();
            row = row.child(
                v_flex()
                    .id(("continue", index))
                    .w(width)
                    .gap_2()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_document(&target, window, cx);
                    }))
                    .child(paper(&thumb, width, height, &palette))
                    .child(
                        div()
                            .h(px(3.0))
                            .w_full()
                            .rounded(px(2.0))
                            .bg(palette.hairline)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progress))
                                    .rounded(px(2.0))
                                    .bg(palette.accent),
                            ),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(document.title.clone()),
                    )
                    .child(
                        caption(
                            format!(
                                "Page {} of {count} · {}",
                                recent.page.saturating_add(1),
                                folder_label(document.path())
                            ),
                            &palette,
                        )
                        .truncate(),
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
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        section("Continue reading", &palette).when_some_child(shown > 0, row)
    }

    fn render_pinned_cards(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = *self.palette();
        let pinned = self.settings.pinned.clone();
        let mut row = h_flex().gap(px(16.0)).flex_wrap();
        for (index, folder) in pinned.iter().enumerate() {
            row = row.child(self.folder_card(("pinned-card", index), folder, window, cx));
        }
        section("Pinned folders", &palette).when_some_child(!pinned.is_empty(), row)
    }

    /// A card with a fanned preview of a folder's first pages.
    pub(super) fn folder_card<I: Into<gpui::ElementId>>(
        &mut self,
        id: I,
        folder: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<I> {
        let palette = *self.palette();
        let summary = self.summary(folder, cx);
        let scale = window.scale_factor();
        let thumbs: Vec<Thumb> = summary.as_ref().map_or_default(|summary| {
            summary
                .preview
                .iter()
                .map(|document| {
                    self.thumbs
                        .get(&ThumbKey::new(page_at(document, 0), 96.0, scale))
                })
                .collect()
        });
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        let detail = summary.map_or_else(
            || "…".to_owned(),
            |summary| {
                let mut parts = Vec::new();
                if summary.folders > 0 {
                    parts.push(super::shell::plural(summary.folders, "folder"));
                }
                if summary.documents > 0 || summary.folders == 0 {
                    parts.push(super::shell::plural(summary.documents, "document"));
                }
                parts.join(" · ")
            },
        );
        let target = folder.to_path_buf();
        h_flex()
            .id(id)
            .w(px(300.0))
            .p_3()
            .gap_3()
            .items_center()
            .rounded(metrics::CARD_RADIUS)
            .bg(palette.raised)
            .border_1()
            .border_color(palette.hairline)
            .cursor_pointer()
            .hover(|card| card.border_color(palette.control_border))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.navigate(
                    Route::Folder {
                        path: target.clone(),
                    },
                    window,
                    cx,
                );
            }))
            .child(fanned_pages(&thumbs, px(88.0), &palette))
            .child(
                v_flex()
                    .min_w_0()
                    .gap_1()
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(display_name(folder)),
                    )
                    .child(caption(detail, &palette)),
            )
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one screen"
    )]
    fn render_library_rows(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = *self.palette();
        let roots = self.settings.libraries.clone();
        let mut list = v_flex().gap_2();
        for (index, root) in roots.iter().enumerate() {
            let stats = self.stats(root, cx);
            let counts = stats.map_or_else(
                || "Counting…".to_owned(),
                |stats| {
                    format!(
                        "{} · {}",
                        super::shell::plural(stats.documents, "document"),
                        super::shell::plural(stats.pages, "page")
                    )
                },
            );
            let target = root.clone();
            list = list.child(
                h_flex()
                    .id(("library-row", index))
                    .px_4()
                    .py_3()
                    .gap_3()
                    .items_center()
                    .rounded(metrics::CARD_RADIUS)
                    .bg(palette.raised)
                    .border_1()
                    .border_color(palette.hairline)
                    .cursor_pointer()
                    .hover(|row| row.border_color(palette.control_border))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.navigate(
                            Route::Folder {
                                path: target.clone(),
                            },
                            window,
                            cx,
                        );
                    }))
                    .child(Icon::new(IconName::Library).text_color(palette.accent))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(display_name(root)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_family(crate::theme::fonts::MONO)
                                    .text_color(palette.text_faint)
                                    .truncate()
                                    .child(crate::workspace::short_path(root)),
                            ),
                    )
                    .child(div().text_sm().text_color(palette.text_muted).child(counts))
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .small()
                            .text_color(palette.text_faint),
                    ),
            );
        }
        let add = Button::new("home-add-library")
            .ghost()
            .small()
            .icon(IconName::FolderPlus)
            .label("Add folder")
            .on_click(cx.listener(|this, _, window, cx| this.add_library(window, cx)));
        v_flex()
            .gap_3()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(section_title("Libraries", &palette))
                    .child(add),
            )
            .child(list)
    }
}

/// The page a document was left on (its first page for unknown counts).
pub(super) fn page_at(document: &Document, page: usize) -> PageRef {
    let files = document.files();
    match document.kind {
        riffle_library::DocumentKind::Dcx => PageRef {
            path: document.path().to_path_buf(),
            index: page,
        },
        _ => PageRef {
            path: files
                .get(page)
                .or_else(|| files.first())
                .cloned()
                .unwrap_or_else(PathBuf::new),
            index: 0,
        },
    }
}

/// "Magazine › Issue" context for a document.
fn folder_label(path: &Path) -> String {
    let mut parts: Vec<String> = path
        .parent()
        .into_iter()
        .flat_map(Path::ancestors)
        .take(2)
        .map(display_name)
        .collect();
    parts.reverse();
    parts.join(" › ")
}

#[expect(clippy::cast_precision_loss, reason = "page counts are small")]
fn ratio(part: usize, whole: usize) -> f32 {
    (part as f32 / whole.max(1) as f32).clamp(0.0, 1.0)
}

fn section_title(text: &str, palette: &Palette) -> gpui::Div {
    div()
        .text_lg()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text)
        .child(text.to_owned())
}

fn section(title: &str, palette: &Palette) -> Section {
    Section {
        inner: v_flex().gap_3().child(section_title(title, palette)),
    }
}

/// A titled section that disappears entirely when it has nothing to show.
struct Section {
    inner: gpui::Div,
}

impl Section {
    fn when_some_child(self, show: bool, child: impl IntoElement) -> gpui::AnyElement {
        if show {
            self.inner.child(child).into_any_element()
        } else {
            div().into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{folder_label, ratio};
    use std::path::Path;

    #[test]
    fn labels_and_ratios() {
        assert_eq!(
            folder_label(Path::new("/tabs/GT/March 2000/song.001")),
            "GT › March 2000"
        );
        assert!((ratio(3, 6) - 0.5).abs() < f32::EPSILON);
        assert!((ratio(9, 0) - 1.0).abs() < f32::EPSILON);
    }
}
