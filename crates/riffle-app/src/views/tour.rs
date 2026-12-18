//! Draws the first-run tour (see [`crate::tour`]) and the highlight rings it
//! puts around real controls.
//!
//! The welcome and closing cards sit centred over a dimmed window. The guided
//! steps float in a corner and leave the app fully usable, so the user can
//! click the highlighted control instead of reading about it.

use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::{Icon, Sizable as _, h_flex, v_flex};
use gpui_kit_assets::IconName;

use crate::theme::{Palette, metrics};
use crate::tour::{TourEvent, TourStep, TourTarget};
use crate::workspace::Workspace;
use riffle_brand::{Artwork, artwork};

/// Width of the tour cards.
const CARD_WIDTH: f32 = 380.0;

/// What a step says.
struct StepCopy {
    icon: IconName,
    title: &'static str,
    body: &'static str,
    /// Extra line shown under the body, if any.
    hint: Option<&'static str>,
}

impl Workspace {
    // ----- State ---------------------------------------------------------

    /// Opens the tour at its welcome card.
    pub(crate) fn start_tour(&mut self, cx: &mut Context<Self>) {
        self.tour = Some(TourStep::Welcome);
        cx.notify();
    }

    /// Moves to `step`.
    pub(crate) fn set_tour_step(&mut self, step: TourStep, cx: &mut Context<Self>) {
        self.tour = Some(step);
        cx.notify();
    }

    /// Closes the tour and remembers that it has been seen.
    pub(crate) fn end_tour(&mut self, cx: &mut Context<Self>) {
        self.tour = None;
        if !self.settings.tour_seen {
            self.settings.tour_seen = true;
            self.save_settings();
        }
        cx.notify();
    }

    /// Lets something the user did complete the current step.
    pub(crate) fn tour_event(&mut self, event: TourEvent, cx: &mut Context<Self>) {
        if let Some(next) = self.tour.and_then(|step| step.after(event)) {
            self.set_tour_step(next, cx);
        }
    }

    /// Whether the tour is pointing at `target` right now.
    pub(crate) fn tour_highlights(&self, target: TourTarget) -> bool {
        self.tour
            .is_some_and(|step| step.targets().contains(&target))
    }

    // ----- Drawing -------------------------------------------------------

    /// The tour layer, if the tour is open.
    pub(super) fn render_tour(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let step = self.tour?;
        let palette = *self.palette();
        Some(if step.is_modal() {
            div()
                .id("tour-backdrop")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.45))
                .occlude()
                .child(self.modal_card(step, &palette, window, cx))
                .into_any_element()
        } else {
            let card = self.step_card(step, &palette, cx);
            let placed = div().absolute().bottom(px(48.0));
            match step {
                // Next to the sidebar, where the highlighted button is.
                TourStep::AddFolder | TourStep::Browse => placed.left(metrics::SIDEBAR + px(24.0)),
                _ => placed.right(px(24.0)),
            }
            .child(card)
            .into_any_element()
        })
    }

    /// The centred welcome or closing card.
    fn modal_card(
        &self,
        step: TourStep,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let finish = step == TourStep::Finish;
        let copy = copy_for(step, !self.settings.libraries.is_empty());
        let primary = if finish {
            Button::new("tour-done")
                .primary()
                .label("Start using Riffle")
                .on_click(cx.listener(|this, _, _, cx| this.end_tour(cx)))
        } else {
            Button::new("tour-start")
                .primary()
                .label("Show me around")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_tour_step(TourStep::AddFolder, cx);
                }))
        };
        let secondary = if finish {
            Button::new("tour-back")
                .ghost()
                .label("Back")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_tour_step(TourStep::Read, cx);
                }))
        } else {
            Button::new("tour-skip")
                .ghost()
                .label("Skip the tour")
                .on_click(cx.listener(|this, _, _, cx| this.end_tour(cx)))
        };
        v_flex()
            .id("tour-modal")
            .w(px(440.0))
            .p_8()
            .gap_4()
            .items_center()
            .rounded(px(16.0))
            .bg(palette.raised)
            .border_1()
            .border_color(palette.hairline)
            .shadow_lg()
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(if finish {
                icon_badge(copy.icon, palette, 56.0).into_any_element()
            } else {
                artwork(Artwork::Lockup, 52.0, window, cx).into_any_element()
            })
            .child(
                div()
                    .text_size(px(24.0))
                    .font_weight(FontWeight::BOLD)
                    .text_center()
                    .child(copy.title),
            )
            .child(
                div()
                    .text_color(palette.text_muted)
                    .text_center()
                    .child(copy.body),
            )
            .children(copy.hint.map(|hint| {
                div()
                    .text_sm()
                    .text_color(palette.text_faint)
                    .text_center()
                    .child(hint)
            }))
            .child(h_flex().mt_2().gap_2().child(secondary).child(primary))
    }

    /// The floating card for a guided step.
    fn step_card(&self, step: TourStep, palette: &Palette, cx: &mut Context<Self>) -> Div {
        let copy = copy_for(step, !self.settings.libraries.is_empty());
        let (position, total) = step.progress().unwrap_or((1, 1));
        let buttons = step_buttons(step, cx);
        v_flex()
            .w(px(CARD_WIDTH))
            .p_5()
            .gap_3()
            .rounded(px(14.0))
            .bg(palette.raised)
            .border_1()
            .border_color(palette.hairline)
            .shadow_lg()
            .occlude()
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(progress_dots(position, total, palette))
                    .child(
                        div()
                            .id("tour-skip-small")
                            .text_sm()
                            .text_color(palette.text_muted)
                            .cursor_pointer()
                            .hover(|link| link.text_color(palette.accent))
                            .child("Skip tour")
                            .on_click(cx.listener(|this, _, _, cx| this.end_tour(cx))),
                    ),
            )
            .child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(icon_badge(copy.icon, palette, 36.0))
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(FontWeight::BOLD)
                            .child(copy.title),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(palette.text_muted)
                    .child(copy.body),
            )
            .children(copy.hint.map(|hint| {
                h_flex()
                    .gap_2()
                    .items_center()
                    .text_sm()
                    .text_color(palette.accent)
                    .child(Icon::new(IconName::Sparkles).small())
                    .child(hint)
            }))
            .child(h_flex().justify_end().child(buttons))
    }
}

/// Back, the step's own action and Next.
fn step_buttons(step: TourStep, cx: &mut Context<Workspace>) -> Div {
    let mut buttons = h_flex().gap_2().items_center();
    if let Some(previous) = step.previous() {
        buttons = buttons.child(
            Button::new("tour-previous")
                .ghost()
                .small()
                .label("Back")
                .on_click(cx.listener(move |this, _, _, cx| this.set_tour_step(previous, cx))),
        );
    }
    if step == TourStep::AddFolder {
        buttons = buttons.child(
            Button::new("tour-add-folder")
                .outline()
                .small()
                .icon(IconName::FolderPlus)
                .label("Choose a folder…")
                .on_click(cx.listener(|this, _, window, cx| this.add_library(window, cx))),
        );
    }
    if let Some(next) = step.next() {
        buttons = buttons.child(
            Button::new("tour-next")
                .primary()
                .small()
                .label("Next")
                .on_click(cx.listener(move |this, _, _, cx| this.set_tour_step(next, cx))),
        );
    }
    buttons
}

/// Wraps `content` in a ring that lights up while the tour points at it.
/// The ring is always there (transparent when off) so nothing shifts.
pub(crate) fn spotlight(content: impl IntoElement, on: bool, palette: &Palette) -> Div {
    div()
        .rounded(px(9.0))
        .border_2()
        .border_color(gpui::transparent_black())
        .when(on, |ring| {
            ring.border_color(palette.accent)
                .bg(palette.accent_wash)
                .shadow_md()
        })
        .child(content)
}

/// "● ● ○ ○" with the current step filled.
fn progress_dots(position: usize, total: usize, palette: &Palette) -> impl IntoElement {
    h_flex()
        .gap_1p5()
        .items_center()
        .children((1..=total).map(|index| {
            let current = index == position;
            div()
                .h(px(8.0))
                .w(if current { px(22.0) } else { px(8.0) })
                .rounded_full()
                .bg(if index <= position {
                    palette.accent
                } else {
                    palette.hairline
                })
        }))
        .child(
            div()
                .ml_2()
                .text_xs()
                .text_color(palette.text_faint)
                .child(format!("{position} of {total}")),
        )
}

/// An icon on a tinted circle.
fn icon_badge(icon: IconName, palette: &Palette, size: f32) -> impl IntoElement {
    div()
        .size(px(size))
        .flex_shrink_0()
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(palette.accent_wash)
        .child(
            Icon::new(icon)
                .size(px(size * 0.5))
                .text_color(palette.accent),
        )
}

/// The words for each step. `has_libraries` softens the folder step for
/// people who already added one.
const fn copy_for(step: TourStep, has_libraries: bool) -> StepCopy {
    match step {
        TourStep::Welcome => StepCopy {
            icon: IconName::Guitar,
            title: "Welcome to Riffle",
            body: "Riffle keeps your scanned guitar tabs in one place: browse your folders, \
                   preview pages, read and print them.",
            hint: Some("A four-step tour takes about a minute."),
        },
        TourStep::AddFolder => StepCopy {
            icon: IconName::FolderPlus,
            title: "Add your tab folders",
            body: if has_libraries {
                "Your libraries are listed in the sidebar. Add another folder any time with the \
                 highlighted button."
            } else {
                "Pick the folder where your tab files live. It appears in the sidebar, and you \
                 can add more folders any time with the highlighted button."
            },
            hint: Some("Try it now, or press Next."),
        },
        TourStep::Browse => StepCopy {
            icon: IconName::LayoutGrid,
            title: "Browse and preview",
            body: "Click a folder to open it. Click a tab once to preview it on the right, and \
                   double-click it to read. Right-click anything for more options.",
            hint: Some("Open any tab to continue."),
        },
        TourStep::Read => StepCopy {
            icon: IconName::BookOpen,
            title: "Read, zoom and print",
            body: "Turn pages with the arrows beside the page number. Zoom, rotate and print \
                   from the top bar. The Back arrow at the top left always takes you one step \
                   back.",
            hint: None,
        },
        TourStep::Finish => StepCopy {
            icon: IconName::Check,
            title: "You're all set",
            body: "Use the search box to find any tab by name. You can replay this tour from \
                   Settings whenever you like.",
            hint: None,
        },
    }
}
