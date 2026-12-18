//! Settings: appearance, reading, libraries, storage and about.

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::switch::Switch;
use gpui_component::{Icon, h_flex, v_flex};
use gpui_component::{Selectable as _, Sizable as _};
use gpui_kit_assets::IconName;
use riffle_library::Preparation;
use riffle_library::settings::{FitMode, Surround};

use super::widgets::{caption, kicker, serif_title};
use crate::theme::{Palette, metrics};
use crate::workspace::{Workspace, human_size};

impl Workspace {
    pub(super) fn render_settings(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = *self.palette();
        div()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(
                v_flex()
                    .max_w(px(760.0))
                    .px(metrics::GUTTER)
                    .py(px(26.0))
                    .gap(px(28.0))
                    .child(serif_title("Settings", px(36.0), &palette))
                    .child(self.reading_section(&palette, cx))
                    .child(self.libraries_section(&palette, cx))
                    .child(self.storage_section(&palette, cx))
                    .child(self.updates_section(&palette, cx))
                    .child(help_section(&palette, cx))
                    .child(about_section(&palette)),
            )
            .into_any_element()
    }

    /// The two scan cleanup switches.
    fn cleanup_rows(&self, palette: &Palette, cx: &mut Context<Self>) -> Vec<AnyElement> {
        vec![
            setting_row(
                "Crop scanner borders",
                "Trim black scanner borders, lid shadows and slivers of the neighbouring page. Your files are never changed.",
                Switch::new("crop-switch")
                    .checked(self.settings.crop_pages)
                    .on_click(cx.listener(|this, checked: &bool, window, cx| {
                        let preparation = Preparation {
                            crop: *checked,
                            ..this.settings.preparation()
                        };
                        this.set_preparation(preparation, window, cx);
                    }))
                    .into_any_element(),
                palette,
            ),
            setting_row(
                "Fix upside-down pages",
                "Turn pages that were scanned upside down the right way up.",
                Switch::new("upright-switch")
                    .checked(self.settings.fix_orientation)
                    .on_click(cx.listener(|this, checked: &bool, window, cx| {
                        let preparation = Preparation {
                            upright: *checked,
                            ..this.settings.preparation()
                        };
                        this.set_preparation(preparation, window, cx);
                    }))
                    .into_any_element(),
                palette,
            ),
        ]
    }

    fn reading_section(&self, palette: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = self.cleanup_rows(palette, cx);
        let surround = self.settings.surround;
        let fit = self.settings.fit;
        let surround_option = |id: &'static str, label: &'static str, value: Surround| {
            Button::new(id)
                .label(label)
                .small()
                .selected(surround == value)
                .when_selected_primary(surround == value)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.settings.surround = value;
                    this.save_settings();
                    cx.notify();
                }))
        };
        let fit_option = |id: &'static str, label: &'static str, value: FitMode| {
            Button::new(id)
                .label(label)
                .small()
                .selected(fit == value)
                .when_selected_primary(fit == value)
                .on_click(cx.listener(move |this, _, _, cx| this.set_fit(value, cx)))
        };
        rows.extend([
            setting_row(
                "Background",
                "The neutral surround behind pages in the reader. Studio and Ink suit night practice with inverted pages.",
                h_flex()
                    .gap_1()
                    .child(surround_option("surround-auto", "Auto", Surround::Auto))
                    .child(surround_option("surround-paper", "Paper", Surround::Paper))
                    .child(surround_option(
                        "surround-studio",
                        "Studio",
                        Surround::Studio,
                    ))
                    .child(surround_option("surround-ink", "Ink", Surround::Ink))
                    .into_any_element(),
                palette,
            ),
            setting_row(
                "Open pages at",
                "How a tab is sized when you open it.",
                h_flex()
                    .gap_1()
                    .child(fit_option("fit-page", "Fit page", FitMode::Page))
                    .child(fit_option("fit-width", "Fit width", FitMode::Width))
                    .into_any_element(),
                palette,
            ),
            setting_row(
                "Night reading",
                "Show pages as white ink on black. Press I in the reader to toggle.",
                Switch::new("invert-switch")
                    .checked(self.settings.invert)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.settings.invert = *checked;
                        this.save_settings();
                        cx.notify();
                    }))
                    .into_any_element(),
                palette,
            ),
        ]);
        settings_card("Reading", palette, rows)
    }

    fn libraries_section(&self, palette: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows: Vec<AnyElement> = Vec::new();
        for (index, root) in self.settings.libraries.clone().into_iter().enumerate() {
            let target = root.clone();
            rows.push(
                h_flex()
                    .id(("settings-library", index))
                    .gap_3()
                    .py_2()
                    .items_center()
                    .child(
                        Icon::new(IconName::Library)
                            .small()
                            .text_color(palette.accent),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_sm()
                            .child(crate::workspace::short_path(&root)),
                    )
                    .child(
                        Button::new(("remove-library", index))
                            .ghost()
                            .small()
                            .icon(IconName::Trash)
                            .label("Remove")
                            .tooltip("Riffle forgets this folder; your files are not touched.")
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.remove_library(&target, cx)),
                            ),
                    )
                    .into_any_element(),
            );
        }
        if rows.is_empty() {
            rows.push(caption("No libraries yet.", palette).into_any_element());
        }
        rows.push(
            div()
                .pt_2()
                .child(
                    Button::new("settings-add-library")
                        .outline()
                        .small()
                        .icon(IconName::FolderPlus)
                        .label("Add tab folder…")
                        .on_click(cx.listener(|this, _, window, cx| this.add_library(window, cx))),
                )
                .into_any_element(),
        );
        settings_card("Libraries", palette, rows)
    }

    fn storage_section(&self, palette: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let size = human_size(self.thumbs.cache().size_on_disk());
        settings_card(
            "Storage",
            palette,
            vec![setting_row(
                "Thumbnail cache",
                "Previews are cached in your user cache folder, never next to your scans. Clearing is always safe.",
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().text_sm().text_color(palette.text_muted).child(size))
                    .child(
                        Button::new("clear-cache")
                            .outline()
                            .small()
                            .label("Clear")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.clear_thumbnail_cache(window, cx);
                            })),
                    )
                    .into_any_element(),
                palette,
            )],
        )
    }
}

impl Workspace {
    fn updates_section(&self, palette: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        settings_card(
            "Updates",
            palette,
            vec![
                setting_row(
                    "Check for updates automatically",
                    "When Riffle starts, it asks GitHub whether a newer version is out. \
                     Nothing about you or your tabs is sent.",
                    Switch::new("update-switch")
                        .checked(self.settings.check_updates)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.settings.check_updates = *checked;
                            this.save_settings();
                            cx.notify();
                        }))
                        .into_any_element(),
                    palette,
                ),
                setting_row(
                    "Riffle version",
                    &self.update_status_text(),
                    Button::new("check-updates")
                        .outline()
                        .small()
                        .icon(IconName::CircleArrowUp)
                        .label("Check now")
                        .on_click(cx.listener(|this, _, _, cx| this.check_for_updates(true, cx)))
                        .into_any_element(),
                    palette,
                ),
            ],
        )
    }
}

fn help_section(palette: &Palette, cx: &mut Context<Workspace>) -> impl IntoElement {
    settings_card(
        "Help",
        palette,
        vec![setting_row(
            "First-run tour",
            "A one-minute walk through adding folders, browsing and reading.",
            Button::new("replay-tour")
                .outline()
                .small()
                .icon(IconName::Sparkles)
                .label("Show the tour")
                .on_click(cx.listener(|this, _, _, cx| this.start_tour(cx)))
                .into_any_element(),
            palette,
        )],
    )
}

fn about_section(palette: &Palette) -> impl IntoElement {
    settings_card(
        "About",
        palette,
        vec![
            div()
                .text_sm()
                .text_color(palette.text_muted)
                .child(format!(
                    "Riffle {} — reads Hayes JT FAX (.001…), SciFAX (.sci), Intel DCX (.dcx) and G3 fax (.fax) pages, \
                     the formats of Ulead iPhoto Plus 4.0, reimplemented from the original plug-in.",
                    env!("CARGO_PKG_VERSION")
                ))
                .into_any_element(),
        ],
    )
}

fn settings_card(title: &str, palette: &Palette, rows: Vec<AnyElement>) -> impl IntoElement {
    v_flex().gap_2().child(kicker(title, palette)).child(
        v_flex()
            .p_4()
            .gap_3()
            .rounded(metrics::CARD_RADIUS)
            .bg(palette.raised)
            .border_1()
            .border_color(palette.hairline)
            .children(rows),
    )
}

fn setting_row(
    title: &str,
    description: &str,
    control: AnyElement,
    palette: &Palette,
) -> AnyElement {
    h_flex()
        .gap_4()
        .items_center()
        .justify_between()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(palette.text_muted)
                        .child(description.to_owned()),
                ),
        )
        .child(control)
        .into_any_element()
}

/// Shows a segmented option as primary when chosen.
trait SelectedPrimary {
    fn when_selected_primary(self, selected: bool) -> Self;
}

impl SelectedPrimary for Button {
    fn when_selected_primary(self, selected: bool) -> Self {
        if selected {
            self.primary()
        } else {
            self.outline()
        }
    }
}
