//! Overlays drawn above the shell. They never create history entries:
//! Esc (or Back) closes them first.

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::button::Button;
use gpui_component::{h_flex, v_flex};
use gpui_kit_assets::IconName;

use super::home::page_at;
use super::widgets::{PAGE_ASPECT, caption, paper, serif_title};
use crate::actions::shortcut_reference;
use crate::theme::metrics;
use crate::thumbs::ThumbKey;
use crate::workspace::Workspace;

impl Workspace {
    pub(super) fn render_overlays(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut overlays = Vec::new();
        if self.quick_look
            && let Some(overlay) = self.render_quick_look(window, cx)
        {
            overlays.push(overlay);
        }
        if self.shortcuts_open {
            overlays.push(self.render_shortcuts(cx));
        }
        if let Some(tour) = self.render_tour(window, cx) {
            overlays.push(tour);
        }
        if let Some(dialog) = self.render_update_dialog(cx) {
            overlays.push(dialog);
        }
        if let Some(dialog) = self.render_print_dialog(cx) {
            overlays.push(dialog);
        }
        overlays
    }

    fn render_quick_look(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let palette = *self.palette();
        let document = self.selected_document()?;
        let height = (crate::workspace::pixels(window.viewport_size().height) - 160.0).max(200.0);
        let thumb = self.thumbs.get(&ThumbKey::new(
            page_at(&document, 0),
            height,
            window.scale_factor(),
        ));
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        let target = document.clone();
        Some(
            backdrop("quick-look", cx)
                .child(
                    v_flex()
                        .id("quick-look-card")
                        .items_center()
                        .gap_3()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_document(&target, window, cx);
                        }))
                        .child(paper(
                            &thumb,
                            px(height * PAGE_ASPECT),
                            px(height),
                            &palette,
                        ))
                        .child(
                            div()
                                .text_color(gpui::white())
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(document.title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(gpui::white().opacity(0.7))
                                .child("Click or press Enter to open · Space or Esc to close"),
                        ),
                )
                .into_any_element(),
        )
    }

    fn render_shortcuts(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = *self.palette();
        let mut rows = v_flex().gap_0p5();
        for (keys, description) in shortcut_reference() {
            rows = rows.child(
                h_flex()
                    .justify_between()
                    .gap_6()
                    .py_1()
                    .border_b_1()
                    .border_color(palette.hairline)
                    .text_sm()
                    .child(div().text_color(palette.text_muted).child(description))
                    .child(
                        div()
                            .px_2()
                            .rounded(px(4.0))
                            .bg(palette.chrome)
                            .border_1()
                            .border_color(palette.hairline)
                            .font_family(crate::theme::fonts::MONO)
                            .text_xs()
                            .child(keys),
                    ),
            );
        }
        backdrop("shortcuts", cx)
            .child(
                v_flex()
                    .id("shortcuts-card")
                    .w(px(560.0))
                    .max_h(px(640.0))
                    .overflow_y_scroll()
                    .p_6()
                    .gap_3()
                    .rounded(metrics::CARD_RADIUS)
                    .bg(palette.raised)
                    .border_1()
                    .border_color(palette.hairline)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .child(serif_title("Keyboard shortcuts", px(28.0), &palette))
                    .child(caption(
                        "Every command is also in the top bar or the ⋯ menu.",
                        &palette,
                    ))
                    .child(rows),
            )
            .into_any_element()
    }
}

/// A dimmed full-window layer; clicking outside the content closes it.
fn backdrop(id: &'static str, cx: &mut Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    let close = Button::new("overlay-close")
        .icon(IconName::X)
        .label("Close")
        .on_click(cx.listener(|this, _, _, cx| {
            this.dismiss_overlay(cx);
        }));
    div()
        .id(id)
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::black().opacity(0.62))
        .on_click(cx.listener(|this, _, _, cx| {
            this.dismiss_overlay(cx);
        }))
        .child(div().absolute().top(px(20.0)).right(px(24.0)).child(close))
}
