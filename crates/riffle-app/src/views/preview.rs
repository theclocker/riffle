//! The preview panel: a large view of the selection and its details, laid
//! out like a museum object label (title, context, then facts).

use crate::workspace::IfAlive as _;
use gpui_component::{Selectable as _, Sizable as _};
use std::path::Path;
use std::time::SystemTime;

use gpui::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{h_flex, v_flex};
use gpui_kit_assets::IconName;
use riffle_library::{Document, PageRef, Route};

use super::home::page_at;
use super::widgets::{PAGE_ASPECT, caption, kicker, label_row, paper, serif_title};
use crate::theme::metrics;
use crate::thumbs::ThumbKey;
use crate::workspace::{Workspace, display_name, human_size, pixels};

impl Workspace {
    pub(super) fn render_preview_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let panel = v_flex()
            .id("preview-panel")
            .w(metrics::PREVIEW_PANEL)
            .flex_shrink_0()
            .h_full()
            .overflow_y_scroll()
            .bg(palette.chrome)
            .border_l_1()
            .border_color(palette.hairline)
            .p_5()
            .gap_4();
        let Some(path) = self.selected_path().map(Path::to_path_buf) else {
            return panel.child(caption("Select a tab to see it here.", &palette));
        };
        if path.is_dir() {
            return panel.child(self.folder_details(&path, window, cx));
        }
        let Some(document) = self.selected_document() else {
            return panel.child(caption("Select a tab to see it here.", &palette));
        };
        panel.child(self.document_details(&document, window, cx))
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one panel"
    )]
    fn document_details(
        &mut self,
        document: &Document,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let width = metrics::PREVIEW_PANEL - px(40.0);
        let height = width / PAGE_ASPECT;
        let page = page_at(document, 0);
        let thumb = self.thumbs.get(&ThumbKey::new(
            page.clone(),
            pixels(height),
            window.scale_factor(),
        ));
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        let size = self.page_size(&page, cx);
        let favorite = self.settings.is_favorite(document.path());
        let pages = document
            .known_page_count()
            .map_or_else(|| "—".to_owned(), |count| count.to_string());
        let rotation = self.settings.rotation(document.path());
        let folder = document.path().parent().map_or_default(display_name);

        let open_target = document.clone();
        let favorite_target = document.path().to_path_buf();
        let reveal_target = document.path().to_path_buf();
        v_flex()
            .gap_4()
            .child(kicker("Page preview", &palette))
            .child(
                div()
                    .id("preview-page")
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_document(&open_target, window, cx);
                    }))
                    .child(paper(&thumb, width, height, &palette)),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(serif_title(document.title.clone(), px(26.0), &palette))
                    .child(caption(folder, &palette)),
            )
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("preview-open")
                            .primary()
                            .flex_1()
                            .label("Open")
                            .on_click(cx.listener({
                                let document = document.clone();
                                move |this, _, window, cx| this.open_document(&document, window, cx)
                            })),
                    )
                    .child(
                        Button::new("preview-print")
                            .outline()
                            .flex_1()
                            .label("Print")
                            .icon(IconName::Printer)
                            .loading(self.printing)
                            .on_click(cx.listener(|this, _, window, cx| this.print(window, cx))),
                    ),
            )
            .child(
                v_flex()
                    .child(label_row("Format", document.kind.label(), &palette))
                    .child(label_row("Pages", pages, &palette))
                    .child(label_row("Resolution", "200 × 200 dpi", &palette))
                    .child(label_row(
                        "Size",
                        size.map_or_else(|| "…".to_owned(), |(w, h)| format!("{w} × {h} px")),
                        &palette,
                    ))
                    .child(label_row("File size", human_size(document.size), &palette))
                    .child(label_row(
                        "Modified",
                        modified_label(document.modified),
                        &palette,
                    ))
                    .when(rotation != 0, |rows| {
                        rows.child(label_row(
                            "Rotation",
                            format!("{}°", u16::from(rotation) * 90),
                            &palette,
                        ))
                    }),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Button::new("preview-favorite")
                            .ghost()
                            .small()
                            .icon(IconName::Star)
                            .selected(favorite)
                            .label(if favorite {
                                "Favorite"
                            } else {
                                "Add to Favorites"
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.toggle_favorite(&favorite_target, window, cx);
                            })),
                    )
                    .child(
                        Button::new("preview-quick-look")
                            .ghost()
                            .small()
                            .icon(IconName::Eye)
                            .label("Quick look")
                            .on_click(cx.listener(|this, _, _, cx| this.show_quick_look(cx))),
                    )
                    .child(
                        Button::new("preview-reveal")
                            .ghost()
                            .small()
                            .icon(IconName::FolderOpen)
                            .label("Show in folder")
                            .on_click(
                                cx.listener(move |_, _, _, cx| cx.reveal_path(&reveal_target)),
                            ),
                    ),
            )
    }

    fn folder_details(
        &mut self,
        folder: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let pinned = self.settings.is_pinned(folder);
        let card = self.folder_card("preview-folder-card", folder, window, cx);
        let open_target = folder.to_path_buf();
        let pin_target = folder.to_path_buf();
        v_flex()
            .gap_4()
            .child(kicker("Folder", &palette))
            .child(card)
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Button::new("folder-open")
                            .primary()
                            .flex_1()
                            .label("Open")
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.navigate(
                                    Route::Folder {
                                        path: open_target.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            })),
                    )
                    .child(
                        Button::new("folder-pin")
                            .outline()
                            .flex_1()
                            .icon(if pinned {
                                IconName::PinOff
                            } else {
                                IconName::Pin
                            })
                            .label(if pinned { "Unpin" } else { "Pin" })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.toggle_pinned(&pin_target, cx);
                            })),
                    ),
            )
    }

    /// The native pixel size of a page, decoded once in the background.
    fn page_size(&mut self, page: &PageRef, cx: &mut Context<Self>) -> Option<(u32, u32)> {
        match self.page_sizes.get(page) {
            Some(&(0, 0)) => return None,
            Some(&size) => return Some(size),
            None => {}
        }
        self.page_sizes.insert(page.clone(), (0, 0));
        let target = page.clone();
        let work = cx.background_executor().spawn(async move {
            riffle_library::document::decode_page(&target)
                .ok()
                .map(|decoded| (decoded.bitmap.width(), decoded.bitmap.height()))
        });
        let key = page.clone();
        cx.spawn(async move |this, cx| {
            let size = work.await;
            this.update(cx, |this, cx| {
                if let Some(size) = size {
                    this.page_sizes.insert(key, size);
                }
                cx.notify();
            })
            .if_alive();
        })
        .detach();
        None
    }
}

/// A short, locale-neutral modification date.
fn modified_label(modified: Option<SystemTime>) -> String {
    let Some(modified) = modified else {
        return "—".to_owned();
    };
    let Ok(elapsed) = SystemTime::now().duration_since(modified) else {
        return "Just now".to_owned();
    };
    let days = elapsed.as_secs() / 86_400;
    match days {
        0 => "Today".to_owned(),
        1 => "Yesterday".to_owned(),
        2..=30 => format!("{days} days ago"),
        31..=364 => format!("{} months ago", days / 30),
        _ => format!("{} years ago", days / 365),
    }
}

#[cfg(test)]
mod tests {
    use super::modified_label;
    use std::time::{Duration, SystemTime};

    #[test]
    fn relative_dates() {
        let now = SystemTime::now();
        assert_eq!(modified_label(None), "—");
        assert_eq!(modified_label(Some(now)), "Today");
        assert_eq!(
            modified_label(now.checked_sub(Duration::from_hours(3 * 24))),
            "3 days ago"
        );
        assert_eq!(
            modified_label(now.checked_sub(Duration::from_hours(800 * 24))),
            "2 years ago"
        );
    }
}
