//! Recent and Favorites: the two remembered collections.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    ClickEvent, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::menu::ContextMenuExt as _;
use gpui_component::{h_flex, v_flex};
use gpui_kit_assets::IconName;

use super::home::page_at;
use super::widgets::{PAGE_ASPECT, caption, empty_state, kicker, paper, serif_title};
use crate::theme::metrics;
use crate::thumbs::ThumbKey;
use crate::workspace::{Workspace, display_name};

const ROW_THUMB: f32 = 64.0;

/// Recents are grouped by how long ago they were opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Period {
    Today,
    ThisWeek,
    Earlier,
}

impl Period {
    const fn of(opened_at: u64, now: u64) -> Self {
        match now.saturating_sub(opened_at) / 86_400 {
            0 => Self::Today,
            1..=6 => Self::ThisWeek,
            _ => Self::Earlier,
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::Today => "Today",
            Self::ThisWeek => "This week",
            Self::Earlier => "Earlier",
        }
    }
}

impl Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one screen"
    )]
    pub(super) fn render_recent(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let palette = *self.palette();
        let recents = self.settings.recents.clone();
        if recents.is_empty() {
            return empty_state(
                IconName::Clock,
                "Nothing opened yet",
                "Tabs you read appear here, with the page you stopped on.",
                Vec::new(),
                &palette,
            )
            .into_any_element();
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());
        let scale = window.scale_factor();
        let mut body = v_flex().gap_2();
        let mut current_period = None;
        for (index, recent) in recents.iter().enumerate() {
            let period = Period::of(recent.opened_at, now);
            if current_period != Some(period) {
                current_period = Some(period);
                body = body.child(div().pt_4().pb_1().child(kicker(period.label(), &palette)));
            }
            let Some(document) = self.resolved_document(&recent.path, cx) else {
                continue;
            };
            let thumb = self.thumbs.get(&ThumbKey::new(
                page_at(&document, recent.page),
                ROW_THUMB,
                scale,
            ));
            let target = document.clone();
            let folder = document.path().parent().map_or_default(display_name);
            let menu_path = document.path().to_path_buf();
            let right_click_path = menu_path.clone();
            let favorite = self.settings.is_favorite(&menu_path);
            let workspace = cx.entity().downgrade();
            body = body.child(
                h_flex()
                    .id(("recent", index))
                    .p_2()
                    .gap_4()
                    .items_center()
                    .rounded(metrics::CARD_RADIUS)
                    .cursor_pointer()
                    .hover(|row| row.bg(palette.hover))
                    .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        this.open_document(&target, window, cx);
                    }))
                    .child(paper(
                        &thumb,
                        px(ROW_THUMB * PAGE_ASPECT),
                        px(ROW_THUMB),
                        &palette,
                    ))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(document.title),
                            )
                            .child(caption(folder, &palette)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(palette.text_muted)
                            .child(format!(
                                "Page {} of {}",
                                recent.page.saturating_add(1),
                                recent.page_count.max(1)
                            )),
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
        scroll_page("recent-scroll", "Recent", body, &palette)
    }

    pub(super) fn render_favorites(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let palette = *self.palette();
        let favorites = self.settings.favorites.clone();
        if favorites.is_empty() {
            return empty_state(
                IconName::Star,
                "No favorites yet",
                "Star a tab from its preview panel, or press Ctrl+D while reading, to keep it one click away.",
                Vec::new(),
                &palette,
            )
            .into_any_element();
        }
        let thumb_height = crate::workspace::as_f32(self.settings.thumbnail_size);
        let scale = window.scale_factor();
        let selected = self.selected_path().map(std::path::Path::to_path_buf);
        let mut grid = h_flex().flex_wrap().gap(px(24.0));
        for (index, path) in favorites.iter().enumerate() {
            let Some(document) = self.resolved_document(path, cx) else {
                continue;
            };
            let thumb = self
                .thumbs
                .get(&ThumbKey::new(page_at(&document, 0), thumb_height, scale));
            let is_selected = selected.as_deref() == Some(document.path());
            grid = grid.child(self.document_tile(
                index,
                &document,
                &thumb,
                thumb_height,
                is_selected,
                &palette,
                cx,
            ));
        }
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        scroll_page("favorites-scroll", "Favorites", grid, &palette)
    }
}

fn scroll_page(
    id: &'static str,
    title: &'static str,
    body: impl IntoElement,
    palette: &crate::theme::Palette,
) -> gpui::AnyElement {
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .child(
            v_flex()
                .px(metrics::GUTTER)
                .py(px(26.0))
                .gap_2()
                .child(div().pb_2().child(serif_title(title, px(36.0), palette)))
                .child(body),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::Period;

    #[test]
    fn periods() {
        let now = 100_000_000;
        assert_eq!(Period::of(now, now), Period::Today);
        assert_eq!(Period::of(now - 3 * 86_400, now), Period::ThisWeek);
        assert_eq!(Period::of(now - 30 * 86_400, now), Period::Earlier);
    }
}
