//! Search results: best matches first, each with its page, title and where
//! it lives.

use gpui::{
    ClickEvent, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::menu::ContextMenuExt as _;
use gpui_component::spinner::Spinner;
use gpui_component::{h_flex, v_flex};
use gpui_kit_assets::IconName;
use riffle_library::Route;

use super::home::page_at;
use super::widgets::{PAGE_ASPECT, caption, empty_state, paper, serif_title};
use crate::theme::metrics;
use crate::thumbs::ThumbKey;
use crate::workspace::{Workspace, display_name};

const RESULT_THUMB: f32 = 76.0;

impl Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one screen"
    )]
    pub(super) fn render_search(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let palette = *self.palette();
        let Route::Search { query } = self.history.route().clone() else {
            return div().into_any_element();
        };
        if self.search_results.is_empty() {
            if self.searching {
                return div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Spinner::new())
                    .into_any_element();
            }
            let hint = if self.settings.libraries.is_empty() {
                "Add a tab folder first; search looks through every library."
            } else {
                "Try fewer letters — search matches titles and folder names, in order, with gaps allowed."
            };
            return empty_state(
                IconName::Search,
                &format!("Nothing matches “{query}”"),
                hint,
                Vec::new(),
                &palette,
            )
            .into_any_element();
        }
        let selected = self.selected_path().map(std::path::Path::to_path_buf);
        let scale = window.scale_factor();
        let mut list = v_flex().gap_1();
        let hits = self.search_results.clone();
        for (index, hit) in hits.iter().enumerate() {
            let document = hit.document.clone();
            let is_selected = selected.as_deref() == Some(document.path());
            let thumb = self
                .thumbs
                .get(&ThumbKey::new(page_at(&document, 0), RESULT_THUMB, scale));
            let mut context: Vec<String> =
                hit.folder.ancestors().take(3).map(display_name).collect();
            context.reverse();
            let context = context.join(" › ");
            let pages = document.known_page_count().map_or_else(
                || document.kind.label().to_owned(),
                |count| super::shell::plural(count, "page"),
            );
            let path = document.path().to_path_buf();
            let menu_path = document.path().to_path_buf();
            let right_click_path = menu_path.clone();
            let favorite = self.settings.is_favorite(&menu_path);
            let workspace = cx.entity().downgrade();
            list = list.child(
                h_flex()
                    .id(("hit", index))
                    .p_2()
                    .gap_4()
                    .items_center()
                    .rounded(metrics::CARD_RADIUS)
                    .cursor_pointer()
                    .when(is_selected, |row| row.bg(palette.accent_wash))
                    .hover(|row| row.bg(palette.hover))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        if event.click_count() >= 2 {
                            this.activate(&path, window, cx);
                        } else {
                            this.select(&path, cx);
                        }
                    }))
                    .child(paper(
                        &thumb,
                        px(RESULT_THUMB * PAGE_ASPECT),
                        px(RESULT_THUMB),
                        &palette,
                    ))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(document.title.clone()),
                            )
                            .child(caption(context, &palette).truncate())
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(palette.text_faint)
                                    .child(format!("{pages} · {}", document.kind.label())),
                            ),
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
        div()
            .id("search-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(
                v_flex()
                    .px(metrics::GUTTER)
                    .py(px(26.0))
                    .gap_4()
                    .child(
                        v_flex()
                            .gap_1()
                            .child(serif_title(format!("“{query}”"), px(32.0), &palette))
                            .child(caption(
                                super::shell::plural(hits.len(), "result"),
                                &palette,
                            )),
                    )
                    .child(list),
            )
            .into_any_element()
    }
}
