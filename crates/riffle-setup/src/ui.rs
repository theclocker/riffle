//! The installer window: a brand panel on the left, and on the right one
//! screen at a time (choose, progress, done), each with a single obvious
//! button. Update mode runs straight through and restarts Riffle.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicU8;
use std::time::Duration;

use gpui::{
    AnyElement, Context, FontWeight, Hsla, IntoElement, ParentElement as _, PathPromptOptions,
    Render, SharedString, Styled as _, Window, div, prelude::FluentBuilder as _, px, rgb,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::checkbox::Checkbox;
use gpui_component::progress::Progress;
use gpui_component::{TitleBar, h_flex, v_flex};
use riffle_brand::{Artwork, FONT, artwork};

use crate::PAYLOAD;
use crate::install::{self, InstallOptions, Stage, VERSION};

/// What this run of the installer is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Install,
    Update,
    Uninstall,
}

impl Mode {
    pub(crate) const fn window_title(self) -> &'static str {
        match self {
            Self::Install => "Install Riffle",
            Self::Update => "Updating Riffle",
            Self::Uninstall => "Remove Riffle",
        }
    }
}

/// The screen on the right.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Screen {
    /// Options and the main button.
    Start,
    /// Installing or removing.
    Working,
    /// Finished.
    Done,
    /// Something went wrong.
    Failed(SharedString),
}

/// The installer's single view.
pub(crate) struct Setup {
    mode: Mode,
    screen: Screen,
    dir: PathBuf,
    desktop: bool,
    launch: bool,
    remove_data: bool,
    stage: Arc<AtomicU8>,
}

/// Sonic Blue colours, matching the app.
mod colors {
    pub(super) const CANVAS: u32 = 0x00ED_F2F5;
    pub(super) const PANEL: u32 = 0x00E2_EAF0;
    pub(super) const RAISED: u32 = 0x00F8_FAFC;
    pub(super) const HAIRLINE: u32 = 0x00CC_D7E0;
    pub(super) const TEXT: u32 = 0x0014_2029;
    pub(super) const MUTED: u32 = 0x0046_5663;
    pub(super) const ACCENT: u32 = 0x001D_6A93;
    pub(super) const WASH: u32 = 0x00D3_E5EF;
}

/// Light theme with Riffle's accent on buttons, checkboxes and progress.
pub(crate) fn apply_theme(cx: &mut gpui::App) {
    gpui_component::Theme::change(gpui_component::ThemeMode::Light, None, cx);
    gpui_component::Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        theme.radius = px(6.0);
        let palette = &mut theme.colors;
        palette.background = color(colors::CANVAS);
        palette.foreground = color(colors::TEXT);
        palette.border = color(colors::HAIRLINE);
        palette.ring = color(colors::ACCENT);
        palette.primary = color(colors::ACCENT);
        palette.primary_hover = color(colors::ACCENT).opacity(0.9);
        palette.primary_active = color(colors::ACCENT).opacity(0.8);
        palette.primary_foreground = gpui::white();
        palette.button_primary = color(colors::ACCENT);
        palette.button_primary_hover = color(colors::ACCENT).opacity(0.9);
        palette.button_primary_active = color(colors::ACCENT).opacity(0.8);
        palette.button_primary_foreground = gpui::white();
        palette.title_bar = color(colors::PANEL);
        palette.title_bar_border = color(colors::HAIRLINE);
    });
}

fn color(hex: u32) -> Hsla {
    rgb(hex).into()
}

impl Setup {
    pub(crate) fn new(mode: Mode, dir: PathBuf, desktop: bool, cx: &mut Context<Self>) -> Self {
        let mut setup = Self {
            mode,
            screen: Screen::Start,
            dir,
            desktop,
            launch: true,
            remove_data: false,
            stage: Arc::new(AtomicU8::new(0)),
        };
        if mode == Mode::Update {
            setup.run(cx);
        }
        setup
    }

    /// Starts the install, update or removal on a worker thread.
    fn run(&mut self, cx: &mut Context<Self>) {
        self.screen = Screen::Working;
        cx.notify();
        let mode = self.mode;
        let dir = self.dir.clone();
        let options = InstallOptions {
            dir: dir.clone(),
            desktop_shortcut: self.desktop && mode == Mode::Install,
            wait: Duration::from_secs(60),
        };
        let remove_data = self.remove_data;
        let stage = Arc::clone(&self.stage);
        let work = cx.background_executor().spawn(async move {
            match mode {
                Mode::Install | Mode::Update => install::install(&options, PAYLOAD, &stage),
                Mode::Uninstall => install::uninstall(&dir, remove_data),
            }
        });
        let ticker = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            drop(ticker);
            let finished = this.update(cx, |this, cx| {
                this.screen = match result {
                    Ok(()) => Screen::Done,
                    Err(error) => Screen::Failed(error.to_string().into()),
                };
                cx.notify();
                // Updates finish on their own: restart Riffle and close.
                if this.mode == Mode::Update && this.screen == Screen::Done {
                    this.finish(cx);
                }
            });
            if finished.is_err() {
                tracing::debug!("installer window closed before the work finished");
            }
        })
        .detach();
    }

    /// Lets the user pick another install folder.
    #[expect(
        clippy::unused_self,
        reason = "invoked like the other view commands from a listener"
    )]
    fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Install here".into()),
        });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = choice.await
                && let Some(folder) = paths.into_iter().next()
            {
                let updated = this.update(cx, |this, cx| {
                    this.dir = install_folder_in(folder);
                    cx.notify();
                });
                if updated.is_err() {
                    tracing::debug!("installer window closed during folder choice");
                }
            }
        })
        .detach();
    }

    /// Closes the installer, starting Riffle first when asked to.
    fn finish(&self, cx: &mut Context<Self>) {
        let start = match self.mode {
            Mode::Install => self.launch,
            Mode::Update => true,
            Mode::Uninstall => false,
        };
        if start && let Err(error) = install::launch(&self.dir) {
            tracing::error!(%error, "could not start Riffle");
        }
        cx.quit();
    }

    // ----- Screens -------------------------------------------------------

    fn start_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.mode == Mode::Uninstall {
            return self.uninstall_screen(cx);
        }
        let folder = self.dir.display().to_string();
        page(
            "Install Riffle",
            "A calm library and reader for your scanned guitar tabs. Riffle installs \
             for you only, so no administrator password is needed.",
        )
        .child(
            v_flex()
                .gap_3()
                .p_4()
                .rounded(px(12.0))
                .bg(color(colors::RAISED))
                .border_1()
                .border_color(color(colors::HAIRLINE))
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w_0()
                                .gap_0p5()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Install location"),
                                )
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(color(colors::MUTED))
                                        .truncate()
                                        .child(folder),
                                ),
                        )
                        .child(
                            Button::new("change-folder")
                                .outline()
                                .label("Change…")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.choose_folder(window, cx);
                                })),
                        ),
                )
                .child(
                    Checkbox::new("desktop")
                        .label("Add a shortcut to the desktop")
                        .checked(self.desktop)
                        .on_click(cx.listener(|this, checked: &bool, _, cx| {
                            this.desktop = *checked;
                            cx.notify();
                        })),
                ),
        )
        .child(div().flex_1())
        .child(footer(
            Button::new("cancel")
                .ghost()
                .label("Cancel")
                .on_click(cx.listener(|_, _, _, cx| cx.quit())),
            Button::new("install")
                .primary()
                .label("Install")
                .on_click(cx.listener(|this, _, _, cx| this.run(cx))),
        ))
        .into_any_element()
    }

    fn uninstall_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        page(
            "Remove Riffle?",
            "Riffle and its shortcuts will be removed from this computer. Your tab \
             files are never touched.",
        )
        .child(
            Checkbox::new("remove-data")
                .label("Also remove my settings, libraries list and thumbnail cache")
                .checked(self.remove_data)
                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                    this.remove_data = *checked;
                    cx.notify();
                })),
        )
        .child(div().flex_1())
        .child(footer(
            Button::new("cancel")
                .ghost()
                .label("Keep Riffle")
                .on_click(cx.listener(|_, _, _, cx| cx.quit())),
            Button::new("remove")
                .danger()
                .label("Remove")
                .on_click(cx.listener(|this, _, _, cx| this.run(cx))),
        ))
        .into_any_element()
    }

    fn working_screen(&self) -> AnyElement {
        let stage = Stage::load(&self.stage);
        let (title, note) = match self.mode {
            Mode::Install => ("Installing Riffle", stage.label()),
            Mode::Update => ("Updating Riffle", stage.label()),
            Mode::Uninstall => ("Removing Riffle", "Removing files and shortcuts…"),
        };
        page(title, note)
            .child(div().h(px(12.0)))
            .child(
                Progress::new("setup-progress")
                    .color(color(colors::ACCENT))
                    .value(if self.mode == Mode::Uninstall {
                        60.0
                    } else {
                        stage.percent().max(8.0)
                    }),
            )
            .into_any_element()
    }

    fn done_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let removed = self.mode == Mode::Uninstall;
        let mut screen = page(
            if removed {
                "Riffle was removed"
            } else {
                "Riffle is ready"
            },
            if removed {
                "Thanks for trying Riffle. Your tab files are exactly where they were."
            } else {
                "Find it in the Start menu any time. When a new version comes out, \
                 Riffle offers to update itself."
            },
        );
        if self.mode == Mode::Install {
            screen = screen.child(
                Checkbox::new("launch")
                    .label("Open Riffle now")
                    .checked(self.launch)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.launch = *checked;
                        cx.notify();
                    })),
            );
        }
        screen
            .child(div().flex_1())
            .child(
                h_flex().justify_end().child(
                    Button::new("finish")
                        .primary()
                        .label(if removed { "Close" } else { "Finish" })
                        .on_click(cx.listener(|this, _, _, cx| this.finish(cx))),
                ),
            )
            .into_any_element()
    }

    fn failed_screen(&self, message: SharedString, cx: &mut Context<Self>) -> AnyElement {
        page(
            match self.mode {
                Mode::Uninstall => "Riffle couldn't be removed",
                _ => "Riffle couldn't be installed",
            },
            "",
        )
        .child(
            div()
                .p_4()
                .rounded(px(12.0))
                .bg(color(colors::RAISED))
                .border_1()
                .border_color(color(colors::HAIRLINE))
                .text_sm()
                .child(message),
        )
        .child(div().flex_1())
        .child(footer(
            Button::new("close")
                .ghost()
                .label("Close")
                .on_click(cx.listener(|_, _, _, cx| cx.quit())),
            Button::new("retry")
                .primary()
                .label("Try again")
                .on_click(cx.listener(|this, _, _, cx| this.run(cx))),
        ))
        .into_any_element()
    }
}

impl Render for Setup {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.screen.clone() {
            Screen::Start => self.start_screen(cx),
            Screen::Working => self.working_screen(),
            Screen::Done => self.done_screen(cx),
            Screen::Failed(message) => self.failed_screen(message, cx),
        };
        v_flex()
            .size_full()
            .font_family(FONT)
            .text_color(color(colors::TEXT))
            .bg(color(colors::CANVAS))
            .child(TitleBar::new().bg(color(colors::PANEL)))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .child(brand_panel(self.mode, window, cx))
                    .child(v_flex().flex_1().min_w_0().h_full().p_8().child(content)),
            )
    }
}

/// A chosen parent folder gets its own "Riffle" subfolder.
fn install_folder_in(folder: PathBuf) -> PathBuf {
    if folder.ends_with(install::DISPLAY_NAME) {
        folder
    } else {
        folder.join(install::DISPLAY_NAME)
    }
}

/// The left panel: the mark, the lettering and the version.
fn brand_panel(mode: Mode, window: &mut Window, cx: &mut Context<Setup>) -> impl IntoElement {
    v_flex()
        .w(px(230.0))
        .h_full()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap_4()
        .bg(color(colors::PANEL))
        .border_r_1()
        .border_color(color(colors::HAIRLINE))
        .child(
            div()
                .p_5()
                .rounded(px(28.0))
                .bg(color(colors::WASH))
                .child(artwork(Artwork::Mark, 96.0, window, cx)),
        )
        .child(artwork(Artwork::Lettering, 40.0, window, cx))
        .child(
            div()
                .text_sm()
                .text_color(color(colors::MUTED))
                .when(mode != Mode::Uninstall, |label| {
                    label.child(format!("Version {VERSION}"))
                }),
        )
}

/// A screen's title and explanation, with room below for its controls.
fn page(title: &'static str, body: &'static str) -> gpui::Div {
    v_flex()
        .size_full()
        .gap_4()
        .child(
            div()
                .text_size(px(28.0))
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
        .when(!body.is_empty(), |page| {
            page.child(div().text_color(color(colors::MUTED)).child(body))
        })
}

/// The bottom row: a quiet button and the main one.
fn footer(secondary: Button, primary: Button) -> impl IntoElement {
    h_flex()
        .justify_end()
        .gap_2()
        .pt_4()
        .border_t_1()
        .border_color(color(colors::HAIRLINE))
        .child(secondary)
        .child(primary)
}

#[cfg(test)]
mod tests {
    use super::{Mode, color, colors};

    #[test]
    fn titles_and_colours() {
        assert_eq!(Mode::Uninstall.window_title(), "Remove Riffle");
        let accent = color(colors::ACCENT);
        assert!(
            accent.l > 0.2 && accent.l < 0.5,
            "Sonic Blue is a mid-dark blue"
        );
    }
}
