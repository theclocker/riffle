//! The app mark and lettering at the top of the sidebar, drawn by
//! [`riffle_brand`] at exact device pixels.

use gpui::{
    App, IntoElement, ParentElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::h_flex;
use riffle_brand::{Artwork, artwork};

/// The app mark, and the lettering unless the sidebar is a rail.
pub(super) fn brand(rail: bool, window: &mut Window, cx: &mut App) -> impl IntoElement {
    h_flex()
        .h(px(40.0))
        .px(px(12.0))
        .mb_2()
        .gap(px(6.0))
        .items_center()
        .child(artwork(Artwork::Mark, 32.0, window, cx))
        .when(!rail, |row| {
            row.child(
                div()
                    .mt(px(2.0))
                    .child(artwork(Artwork::Lettering, 24.0, window, cx)),
            )
        })
}
