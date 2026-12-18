//! Small building blocks shared by every screen.

use gpui::{
    AnyElement, BoxShadow, Div, FontWeight, IntoElement, ObjectFit, ParentElement as _, Pixels,
    SharedString, Styled as _, StyledImage as _, div, img, point, px,
};
use gpui_component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit_assets::IconName;

use crate::theme::{Palette, fonts, metrics};
use crate::thumbs::Thumb;

/// Typical A4 portrait ratio of the scans (width / height), used to size
/// placeholders before a page's real size is known.
pub(crate) const PAGE_ASPECT: f32 = 1688.0 / 2330.0;

/// Small uppercase section label ("PINNED", "LIBRARIES").
pub(crate) fn kicker(text: &str, palette: &Palette) -> Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(palette.text_faint)
        .child(SharedString::from(text.to_uppercase()))
}

/// A screen heading: Figtree `ExtraBold`, set tight.
pub(crate) fn serif_title(text: impl Into<SharedString>, size: Pixels, palette: &Palette) -> Div {
    div()
        .font_family(fonts::HEADING)
        .font_weight(FontWeight::EXTRA_BOLD)
        .text_size(size)
        .line_height(size * 1.12)
        .text_color(palette.text)
        .child(text.into())
}

/// The muted caption under a title ("7 documents · 7 pages").
pub(crate) fn caption(text: impl Into<SharedString>, palette: &Palette) -> Div {
    div()
        .text_sm()
        .text_color(palette.text_muted)
        .child(text.into())
}

/// A sheet of paper showing `thumb`, sized `width` x `height`, with the
/// paper edge and soft shadow that let white scans sit on any surround.
pub(crate) fn paper(thumb: &Thumb, width: Pixels, height: Pixels, palette: &Palette) -> Div {
    let sheet = div()
        .w(width)
        .h(height)
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(metrics::PAPER_RADIUS)
        .bg(gpui::white())
        .border_1()
        .border_color(palette.paper_edge)
        .shadow(vec![BoxShadow {
            color: palette.paper_shadow,
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(10.0),
            spread_radius: px(-2.0),
            inset: false,
        }]);
    match thumb {
        Thumb::Ready(image) => sheet.child(
            img(std::sync::Arc::clone(image))
                .size_full()
                .object_fit(ObjectFit::Contain),
        ),
        Thumb::Loading => sheet.child(skeleton_lines(palette)),
        Thumb::Failed => sheet.child(
            v_flex()
                .items_center()
                .gap_1()
                .text_xs()
                .text_color(palette.text_muted)
                .child(Icon::new(IconName::ImageOff).text_color(palette.text_faint))
                .child("Unreadable page"),
        ),
    }
}

/// Faint staff-like lines shown while a page is loading.
fn skeleton_lines(palette: &Palette) -> Div {
    let line = |width: f32| div().h(px(2.0)).w(gpui::relative(width)).bg(palette.hover);
    v_flex()
        .size_full()
        .p(px(14.0))
        .gap(px(9.0))
        .child(line(0.5))
        .child(line(0.9))
        .child(line(0.9))
        .child(line(0.9))
        .child(line(0.7))
        .child(line(0.9))
        .child(line(0.85))
}

/// Wraps `content` in the selection outline (2 px accent, offset outside
/// the paper) or an invisible spacer of the same size.
pub(crate) fn selectable(content: impl IntoElement, selected: bool, palette: &Palette) -> Div {
    div()
        .p(px(3.0))
        .rounded(px(6.0))
        .border_2()
        .border_color(if selected {
            palette.accent
        } else {
            gpui::transparent_black()
        })
        .child(content)
}

/// A centred empty state with an icon, a title, a sentence and actions.
pub(crate) fn empty_state(
    icon: IconName,
    title: &str,
    body: &str,
    actions: Vec<AnyElement>,
    palette: &Palette,
) -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_3()
        .p(metrics::GUTTER)
        .child(
            Icon::new(icon)
                .with_size(px(40.0))
                .text_color(palette.text_faint),
        )
        .child(serif_title(title.to_owned(), px(26.0), palette))
        .child(
            div()
                .max_w(px(440.0))
                .text_center()
                .text_color(palette.text_muted)
                .child(body.to_owned()),
        )
        .child(h_flex().gap_2().pt_2().children(actions))
}

/// A row of label/value metadata in the museum-label style.
pub(crate) fn label_row(label: &str, value: impl Into<SharedString>, palette: &Palette) -> Div {
    h_flex()
        .justify_between()
        .gap_3()
        .py(px(7.0))
        .border_b_1()
        .border_color(palette.hairline)
        .text_sm()
        .child(div().text_color(palette.text_muted).child(label.to_owned()))
        .child(
            div()
                .text_color(palette.text)
                .text_right()
                .child(value.into()),
        )
}

/// A fanned stack of up to three page previews, used on folder cards.
pub(crate) fn fanned_pages(thumbs: &[Thumb], height: Pixels, palette: &Palette) -> Div {
    let width = height * PAGE_ASPECT;
    let mut stack = div().relative().w(width * 1.5).h(height + px(8.0));
    let offsets = [(0.0, 8.0), (0.25, 4.0), (0.5, 0.0)];
    let count = thumbs.len().min(3);
    for (thumb, (x, y)) in thumbs
        .iter()
        .take(3)
        .zip(offsets.iter().skip(3_usize.saturating_sub(count)))
    {
        stack = stack.child(
            div()
                .absolute()
                .left(width * *x)
                .top(px(*y))
                .child(paper(thumb, width, height, palette)),
        );
    }
    if thumbs.is_empty() {
        stack = stack.child(
            div()
                .absolute()
                .left(width * 0.25)
                .top(px(4.0))
                .w(width)
                .h(height)
                .rounded(metrics::PAPER_RADIUS)
                .border_1()
                .border_dashed()
                .border_color(palette.control_border)
                .flex()
                .items_center()
                .justify_center()
                .child(Icon::new(IconName::Folder).text_color(palette.text_faint)),
        );
    }
    stack
}
