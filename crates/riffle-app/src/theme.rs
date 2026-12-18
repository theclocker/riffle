//! "Liner Notes" design tokens (see `docs/design/DESIGN.md` §5).
//!
//! Warm paper chrome, ink-black type and a single heritage accent. The
//! reader surround is strictly neutral so the white of the scans reads true.

use gpui::{Hsla, Pixels, px, rgb, rgba};
use riffle_library::settings::Surround;

/// Every colour the UI uses. Views never hard-code colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Palette {
    /// Main content background.
    pub(crate) canvas: Hsla,
    /// Sidebar and top/status bars.
    pub(crate) chrome: Hsla,
    /// Cards, inputs and raised surfaces.
    pub(crate) raised: Hsla,
    /// Hover wash on interactive rows and cards.
    pub(crate) hover: Hsla,
    /// Decorative dividers.
    pub(crate) hairline: Hsla,
    /// Borders of interactive controls (at least 3:1 against the canvas).
    pub(crate) control_border: Hsla,
    /// Primary text.
    pub(crate) text: Hsla,
    /// Secondary text and icons.
    pub(crate) text_muted: Hsla,
    /// Tertiary text (captions, disabled).
    pub(crate) text_faint: Hsla,
    /// The single accent (Sonic Blue, deepened for contrast).
    pub(crate) accent: Hsla,
    /// Text and icons on the accent.
    pub(crate) on_accent: Hsla,
    /// Accent wash for the selected row.
    pub(crate) accent_wash: Hsla,
    /// Edge drawn around paper so it separates from light surrounds.
    pub(crate) paper_edge: Hsla,
    /// Shadow under paper.
    pub(crate) paper_shadow: Hsla,
}

impl Palette {
    /// "Sonic Blue": cool, airy greys after Fender's Sonic Blue finish,
    /// with a deep blue accent. Contrast verified in
    /// `docs/research/light-palettes-round3.md` (text 14.7:1, accent 5.3:1).
    #[must_use]
    pub(crate) fn sonic_blue() -> Self {
        Self {
            canvas: rgb(0x00ED_F2F5).into(),
            chrome: rgb(0x00E2_EAF0).into(),
            raised: rgb(0x00F8_FAFC).into(),
            hover: rgb(0x00DC_E5EC).into(),
            hairline: rgb(0x00CC_D7E0).into(),
            control_border: rgb(0x006F_8190).into(),
            text: rgb(0x0014_2029).into(),
            text_muted: rgb(0x0046_5663).into(),
            text_faint: rgb(0x006E_7D89).into(),
            accent: rgb(0x001D_6A93).into(),
            on_accent: rgb(0x00FF_FFFF).into(),
            accent_wash: rgb(0x00D3_E5EF).into(),
            paper_edge: rgb(0x00B3_C0CA).into(),
            paper_shadow: rgba(0x1420_2924).into(),
        }
    }

    /// The neutral reader background for a surround preference.
    #[must_use]
    pub(crate) fn surround(surround: Surround) -> Hsla {
        let resolved = match surround {
            Surround::Auto | Surround::Paper => 0x00D5_DDE3,
            Surround::Studio => 0x003A_3B3E,
            Surround::Ink => 0x0014_1414,
        };
        rgb(resolved).into()
    }
}

/// Projects the palette onto GPUI Kit's component colours so buttons,
/// inputs, menus, sliders and toasts match the rest of the UI. Must be
/// re-applied after every `Theme::change`, which resets colours.
pub(crate) fn apply_to_components(palette: &Palette, cx: &mut gpui::App) {
    let p = *palette;
    gpui_component::Theme::update(cx, |theme| {
        theme.radius = metrics::CONTROL_RADIUS;
        theme.radius_lg = metrics::CARD_RADIUS;
        theme.font_family = fonts::UI.into();
        let colors = &mut theme.colors;
        colors.background = p.canvas;
        colors.foreground = p.text;
        colors.border = p.hairline;
        colors.input = p.control_border;
        colors.ring = p.accent;
        colors.caret = p.accent;
        colors.selection = p.accent_wash;
        colors.muted = p.chrome;
        colors.muted_foreground = p.text_muted;
        colors.accent = p.hover;
        colors.accent_foreground = p.text;
        colors.primary = p.accent;
        colors.primary_hover = p.accent.opacity(0.9);
        colors.primary_active = p.accent.opacity(0.8);
        colors.primary_foreground = p.on_accent;
        colors.button_primary = p.accent;
        colors.button_primary_hover = p.accent.opacity(0.9);
        colors.button_primary_active = p.accent.opacity(0.8);
        colors.button_primary_foreground = p.on_accent;
        colors.secondary = p.raised;
        colors.secondary_hover = p.hover;
        colors.secondary_active = p.hover;
        colors.secondary_foreground = p.text;
        colors.popover = p.raised;
        colors.popover_foreground = p.text;
        colors.list = p.canvas;
        colors.list_hover = p.hover;
        colors.list_active = p.accent_wash;
        colors.list_active_border = p.accent;
        colors.sidebar = p.chrome;
        colors.sidebar_foreground = p.text;
        colors.sidebar_border = p.hairline;
        colors.sidebar_accent = p.hover;
        colors.sidebar_accent_foreground = p.text;
        colors.sidebar_primary = p.accent;
        colors.sidebar_primary_foreground = p.on_accent;
        colors.title_bar = p.chrome;
        colors.title_bar_border = p.hairline;
        colors.status_bar = p.chrome;
        colors.status_bar_border = p.hairline;
        colors.slider_bar = p.accent;
        colors.slider_thumb = p.raised;
        colors.switch = p.accent;
        colors.skeleton = p.hover;
        colors.scrollbar = gpui::transparent_black();
        colors.scrollbar_thumb = p.text_faint.opacity(0.5);
        colors.scrollbar_thumb_hover = p.text_muted;
        colors.tab_bar = p.chrome;
        colors.tab_active = p.raised;
        colors.tab_active_foreground = p.text;
        colors.link = p.accent;
        colors.window_border = p.hairline;
    });
}

/// Font families. The system UI font is used for interface text; titles
/// use an editorial serif available on every platform.
pub(crate) mod fonts {
    /// Figtree (Erik Kennedy, SIL OFL 1.1), bundled for headings and UI.
    pub(crate) const UI: &str = "Figtree";
    /// Headings use the same family at heavier weights.
    pub(crate) const HEADING: &str = UI;
    /// Monospace for paths and key caps.
    pub(crate) const MONO: &str = if cfg!(target_os = "windows") {
        "Consolas"
    } else if cfg!(target_os = "macos") {
        "Menlo"
    } else {
        "DejaVu Sans Mono"
    };
}

/// Spacing and size tokens, on a 4 px grid.
pub(crate) mod metrics {
    use super::{Pixels, px};

    /// Top bar height.
    pub(crate) const TOP_BAR: Pixels = px(48.0);
    /// Status bar height.
    pub(crate) const STATUS_BAR: Pixels = px(30.0);
    /// Expanded sidebar width.
    pub(crate) const SIDEBAR: Pixels = px(248.0);
    /// Collapsed icon-rail width.
    pub(crate) const RAIL: Pixels = px(60.0);
    /// Preview panel width.
    pub(crate) const PREVIEW_PANEL: Pixels = px(340.0);
    /// Standard row height.
    pub(crate) const ROW: Pixels = px(32.0);
    /// Corner radius of paper.
    pub(crate) const PAPER_RADIUS: Pixels = px(2.0);
    /// Corner radius of controls.
    pub(crate) const CONTROL_RADIUS: Pixels = px(6.0);
    /// Corner radius of cards and floating panels.
    pub(crate) const CARD_RADIUS: Pixels = px(10.0);
    /// Content padding.
    pub(crate) const GUTTER: Pixels = px(32.0);
}

#[cfg(test)]
mod tests {
    use super::Palette;
    use riffle_library::settings::Surround;

    #[test]
    fn surrounds_are_neutral() {
        assert_eq!(
            Palette::surround(Surround::Auto),
            Palette::surround(Surround::Paper)
        );
        for surround in [Surround::Studio, Surround::Ink] {
            assert!(
                Palette::surround(surround).s < 0.05,
                "night surrounds must be neutral"
            );
        }
    }
}
