//! The reader: pages on a neutral surround, each rendered at exactly the
//! device-pixel size it is shown at, with a page strip below.
//!
//! Four layouts share one pipeline. *Single* and *Two pages* show the
//! current page (or spread) centred; *Continuous* lays every page out in a
//! scrolling column or row and renders only the pages near the viewport.
//! Each frame computes the wanted rendering of every visible page; missing
//! ones are rendered off the UI thread from the decoded bitmap while the
//! previous texture of that page stays visible, scaled, so turns, zooms and
//! scrolling never flash.

use crate::workspace::IfAlive as _;
use gpui_component::{Disableable as _, Sizable as _};
use std::ops::Range;
use std::sync::Arc;

use gpui::{
    AnyElement, BoxShadow, ClickEvent, Context, Div, InteractiveElement as _, IntoElement,
    ObjectFit, ParentElement as _, PinchEvent, ScrollEvent, StatefulInteractiveElement as _,
    Styled as _, StyledImage as _, Window, div, img, point, prelude::FluentBuilder as _, px,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::spinner::Spinner;
use gpui_component::{h_flex, v_flex};
use gpui_kit_assets::IconName;
use riffle_fax::Bitmap;
use riffle_library::settings::ReaderLayout;
use riffle_library::{PageRef, Preparation};

use super::widgets::{PAGE_ASPECT, empty_state, paper, selectable};
use crate::pixels::{Presentation, rotate, to_render_image};
use crate::reader::{RenderKey, Rendered, Zoom};
use crate::theme::{Palette, metrics};
use crate::thumbs::ThumbKey;
use crate::workspace::{Workspace, as_f32, pixels, to_u32};

/// Space around the pages inside the reader.
const PAGE_MARGIN: f32 = 28.0;
/// Space between pages in a spread or a continuous strip.
const PAGE_GAP: f32 = 20.0;
/// Height of the page strip.
const STRIP: f32 = 104.0;
/// Height of each strip thumbnail.
const STRIP_THUMB: f32 = 70.0;
/// Size assumed for a page until it has been decoded once.
const DEFAULT_PAGE: (u32, u32) = (1688, 2330);
/// Pages rendered beyond each edge of the viewport in continuous layouts.
const OVERSCAN: usize = 1;
/// Frames to keep re-applying a jump before accepting where it landed (the
/// last pages cannot scroll all the way to the start of the viewport).
const SCROLL_ATTEMPTS: u8 = 6;

/// The area pages are laid out in, in logical pixels, inside the margins.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Room {
    width: f32,
    height: f32,
    /// Device pixels per logical pixel.
    scale_factor: f32,
}

/// One page as drawn.
#[derive(Debug, Clone)]
struct Sheet {
    /// Displayed size in logical pixels.
    width: f32,
    height: f32,
    key: RenderKey,
}

impl Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "one declarative layout tree for one screen"
    )]
    pub(super) fn render_reader(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = *self.palette();
        let surround = Palette::surround(self.settings.surround);
        let Some(reader) = &self.reader else {
            return div().into_any_element();
        };
        if let Some(error) = reader.error.clone() {
            return empty_state(
                IconName::FileX,
                "This tab can’t be opened",
                &error,
                Vec::new(),
                &palette,
            )
            .into_any_element();
        }
        if reader.current().is_none() {
            return div()
                .size_full()
                .bg(surround)
                .flex()
                .items_center()
                .justify_center()
                .child(Spinner::new().large())
                .into_any_element();
        }
        let Some(room) = self.reader_room(window) else {
            return div().into_any_element();
        };
        let layout = self.settings.reader_layout;
        let body = if layout.is_continuous() {
            self.continuous_pages(room, layout, &palette, window, cx)
        } else {
            self.paged_pages(room, layout, &palette, cx)
        };
        let scroll = self
            .reader
            .as_ref()
            .map_or_default(|reader| reader.scroll.clone());
        let (first, last) = self.reader.as_ref().map_or((true, true), |reader| {
            let visible = reader.visible_pages(layout);
            (
                visible.first().is_none_or(|page| *page == 0),
                visible
                    .last()
                    .is_none_or(|page| page.saturating_add(1) >= reader.pages.len()),
            )
        });

        div()
            .relative()
            .size_full()
            .bg(surround)
            .child(
                div()
                    .id("reader-scroll")
                    .size_full()
                    // A flex row lets the content grow to the width of a
                    // horizontal strip (a block child would be clamped to
                    // the viewport and could not scroll sideways).
                    .flex()
                    .items_start()
                    .overflow_scroll()
                    .track_scroll(&scroll)
                    .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                        let zoom_modifier = event.modifiers.control || event.modifiers.platform;
                        if zoom_modifier {
                            let dy = pixels(event.delta.pixel_delta(window.line_height()).y);
                            this.zoom_reader(if dy > 0.0 { 1.1 } else { 1.0 / 1.1 }, window, cx);
                            cx.stop_propagation();
                        } else {
                            // Continuous layouts render the pages that
                            // scroll into view.
                            cx.notify();
                        }
                    }))
                    .on_pinch(cx.listener(|this, event: &PinchEvent, window, cx| {
                        this.zoom_reader(1.0 + event.delta, window, cx);
                    }))
                    .child(body),
            )
            .child(div().absolute().left(px(16.0)).top_1_2().child(turn_button(
                "reader-previous",
                IconName::ChevronLeft,
                -1,
                first,
                &palette,
                cx,
            )))
            .child(
                div()
                    .absolute()
                    .right(px(16.0))
                    .top_1_2()
                    .child(turn_button(
                        "reader-next",
                        IconName::ChevronRight,
                        1,
                        last,
                        &palette,
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// Single page or two-page spread, centred, scrolling only when zoomed
    /// past the viewport.
    fn paged_pages(
        &mut self,
        room: Room,
        layout: ReaderLayout,
        palette: &Palette,
        cx: &mut Context<Self>,
    ) -> Div {
        let Some(reader) = &mut self.reader else {
            return div();
        };
        let visible = reader.visible_pages(layout);
        if reader.scroll_to_current {
            reader.scroll_to_current = false;
            reader.scroll.set_offset(point(px(0.0), px(0.0)));
        }
        let across = as_f32(u32::try_from(visible.len()).unwrap_or(1).max(1));
        let room_each = Room {
            width: PAGE_GAP.mul_add(-(across - 1.0), room.width) / across,
            ..room
        };
        // One scale for the whole spread, so both pages are the same size.
        let scale = visible
            .iter()
            .map(|index| self.fitted_scale(*index, room_each, layout))
            .fold(f32::INFINITY, f32::min);
        let sheets: Vec<Sheet> = visible
            .iter()
            .filter_map(|index| self.sheet(*index, scale, None, room.scale_factor))
            .collect();
        let mut row = h_flex().gap(px(PAGE_GAP)).items_center();
        for sheet in sheets {
            row = row.child(self.draw_sheet(&sheet, palette, cx));
        }
        if let Some(next) = visible.last().map(|page| page.saturating_add(1)) {
            self.prefetch_page(next, cx);
        }
        div()
            .flex_shrink_0()
            .min_w_full()
            .min_h_full()
            .p(px(PAGE_MARGIN))
            .flex()
            .items_center()
            .justify_center()
            .child(row)
    }

    /// Every page in one scrolling column or row; only pages near the
    /// viewport are rendered.
    fn continuous_pages(
        &mut self,
        room: Room,
        layout: ReaderLayout,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let vertical = layout == ReaderLayout::Vertical;
        let Some(reader) = &self.reader else {
            return div();
        };
        let count = reader.pages.len();
        let current = reader.page;
        // Every slot has the current page's size; pages of other sizes are
        // fitted inside their slot, so the strip never jumps.
        let scale = self.fitted_scale(current, room, layout);
        let (slot_width, slot_height) = {
            let (native_width, native_height) = self.native_size(current);
            (native_width * scale, native_height * scale)
        };
        let pitch = if vertical { slot_height } else { slot_width } + PAGE_GAP;
        let visible = self.visible_range(count, pitch, vertical);

        if let Some(reader) = &mut self.reader {
            let offset_for = |index: usize| -(as_f32(to_u32_index(index)) * pitch);
            if reader.scroll_to_current {
                let offset = reader.scroll.offset();
                let target = offset_for(reader.page);
                let reached = pixels(if vertical { offset.y } else { offset.x });
                if (reached - target).abs() < 1.0 || reader.scroll_attempts >= SCROLL_ATTEMPTS {
                    reader.scroll_to_current = false;
                    reader.scroll_attempts = 0;
                } else {
                    reader.scroll.set_offset(along(offset, target, vertical));
                    reader.scroll_attempts = reader.scroll_attempts.saturating_add(1);
                    window.request_animation_frame();
                }
            } else if let Some(centre) = centre_page(&reader.scroll, pitch, vertical)
                && reader.follow_scroll(centre)
            {
                self.history.state_mut().page = reader.page;
            }
        }

        let mut strip = if vertical { v_flex() } else { h_flex() }
            .gap(px(PAGE_GAP))
            .items_center();
        for index in 0..count {
            let slot = div()
                .w(px(slot_width))
                .h(px(slot_height))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center();
            let content = if visible.contains(&index) {
                self.sheet(
                    index,
                    scale,
                    Some((slot_width, slot_height)),
                    room.scale_factor,
                )
                .map(|sheet| self.draw_sheet(&sheet, palette, cx).into_any_element())
            } else {
                None
            };
            strip = strip.child(slot.children(content));
        }
        div()
            .flex_shrink_0()
            .min_w_full()
            .min_h_full()
            .p(px(PAGE_MARGIN))
            .flex()
            .when(vertical, gpui::Styled::justify_center)
            .when(!vertical, gpui::Styled::items_center)
            .child(strip)
    }

    /// Page indices within (or just beyond) the viewport of a continuous
    /// layout whose pages repeat every `pitch` logical pixels.
    fn visible_range(&self, count: usize, pitch: f32, vertical: bool) -> Range<usize> {
        let Some(reader) = &self.reader else {
            return 0..0;
        };
        let offset = reader.scroll.offset();
        let size = reader.scroll.bounds().size;
        let (scrolled, extent) = if vertical {
            (-pixels(offset.y), pixels(size.height))
        } else {
            (-pixels(offset.x), pixels(size.width))
        };
        let extent = if extent > 1.0 { extent } else { 1200.0 };
        let first = index_at((scrolled - PAGE_MARGIN) / pitch).saturating_sub(OVERSCAN);
        let last = index_at((scrolled + extent) / pitch)
            .saturating_add(OVERSCAN)
            .saturating_add(1);
        first.min(count)..last.min(count)
    }

    /// Lays out page `index` at `scale` logical pixels per scan pixel,
    /// shrunk further to fit `slot` when given, and names the rendering it
    /// needs.
    fn sheet(
        &self,
        index: usize,
        scale: f32,
        slot: Option<(f32, f32)>,
        scale_factor: f32,
    ) -> Option<Sheet> {
        let reader = self.reader.as_ref()?;
        let page = reader.pages.get(index)?.clone();
        let (native_width, native_height) = self.native_size(index);
        let scale = slot.map_or(scale, |(width, height)| {
            scale.min(width / native_width).min(height / native_height)
        });
        // Never render above the scan's own resolution; the GPU scales up.
        let device = (scale * scale_factor).min(1.0);
        Some(Sheet {
            width: native_width * scale,
            height: native_height * scale,
            key: RenderKey {
                page,
                width: to_u32(native_width * device).max(1),
                height: to_u32(native_height * device).max(1),
                quarter_turns: self.settings.rotation(reader.document.path()),
                invert: self.settings.invert,
            },
        })
    }

    /// Draws one page: paper, shadow and the best texture available, and
    /// asks for the exact rendering if it is missing.
    fn draw_sheet(&mut self, sheet: &Sheet, palette: &Palette, cx: &mut Context<Self>) -> Div {
        self.request_render(sheet.key.clone(), cx);
        let texture = self
            .reader
            .as_ref()
            .and_then(|reader| reader.texture(&sheet.key));
        div()
            .w(px(sheet.width))
            .h(px(sheet.height))
            .flex_shrink_0()
            .overflow_hidden()
            .rounded(metrics::PAPER_RADIUS)
            .bg(if self.settings.invert {
                gpui::black()
            } else {
                gpui::white()
            })
            .border_1()
            .border_color(palette.paper_edge)
            .shadow(vec![BoxShadow {
                color: gpui::black().opacity(0.28),
                offset: point(px(0.0), px(3.0)),
                blur_radius: px(16.0),
                spread_radius: px(0.0),
                inset: false,
            }])
            .when_some(texture, |paper, image| {
                paper.child(img(image).size_full().object_fit(ObjectFit::Fill))
            })
    }

    /// The page's size in scan pixels, turned as the user rotated it.
    fn native_size(&self, index: usize) -> (f32, f32) {
        let Some(reader) = &self.reader else {
            return (as_f32(DEFAULT_PAGE.0), as_f32(DEFAULT_PAGE.1));
        };
        let (mut width, mut height) = reader
            .pages
            .get(index)
            .and_then(|page| self.page_sizes.get(page).copied())
            .filter(|&(width, height)| width > 0 && height > 0)
            .unwrap_or(DEFAULT_PAGE);
        if self.settings.rotation(reader.document.path()) % 2 == 1 {
            std::mem::swap(&mut width, &mut height);
        }
        (as_f32(width), as_f32(height))
    }

    /// Logical pixels per scan pixel for page `index` in `room`.
    fn fitted_scale(&self, index: usize, room: Room, layout: ReaderLayout) -> f32 {
        let (native_width, native_height) = self.native_size(index);
        let zoom = self
            .reader
            .as_ref()
            .map_or(Zoom::FitPage, |reader| reader.zoom);
        let fit_page = (room.width / native_width).min(room.height / native_height);
        match zoom {
            Zoom::Scale(scale) => scale / room.scale_factor,
            // A sideways strip fills the height; "fit width" there would
            // make one page wider than the screen.
            Zoom::FitWidth if layout == ReaderLayout::Horizontal => room.height / native_height,
            Zoom::FitWidth => room.width / native_width,
            Zoom::FitPage => fit_page,
        }
    }

    /// The layout area: the reader's measured size (or the window's,
    /// before the first frame), less the margins.
    fn reader_room(&self, window: &Window) -> Option<Room> {
        let reader = self.reader.as_ref()?;
        let measured = reader.scroll.bounds().size;
        let viewport = window.viewport_size();
        let width = if pixels(measured.width) > 1.0 {
            pixels(measured.width)
        } else {
            pixels(viewport.width - metrics::RAIL)
        };
        let height = if pixels(measured.height) > 1.0 {
            pixels(measured.height)
        } else {
            pixels(viewport.height - metrics::TOP_BAR) - STRIP
        };
        Some(Room {
            width: 2.0f32.mul_add(-PAGE_MARGIN, width).max(80.0),
            height: 2.0f32.mul_add(-PAGE_MARGIN, height).max(80.0),
            scale_factor: window.scale_factor().max(1.0),
        })
    }

    /// Starts rendering `key` unless it is on screen or under way.
    fn request_render(&mut self, key: RenderKey, cx: &mut Context<Self>) {
        let Some(reader) = &mut self.reader else {
            return;
        };
        if reader.has_or_awaits(&key) {
            return;
        }
        reader.await_render(key.clone());
        let cached = reader.decoded(&key.page);
        let job = key.clone();
        let preparation = self.settings.preparation();
        let work = cx
            .background_executor()
            .spawn(async move { render_page(&job, cached, preparation) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| this.finish_render(&key, result, cx))
                .if_alive();
        })
        .detach();
    }

    /// Installs a finished rendering and frees the textures it replaces.
    fn finish_render(
        &mut self,
        key: &RenderKey,
        result: Result<(Arc<Bitmap>, Arc<gpui::RenderImage>), String>,
        cx: &mut Context<Self>,
    ) {
        let Some(reader) = &mut self.reader else {
            return;
        };
        let (bitmap, image) = match result {
            Ok(rendered) => rendered,
            Err(error) => {
                reader.abandon(key);
                reader.error = Some(error.into());
                cx.notify();
                return;
            }
        };
        reader.remember_decoded(key.page.clone(), Arc::clone(&bitmap));
        for freed in reader.install(Rendered {
            key: key.clone(),
            image,
        }) {
            cx.drop_image(freed, None);
        }
        self.page_sizes
            .insert(key.page.clone(), (bitmap.width(), bitmap.height()));
        cx.notify();
    }

    /// Decodes page `index` ahead of time, if it is not in memory yet.
    fn prefetch_page(&self, index: usize, cx: &mut Context<Self>) {
        let Some(reader) = &self.reader else {
            return;
        };
        if let Some(page) = reader.pages.get(index)
            && reader.decoded(page).is_none()
        {
            prefetch(page.clone(), self.settings.preparation(), cx);
        }
    }

    /// The page strip that replaces the status bar in the reader.
    pub(super) fn render_page_strip(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let palette = *self.palette();
        let scale = window.scale_factor();
        let (pages, current) = self.reader.as_ref().map_or_else(
            || (Vec::new(), 0),
            |reader| (reader.pages.clone(), reader.page),
        );
        let mut strip = h_flex().gap_3().px_4().items_center();
        for (index, page) in pages.iter().enumerate() {
            let thumb = self
                .thumbs
                .get(&ThumbKey::new(page.clone(), STRIP_THUMB, scale));
            let selected = index == current;
            strip = strip.child(
                v_flex()
                    .id(("strip", index))
                    .items_center()
                    .gap_0p5()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.go_to_page(index, cx)))
                    .child(selectable(
                        paper(
                            &thumb,
                            px(STRIP_THUMB * PAGE_ASPECT),
                            px(STRIP_THUMB),
                            &palette,
                        ),
                        selected,
                        &palette,
                    ))
                    .child(
                        div()
                            .text_xs()
                            .text_color(if selected {
                                palette.text
                            } else {
                                palette.text_muted
                            })
                            .child(index.saturating_add(1).to_string()),
                    ),
            );
        }
        self.thumbs.pump(cx, |this| &mut this.thumbs);
        let fit = match self.reader.as_ref().map(|reader| reader.zoom) {
            Some(Zoom::FitWidth) => "Fit width".to_owned(),
            Some(Zoom::FitPage) | None => "Fit page".to_owned(),
            Some(Zoom::Scale(_)) => format!("{:.0}%", self.effective_zoom(window) * 100.0),
        };
        h_flex()
            .h(px(STRIP))
            .flex_shrink_0()
            .bg(palette.chrome)
            .border_t_1()
            .border_color(palette.hairline)
            .child(
                div()
                    .id("page-strip")
                    .flex_1()
                    .h_full()
                    .overflow_x_scroll()
                    .flex()
                    .items_center()
                    .child(strip),
            )
            .child(
                div()
                    .px_4()
                    .text_xs()
                    .text_color(palette.text_muted)
                    .child(format!(
                        "{fit} · 200 dpi{}",
                        if self.settings.invert {
                            " · inverted"
                        } else {
                            ""
                        }
                    )),
            )
    }

    /// Current zoom as device pixels per scan pixel (1.0 = 100%).
    pub(crate) fn effective_zoom(&self, window: &Window) -> f32 {
        let Some((room, page)) = self
            .reader_room(window)
            .zip(self.reader.as_ref().map(|reader| reader.page))
        else {
            return 1.0;
        };
        self.fitted_scale(page, room, self.settings.reader_layout) * room.scale_factor
    }

    /// Multiplies the zoom, starting from the fitted scale if needed.
    pub(crate) fn zoom_reader(&mut self, factor: f32, window: &mut Window, cx: &mut Context<Self>) {
        let effective = self.effective_zoom(window);
        if let Some(reader) = &mut self.reader {
            reader.zoom_by(factor, effective);
            cx.notify();
        }
    }

    /// One scan pixel per device pixel.
    pub(crate) fn actual_size(&mut self, cx: &mut Context<Self>) {
        if let Some(reader) = &mut self.reader {
            reader.zoom = Zoom::Scale(1.0);
            cx.notify();
        }
    }

    /// Switches between single page, spread and continuous layouts.
    pub(crate) fn set_reader_layout(&mut self, layout: ReaderLayout, cx: &mut Context<Self>) {
        self.settings.reader_layout = layout;
        self.save_settings();
        if let Some(reader) = &mut self.reader {
            reader.scroll_to_current = true;
        }
        cx.notify();
    }
}

/// A round ◀ / ▶ button over the reader's edge.
fn turn_button(
    id: &'static str,
    icon: IconName,
    delta: isize,
    disabled: bool,
    palette: &Palette,
    cx: &mut Context<Workspace>,
) -> Button {
    Button::new(id)
        .ghost()
        .icon(icon)
        .disabled(disabled)
        .rounded(px(999.0))
        .bg(palette.raised.opacity(0.85))
        .border_1()
        .border_color(palette.hairline)
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.turn_page(delta, cx)))
}

/// `offset` with its scrolling axis moved to `target`.
const fn along(
    offset: gpui::Point<gpui::Pixels>,
    target: f32,
    vertical: bool,
) -> gpui::Point<gpui::Pixels> {
    if vertical {
        point(offset.x, px(target))
    } else {
        point(px(target), offset.y)
    }
}

/// The page at the leading edge of the viewport (the one a jump brings
/// into place): the first page with at least half its slot in view.
fn centre_page(scroll: &gpui::ScrollHandle, pitch: f32, vertical: bool) -> Option<usize> {
    let offset = scroll.offset();
    let size = scroll.bounds().size;
    let (scrolled, extent) = if vertical {
        (-pixels(offset.y), pixels(size.height))
    } else {
        (-pixels(offset.x), pixels(size.width))
    };
    (extent > 1.0).then(|| index_at((scrolled + pitch / 2.0 - PAGE_MARGIN) / pitch))
}

/// A non-negative position in pitches as a page index.
fn index_at(position: f32) -> usize {
    usize::try_from(to_u32(position.max(0.0).floor())).unwrap_or(usize::MAX)
}

/// A page index as `u32` for layout arithmetic.
fn to_u32_index(index: usize) -> u32 {
    u32::try_from(index).unwrap_or(u32::MAX)
}

/// Decodes the following page ahead of time so turning is instant.
fn prefetch(page: PageRef, preparation: Preparation, cx: &mut Context<Workspace>) {
    let target = page.clone();
    let work = cx.background_executor().spawn(async move {
        riffle_library::prepare_page(&target, preparation)
            .ok()
            .map(Arc::new)
    });
    cx.spawn(async move |this, cx| {
        if let Some(bitmap) = work.await {
            this.update(cx, |this, _| {
                this.page_sizes
                    .insert(page.clone(), (bitmap.width(), bitmap.height()));
                if let Some(reader) = &mut this.reader {
                    reader.remember_decoded(page, bitmap);
                }
            })
            .if_alive();
        }
    })
    .detach();
}

/// Decodes (if needed) and renders one page off the UI thread.
fn render_page(
    key: &RenderKey,
    cached: Option<Arc<Bitmap>>,
    preparation: Preparation,
) -> Result<(Arc<Bitmap>, Arc<gpui::RenderImage>), String> {
    let bitmap = match cached {
        Some(bitmap) => bitmap,
        None => Arc::new(
            riffle_library::prepare_page(&key.page, preparation)
                .map_err(|error| error.to_string())?,
        ),
    };
    let sideways = key.quarter_turns % 2 == 1;
    let (box_width, box_height) = if sideways {
        (key.height, key.width)
    } else {
        (key.width, key.height)
    };
    let gray = bitmap.render_gray(box_width, box_height, 1.0);
    let rotated = rotate(&gray, key.quarter_turns);
    let image = to_render_image(
        &rotated,
        Presentation {
            invert: key.invert,
            quarter_turns: 0,
        },
    )
    .ok_or_else(|| "The page could not be prepared for display.".to_owned())?;
    Ok((bitmap, image))
}
