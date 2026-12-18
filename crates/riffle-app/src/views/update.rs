//! The updater's face: an "Update" button in the top bar when GitHub has a
//! newer release, a dialog with the release notes and a download progress
//! bar, and the "Updates" card in Settings.
//!
//! Installing hands over to the downloaded setup program in update mode: it
//! waits for Riffle to close, replaces it in place and starts it again.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use gpui::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, prelude::FluentBuilder as _,
    px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::progress::Progress;
use gpui_component::{Sizable as _, h_flex, v_flex};
use gpui_kit_assets::IconName;

use crate::theme::Palette;
use crate::update::{self, Release, Version};
use crate::workspace::IfAlive as _;
use crate::workspace::Workspace;

/// How far the update check has got.
#[derive(Debug, Clone, Default)]
pub(crate) enum UpdateState {
    /// Not checked yet (or checking is off).
    #[default]
    Idle,
    /// Asking GitHub.
    Checking,
    /// This is the newest release.
    UpToDate,
    /// A newer release exists.
    Available(Release),
    /// Fetching its installer; the counter holds the bytes received.
    Downloading(Release, Arc<AtomicU64>),
    /// The last check or download failed.
    Failed(SharedString),
}

impl Workspace {
    // ----- State ---------------------------------------------------------

    /// Asks GitHub for the latest release in the background. A `manual`
    /// check reports "up to date" and errors; the startup check stays quiet.
    pub(crate) fn check_for_updates(&mut self, manual: bool, cx: &mut Context<Self>) {
        if matches!(
            self.update,
            UpdateState::Checking | UpdateState::Downloading(..)
        ) {
            return;
        }
        self.update = UpdateState::Checking;
        cx.notify();
        let work = cx
            .background_executor()
            .spawn(async { update::fetch_latest() });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                let (state, open) = settle(result, manual);
                this.update = state;
                this.update_dialog |= open;
                cx.notify();
            })
            .if_alive();
        })
        .detach();
    }

    /// Downloads and runs the new installer on Windows; elsewhere (or when a
    /// release has no installer) opens the release page instead.
    pub(crate) fn install_update(&mut self, cx: &mut Context<Self>) {
        let UpdateState::Available(release) = &self.update else {
            return;
        };
        let release = release.clone();
        let Some(asset) = release.installer.clone().filter(|_| cfg!(windows)) else {
            cx.open_url(&release.page_url);
            return;
        };
        let received = Arc::new(AtomicU64::new(0));
        self.update = UpdateState::Downloading(release.clone(), Arc::clone(&received));
        cx.notify();
        let path = update::download_path(&asset);
        let target = path.clone();
        let counter = Arc::clone(&received);
        let work = cx
            .background_executor()
            .spawn(async move { update::download(&asset, &target, &counter) });
        // Redraw the progress bar while the download runs.
        let ticker = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(200))
                    .await;
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            drop(ticker);
            this.update(cx, |this, cx| match result {
                Ok(()) => this.run_installer(&path, &release, cx),
                Err(error) => {
                    this.update = UpdateState::Failed(error.to_string().into());
                    cx.notify();
                }
            })
            .if_alive();
        })
        .detach();
    }

    /// Starts the setup program in update mode and quits so it can replace us.
    fn run_installer(&mut self, path: &std::path::Path, release: &Release, cx: &mut Context<Self>) {
        let spawned = std::process::Command::new(path)
            .arg("--update")
            .arg("--wait")
            .arg(std::process::id().to_string())
            .spawn();
        match spawned {
            Ok(_) => {
                self.save_settings();
                cx.quit();
            }
            Err(error) => {
                tracing::error!(%error, "could not start the installer");
                self.update = UpdateState::Failed(
                    format!(
                        "Could not start the installer for Riffle {}: {error}",
                        release.version
                    )
                    .into(),
                );
                cx.notify();
            }
        }
    }

    // ----- Drawing -------------------------------------------------------

    /// The top-bar button, shown while an update is available or downloading.
    pub(super) fn render_update_button(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let label = match &self.update {
            UpdateState::Available(release) => format!("Update to {}", release.version),
            UpdateState::Downloading(..) => "Updating…".to_owned(),
            _ => return None,
        };
        // The reader's top bar is full of tools: there the button is an icon
        // with the text as its tooltip, so nothing is pushed off the edge.
        let button = Button::new("update-available")
            .primary()
            .small()
            .icon(IconName::CircleArrowUp);
        let button = if self.is_reader() {
            button.tooltip(label)
        } else {
            button.label(label)
        };
        Some(
            button
                .on_click(cx.listener(|this, _, _, cx| {
                    this.update_dialog = true;
                    cx.notify();
                }))
                .into_any_element(),
        )
    }

    /// The update dialog, while open.
    pub(super) fn render_update_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.update_dialog {
            return None;
        }
        let palette = *self.palette();
        let (release, received) = match &self.update {
            UpdateState::Available(release) => (release, None),
            UpdateState::Downloading(release, received) => {
                (release, Some(received.load(Ordering::Relaxed)))
            }
            UpdateState::Failed(message) => {
                return Some(update_message(message.clone(), &palette, cx));
            }
            _ => return None,
        };
        let notes: String = release
            .notes
            .lines()
            .take(14)
            .collect::<Vec<_>>()
            .join("\n");
        let actions = if let Some(received) = received {
            let total = release.installer.as_ref().map_or(0, |asset| asset.size);
            download_progress(received, total, &palette).into_any_element()
        } else {
            offer_buttons(release, cx)
        };
        Some(
            dialog_frame(&palette, cx)
                .child(
                    div()
                        .text_size(px(22.0))
                        .font_weight(FontWeight::BOLD)
                        .child(format!("Riffle {} is available", release.version)),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(palette.text_muted)
                        .child(format!("You have version {}.", Version::current())),
                )
                .when(!notes.trim().is_empty(), |card| {
                    card.child(
                        div()
                            .id("update-notes-text")
                            .max_h(px(220.0))
                            .overflow_y_scroll()
                            .p_3()
                            .rounded(px(8.0))
                            .bg(palette.canvas)
                            .text_sm()
                            .whitespace_normal()
                            .child(notes),
                    )
                })
                .child(actions)
                .into_any_element(),
        )
    }

    /// The "Updates" settings card rows: automatic checks and Check now.
    pub(super) fn update_status_text(&self) -> String {
        match &self.update {
            UpdateState::Idle => format!("You have version {}.", Version::current()),
            UpdateState::Checking => "Checking GitHub…".to_owned(),
            UpdateState::UpToDate => format!("Version {} is the newest.", Version::current()),
            UpdateState::Available(release) => {
                format!("Version {} is available.", release.version)
            }
            UpdateState::Downloading(release, _) => {
                format!("Downloading version {}…", release.version)
            }
            UpdateState::Failed(message) => message.to_string(),
        }
    }
}

/// Not now, Release page, and Download and install.
fn offer_buttons(release: &Release, cx: &mut Context<Workspace>) -> AnyElement {
    let page = release.page_url.clone();
    h_flex()
        .gap_2()
        .justify_end()
        .child(
            Button::new("update-later")
                .ghost()
                .label("Not now")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.update_dialog = false;
                    cx.notify();
                })),
        )
        .child(
            Button::new("update-notes")
                .outline()
                .icon(IconName::ExternalLink)
                .label("Release page")
                .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&page))),
        )
        .child(
            Button::new("update-install")
                .primary()
                .icon(IconName::Download)
                .label(if cfg!(windows) && release.installer.is_some() {
                    "Download and install"
                } else {
                    "Get it on GitHub"
                })
                .on_click(cx.listener(|this, _, _, cx| this.install_update(cx))),
        )
        .into_any_element()
}

/// The dialog after a failure: what happened, and Close.
fn update_message(
    message: SharedString,
    palette: &Palette,
    cx: &mut Context<Workspace>,
) -> AnyElement {
    dialog_frame(palette, cx)
        .child(
            div()
                .text_size(px(20.0))
                .font_weight(FontWeight::BOLD)
                .child("Update didn't finish"),
        )
        .child(
            div()
                .text_sm()
                .text_color(palette.text_muted)
                .child(message),
        )
        .child(
            h_flex().justify_end().child(
                Button::new("update-close")
                    .primary()
                    .label("Close")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.update_dialog = false;
                        this.update = UpdateState::Idle;
                        cx.notify();
                    })),
            ),
        )
        .into_any_element()
}

/// The state a finished check leads to, and whether to open the dialog
/// (only for a manual check that found something).
fn settle(result: Result<Release, update::UpdateError>, manual: bool) -> (UpdateState, bool) {
    match result {
        Ok(release) if release.version > Version::current() => {
            (UpdateState::Available(release), manual)
        }
        Ok(_) => (UpdateState::UpToDate, false),
        Err(error) if manual => (UpdateState::Failed(error.to_string().into()), false),
        Err(error) => {
            tracing::info!(%error, "update check failed");
            (UpdateState::Idle, false)
        }
    }
}

/// A centred card over a dimmed window that blocks clicks behind it.
fn dialog_frame(palette: &Palette, cx: &mut Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    let card = v_flex()
        .id("update-dialog")
        .w(px(480.0))
        .p_6()
        .gap_3()
        .rounded(px(16.0))
        .bg(palette.raised)
        .border_1()
        .border_color(palette.hairline)
        .shadow_lg()
        .on_click(|_, _, cx| cx.stop_propagation());
    div()
        .id("update-backdrop")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(gpui::black().opacity(0.45))
        .occlude()
        .on_click(cx.listener(|this, _, _, cx| {
            if !matches!(this.update, UpdateState::Downloading(..)) {
                this.update_dialog = false;
                cx.notify();
            }
        }))
        .child(card)
}

/// "Downloading… 4.2 of 18.0 MB" over a progress bar.
fn download_progress(received: u64, total: u64, palette: &Palette) -> impl IntoElement {
    let percent = if total == 0 {
        0.0
    } else {
        megabytes(received) / megabytes(total) * 100.0
    };
    v_flex()
        .gap_2()
        .child(
            Progress::new("update-progress")
                .color(palette.accent)
                .value(percent.clamp(0.0, 100.0)),
        )
        .child(
            div()
                .text_sm()
                .text_color(palette.text_muted)
                .child(format!(
                    "Downloading… {:.1} of {:.1} MB. Riffle restarts when it's done.",
                    megabytes(received),
                    megabytes(total)
                )),
        )
}

/// Bytes as megabytes, for display.
#[expect(clippy::cast_precision_loss, reason = "display rounding only")]
fn megabytes(bytes: u64) -> f32 {
    bytes as f32 / 1_048_576.0
}
