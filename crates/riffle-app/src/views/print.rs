//! The Print & save dialog: a live preview of the sheet beside the choices
//! that shape it (title, scan cleanup, pages, paper), and three ways out:
//! print, save as PDF, or save as images.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    AnyElement, AppContext as _, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement as _, RenderImage, StatefulInteractiveElement as _, Styled as _,
    StyledImage as _, Subscription, Window, div, img, prelude::FluentBuilder as _, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::notification::Notification;
use gpui_component::switch::Switch;
use gpui_component::{
    Disableable as _, Selectable as _, Sizable as _, WindowExt as _, h_flex, v_flex,
};
use gpui_kit_assets::IconName;
use riffle_library::{Document, Preparation};
use riffle_print::PaperSize;

use crate::pixels::{Presentation, to_render_image};
use crate::printing::{self, Job};
use crate::theme::Palette;
use crate::workspace::{IfAlive as _, Workspace};

/// Preview size in pixels (an A4-ish box; the page is fitted inside).
const PREVIEW: (u32, u32) = (300, 424);

/// Everything the dialog remembers while open.
pub(crate) struct PrintDialog {
    document: Document,
    /// The page shown in the preview and printed by "This page".
    page: usize,
    pages: usize,
    title: Entity<InputState>,
    preparation: Preparation,
    only_current: bool,
    paper: PaperSize,
    preview: Option<Arc<RenderImage>>,
    /// The cleanup and turn the preview shows (to know when to redo it).
    preview_of: Option<(Preparation, u8)>,
    _title_changes: Subscription,
}

impl Workspace {
    // ----- State ---------------------------------------------------------

    /// Opens the dialog for the open tab (or the selected one).
    pub(crate) fn open_print_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.print_target() else {
            window.push_notification(Notification::info("Open or select a tab first."), cx);
            return;
        };
        let reader = self
            .reader
            .as_ref()
            .filter(|reader| reader.document.path() == document.path());
        let page = reader.map_or(0, |reader| reader.page);
        let pages = reader
            .map(|reader| reader.pages.len())
            .filter(|count| *count > 0)
            .or_else(|| document.pages().ok().map(|pages| pages.len()))
            .unwrap_or(1)
            .max(1);
        let title = cx.new(|cx| {
            InputState::new(window, cx).placeholder("Optional: printed at the top of every page")
        });
        let subscription = cx.subscribe(&title, |_, _, _: &InputEvent, cx| cx.notify());
        self.print_dialog = Some(PrintDialog {
            document,
            page,
            pages,
            title,
            preparation: self.settings.preparation(),
            only_current: false,
            paper: PaperSize::for_locale(),
            preview: None,
            preview_of: None,
            _title_changes: subscription,
        });
        self.refresh_print_preview(cx);
        cx.notify();
    }

    /// Closes the dialog and frees its preview.
    pub(crate) fn close_print_dialog(&mut self, cx: &mut Context<Self>) {
        if let Some(dialog) = self.print_dialog.take()
            && let Some(preview) = dialog.preview
        {
            cx.drop_image(preview, None);
        }
        cx.notify();
    }

    /// The job the dialog describes right now.
    fn print_job(&self, cx: &Context<Self>) -> Option<Job> {
        let dialog = self.print_dialog.as_ref()?;
        let title = dialog.title.read(cx).value().trim().to_owned();
        Some(Job {
            document: dialog.document.clone(),
            only_page: dialog.only_current.then_some(dialog.page),
            quarter_turns: self.settings.rotation(dialog.document.path()),
            preparation: dialog.preparation,
            paper: dialog.paper,
            title: (!title.is_empty()).then_some(title),
        })
    }

    /// Re-renders the preview if the cleanup or rotation changed.
    fn refresh_print_preview(&mut self, cx: &mut Context<Self>) {
        let Some(job) = self.print_job(cx) else {
            return;
        };
        let Some(dialog) = &mut self.print_dialog else {
            return;
        };
        let wanted = (job.preparation, job.quarter_turns);
        if dialog.preview_of == Some(wanted) {
            return;
        }
        dialog.preview_of = Some(wanted);
        let page = dialog.page;
        let work = cx.background_executor().spawn(async move {
            printing::preview(&job, page, PREVIEW.0, PREVIEW.1).and_then(|gray| {
                to_render_image(&gray, Presentation::default())
                    .ok_or_else(|| "The preview could not be drawn.".to_owned())
            })
        });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                let Some(dialog) = &mut this.print_dialog else {
                    return;
                };
                // A newer preview may have been asked for meanwhile.
                if dialog.preview_of != Some(wanted) {
                    return;
                }
                match result {
                    Ok(image) => replace_preview(dialog, image, cx),
                    Err(error) => tracing::warn!(%error, "print preview failed"),
                }
                cx.notify();
            })
            .if_alive();
        })
        .detach();
    }

    fn set_print_preparation(&mut self, preparation: Preparation, cx: &mut Context<Self>) {
        if let Some(dialog) = &mut self.print_dialog {
            dialog.preparation = preparation;
        }
        self.refresh_print_preview(cx);
        cx.notify();
    }

    /// Prints: renders a PDF, then opens the system's print window for it.
    fn run_print(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self.print_job(cx) else {
            return;
        };
        let destination = self
            .paths
            .print_spool
            .join(format!("{}.pdf", job.file_stem()));
        let owner = native_handle(window);
        self.close_print_dialog(cx);
        self.run_output(
            move || printing::print(&job, &destination, owner),
            window,
            cx,
        );
    }

    /// Asks where to save, then writes a PDF there.
    fn run_save_pdf(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self.print_job(cx) else {
            return;
        };
        let directory = folder_of(job.document.path());
        let suggested = format!("{}.pdf", job.file_stem());
        let choice = cx.prompt_for_new_path(&directory, Some(&suggested));
        self.close_print_dialog(cx);
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(path))) = choice.await {
                this.update_in(cx, |this, window, cx| {
                    this.run_output(
                        move || printing::save_pdf(&job, &path).map(Some),
                        window,
                        cx,
                    );
                })
                .if_alive();
            }
        })
        .detach();
    }

    /// Asks for a folder, then writes one PNG per page into it.
    fn run_save_images(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(job) = self.print_job(cx) else {
            return;
        };
        let choice = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Save images here".into()),
        });
        self.close_print_dialog(cx);
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = choice.await
                && let Some(folder) = paths.into_iter().next()
            {
                this.update_in(cx, |this, window, cx| {
                    this.run_output(
                        move || printing::save_images(&job, &folder).map(Some),
                        window,
                        cx,
                    );
                })
                .if_alive();
            }
        })
        .detach();
    }

    /// Runs an output job off the UI thread and reports how it went; a job
    /// the user cancelled (`None`) ends quietly.
    fn run_output(
        &mut self,
        work: impl FnOnce() -> Result<Option<String>, String> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.printing = true;
        cx.notify();
        let task = cx.background_executor().spawn(async move { work() });
        cx.spawn_in(window, async move |this, cx| {
            let result = task.await;
            this.update_in(cx, |this, window, cx| {
                this.printing = false;
                let notification = match result {
                    Ok(message) => message.map(Notification::success),
                    Err(error) => Some(Notification::error(error)),
                };
                if let Some(notification) = notification {
                    window.push_notification(notification, cx);
                }
                cx.notify();
            })
            .if_alive();
        })
        .detach();
    }

    // ----- Drawing -------------------------------------------------------

    /// The dialog, while open.
    pub(super) fn render_print_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.print_dialog.as_ref()?;
        let palette = *self.palette();
        let title = dialog.title.read(cx).value().trim().to_owned();
        Some(
            div()
                .id("print-backdrop")
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(gpui::black().opacity(0.45))
                .occlude()
                .on_click(cx.listener(|this, _, _, cx| this.close_print_dialog(cx)))
                .child(
                    h_flex()
                        .id("print-dialog")
                        .w(px(900.0))
                        .items_start()
                        .gap_6()
                        .p_6()
                        .rounded(px(16.0))
                        .bg(palette.raised)
                        .border_1()
                        .border_color(palette.hairline)
                        .shadow_lg()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(sheet_preview(dialog, &title, &palette))
                        .child(self.print_options(dialog, &palette, cx)),
                )
                .into_any_element(),
        )
    }

    fn print_options(
        &self,
        dialog: &PrintDialog,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        v_flex()
            .flex_1()
            .min_w_0()
            .gap_4()
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::BOLD)
                    .child("Print & save"),
            )
            .child(labelled(
                "Title",
                Input::new(&dialog.title).into_any_element(),
                palette,
            ))
            .child(cleanup_switches(dialog.preparation, cx))
            .child(page_choices(dialog, palette, cx))
            .child(paper_choices(dialog.paper, palette, cx))
            .child(div().flex_1())
            .child(output_buttons(self.printing, cx))
    }
}

/// Crop and fix-upside-down switches for this output.
fn cleanup_switches(preparation: Preparation, cx: &mut Context<Workspace>) -> impl IntoElement {
    v_flex()
        .gap_2()
        .child(switch_row(
            "print-crop",
            "Crop scanner borders",
            preparation.crop,
            cx.listener(move |this, checked: &bool, _, cx| {
                let next = Preparation {
                    crop: *checked,
                    ..preparation
                };
                this.set_print_preparation(next, cx);
            }),
        ))
        .child(switch_row(
            "print-upright",
            "Fix upside-down pages",
            preparation.upright,
            cx.listener(move |this, checked: &bool, _, cx| {
                let next = Preparation {
                    upright: *checked,
                    ..preparation
                };
                this.set_print_preparation(next, cx);
            }),
        ))
}

/// All pages, or the current one only.
fn page_choices(
    dialog: &PrintDialog,
    palette: &Palette,
    cx: &mut Context<Workspace>,
) -> impl IntoElement {
    let only_current = dialog.only_current;
    labelled(
        "Pages",
        h_flex()
            .gap_1()
            .child(choice(
                "pages-all",
                &format!("All {}", dialog.pages),
                !only_current,
                cx.listener(|this, _, _, cx| {
                    if let Some(dialog) = &mut this.print_dialog {
                        dialog.only_current = false;
                    }
                    cx.notify();
                }),
            ))
            .child(choice(
                "pages-current",
                &format!("Page {} only", dialog.page.saturating_add(1)),
                only_current,
                cx.listener(|this, _, _, cx| {
                    if let Some(dialog) = &mut this.print_dialog {
                        dialog.only_current = true;
                    }
                    cx.notify();
                }),
            ))
            .into_any_element(),
        palette,
    )
}

/// A4 or Letter.
fn paper_choices(
    paper: PaperSize,
    palette: &Palette,
    cx: &mut Context<Workspace>,
) -> impl IntoElement {
    labelled(
        "Paper",
        h_flex()
            .gap_1()
            .child(choice(
                "paper-a4",
                "A4",
                paper == PaperSize::A4,
                cx.listener(|this, _, _, cx| {
                    if let Some(dialog) = &mut this.print_dialog {
                        dialog.paper = PaperSize::A4;
                    }
                    cx.notify();
                }),
            ))
            .child(choice(
                "paper-letter",
                "Letter",
                paper == PaperSize::Letter,
                cx.listener(|this, _, _, cx| {
                    if let Some(dialog) = &mut this.print_dialog {
                        dialog.paper = PaperSize::Letter;
                    }
                    cx.notify();
                }),
            ))
            .into_any_element(),
        palette,
    )
}

/// Cancel, Save as images, Save as PDF and Print.
fn output_buttons(busy: bool, cx: &mut Context<Workspace>) -> impl IntoElement {
    h_flex()
        .gap_2()
        .justify_end()
        .flex_wrap()
        .child(
            Button::new("print-cancel")
                .ghost()
                .label("Cancel")
                .on_click(cx.listener(|this, _, _, cx| this.close_print_dialog(cx))),
        )
        .child(
            Button::new("print-images")
                .outline()
                .icon(IconName::Image)
                .label("Save as images…")
                .disabled(busy)
                .on_click(cx.listener(|this, _, window, cx| this.run_save_images(window, cx))),
        )
        .child(
            Button::new("print-pdf")
                .outline()
                .icon(IconName::FileDown)
                .label("Save as PDF…")
                .disabled(busy)
                .on_click(cx.listener(|this, _, window, cx| this.run_save_pdf(window, cx))),
        )
        .child(
            Button::new("print-go")
                .primary()
                .icon(IconName::Printer)
                .label("Print…")
                .disabled(busy)
                .on_click(cx.listener(|this, _, window, cx| this.run_print(window, cx))),
        )
}

/// Shows a fresh preview and frees the one it replaces.
fn replace_preview(dialog: &mut PrintDialog, image: Arc<RenderImage>, cx: &mut Context<Workspace>) {
    if let Some(old) = dialog.preview.replace(image) {
        cx.drop_image(old, None);
    }
}

/// The paper as it will come out: title line on top, the page below.
fn sheet_preview(dialog: &PrintDialog, title: &str, palette: &Palette) -> impl IntoElement {
    let (paper_width, paper_height) = dialog.paper.points();
    let width = 300.0;
    let height = width * paper_height / paper_width;
    v_flex()
        .flex_shrink_0()
        .gap_2()
        .items_center()
        .child(
            v_flex()
                .w(px(width))
                .h(px(height))
                .p(px(width * 18.0 / paper_width))
                .gap_1()
                .bg(gpui::white())
                .border_1()
                .border_color(palette.paper_edge)
                .shadow_md()
                .when(!title.is_empty(), |sheet| {
                    sheet.child(
                        div()
                            .text_size(px(9.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(gpui::black())
                            .truncate()
                            .child(title.to_owned()),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(
                            dialog
                                .preview
                                .clone()
                                .map(|image| img(image).size_full().object_fit(ObjectFit::Contain)),
                        ),
                ),
        )
        .child(
            div()
                .text_xs()
                .text_color(palette.text_muted)
                .child(format!("Preview of page {}", dialog.page.saturating_add(1))),
        )
}

/// A caption above a control.
fn labelled(label: &str, control: AnyElement, palette: &Palette) -> impl IntoElement {
    v_flex()
        .gap_1p5()
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.text_muted)
                .child(label.to_owned()),
        )
        .child(control)
}

/// A switch with its label on the left.
fn switch_row(
    id: &'static str,
    label: &'static str,
    checked: bool,
    on_click: impl Fn(&bool, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    h_flex()
        .justify_between()
        .items_center()
        .child(div().text_sm().child(label))
        .child(Switch::new(id).checked(checked).on_click(on_click))
}

/// One option of a segmented choice.
fn choice(
    id: &'static str,
    label: &str,
    selected: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Button {
    let button = Button::new(id)
        .small()
        .label(label.to_owned())
        .selected(selected);
    if selected {
        button.primary()
    } else {
        button.outline()
    }
    .on_click(on_click)
}

/// The window's `HWND`, which the system's print window opens over.
#[cfg(windows)]
fn native_handle(window: &Window) -> isize {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match HasWindowHandle::window_handle(window).map(|handle| handle.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get(),
        _ => 0,
    }
}

/// Only Windows' print window needs its owner.
#[cfg(not(windows))]
const fn native_handle(_: &Window) -> isize {
    0
}

/// The folder holding `path`, for save dialogs.
fn folder_of(path: &Path) -> PathBuf {
    path.parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}
