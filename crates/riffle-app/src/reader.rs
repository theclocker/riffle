//! Reader state: which page is current, how pages are zoomed, and the
//! rendered textures of the pages on screen. Rendering itself is driven by
//! the reader view, which may show one page, a two-page spread or a
//! continuous strip of pages.

use std::collections::VecDeque;
use std::sync::Arc;

use gpui::{RenderImage, ScrollHandle, SharedString};
use riffle_fax::Bitmap;
use riffle_library::settings::{FitMode, ReaderLayout};
use riffle_library::{Document, PageRef};

/// Decoded pages kept in memory for instant back-and-forth turns.
const DECODED_PAGES: usize = 6;
/// Page textures kept on the GPU (a continuous view shows several).
const TEXTURES: usize = 12;
/// Zoom limits as device pixels per scan pixel.
const MIN_SCALE: f32 = 0.1;
const MAX_SCALE: f32 = 4.0;

/// How the page is sized in the viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Zoom {
    /// The whole page is visible.
    FitPage,
    /// The page fills the viewport width.
    FitWidth,
    /// Device pixels per scan pixel (1.0 = "100%").
    Scale(f32),
}

impl From<FitMode> for Zoom {
    fn from(fit: FitMode) -> Self {
        match fit {
            FitMode::Page => Self::FitPage,
            FitMode::Width => Self::FitWidth,
        }
    }
}

/// Identifies one rendering of a page.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RenderKey {
    /// The page.
    pub(crate) page: PageRef,
    /// Output width in device pixels.
    pub(crate) width: u32,
    /// Output height in device pixels.
    pub(crate) height: u32,
    /// Clockwise quarter turns.
    pub(crate) quarter_turns: u8,
    /// Night inversion.
    pub(crate) invert: bool,
}

/// A texture on screen and what it shows.
#[derive(Debug, Clone)]
pub(crate) struct Rendered {
    /// What was rendered.
    pub(crate) key: RenderKey,
    /// The texture.
    pub(crate) image: Arc<RenderImage>,
}

/// Everything the reader screen shows.
#[derive(Debug)]
pub(crate) struct ReaderState {
    /// The open document.
    pub(crate) document: Document,
    /// Its pages, once listed.
    pub(crate) pages: Vec<PageRef>,
    /// Zero-based current page.
    pub(crate) page: usize,
    /// Current zoom.
    pub(crate) zoom: Zoom,
    /// A problem listing or decoding pages.
    pub(crate) error: Option<SharedString>,
    /// Textures of recently drawn pages, most recent last.
    shown: Vec<Rendered>,
    /// Renderings under way.
    pending: Vec<RenderKey>,
    /// Set when the current page changed by command, so a continuous view
    /// scrolls it into place on the next frame.
    pub(crate) scroll_to_current: bool,
    /// Frames spent bringing the current page into place; layout may clamp
    /// the first attempts until the pages have been measured.
    pub(crate) scroll_attempts: u8,
    /// Recently decoded pages, most recent last.
    decoded: VecDeque<(PageRef, Arc<Bitmap>)>,
    /// Scroll position when zoomed beyond the viewport.
    pub(crate) scroll: ScrollHandle,
    requested_page: usize,
}

impl ReaderState {
    /// Opens `document`; pages are listed asynchronously.
    #[must_use]
    pub(crate) fn new(document: Document, page: usize, fit: FitMode) -> Self {
        Self {
            document,
            pages: Vec::new(),
            page: 0,
            zoom: Zoom::from(fit),
            error: None,
            shown: Vec::new(),
            pending: Vec::new(),
            scroll_to_current: true,
            scroll_attempts: 0,
            decoded: VecDeque::new(),
            scroll: ScrollHandle::new(),
            requested_page: page,
        }
    }

    /// Starts at `page` once the page list arrives (or now, if it has).
    pub(crate) fn go_to_on_load(&mut self, page: usize) {
        self.requested_page = page;
        if !self.pages.is_empty() {
            self.page = page.min(self.pages.len().saturating_sub(1));
        }
    }

    /// Installs the listed pages, clamping the starting page.
    pub(crate) fn set_pages(&mut self, pages: Vec<PageRef>) {
        self.page = self.requested_page.min(pages.len().saturating_sub(1));
        self.pages = pages;
    }

    /// The current page reference.
    #[must_use]
    pub(crate) fn current(&self) -> Option<&PageRef> {
        self.pages.get(self.page)
    }

    /// Turns by `delta` steps (a step is two pages in a spread); returns
    /// whether the page changed.
    pub(crate) fn turn(&mut self, delta: isize, layout: ReaderLayout) -> bool {
        let last = self.pages.len().saturating_sub(1);
        let step = if layout == ReaderLayout::Spread { 2 } else { 1 };
        let start = spread_start(self.page, layout);
        let next = start
            .saturating_add_signed(delta.saturating_mul(step))
            .min(last);
        self.go_to(spread_start(next, layout))
    }

    /// The pages a paged view shows: the current one, or the spread that
    /// holds it.
    #[must_use]
    pub(crate) fn visible_pages(&self, layout: ReaderLayout) -> Vec<usize> {
        let start = spread_start(self.page, layout);
        let count = if layout == ReaderLayout::Spread { 2 } else { 1 };
        (start..start.saturating_add(count))
            .filter(|index| *index < self.pages.len())
            .collect()
    }

    /// Jumps to `page`; returns whether the page changed.
    pub(crate) const fn go_to(&mut self, page: usize) -> bool {
        if page == self.page || page >= self.pages.len() {
            return false;
        }
        self.page = page;
        self.scroll_to_current = true;
        self.scroll_attempts = 0;
        true
    }

    /// Records the page a continuous view has scrolled to, without moving.
    pub(crate) fn follow_scroll(&mut self, page: usize) -> bool {
        let page = page.min(self.pages.len().saturating_sub(1));
        let changed = page != self.page;
        self.page = page;
        changed
    }

    /// The best texture for `page`: the exact rendering when available,
    /// otherwise the latest one of that page (drawn scaled until the exact
    /// one arrives, so zooming never flashes).
    #[must_use]
    pub(crate) fn texture(&self, key: &RenderKey) -> Option<Arc<RenderImage>> {
        self.shown
            .iter()
            .rev()
            .find(|shown| shown.key == *key)
            .or_else(|| {
                self.shown
                    .iter()
                    .rev()
                    .find(|shown| shown.key.page == key.page)
            })
            .map(|shown| Arc::clone(&shown.image))
    }

    /// Whether `key` is on screen already or being rendered.
    #[must_use]
    pub(crate) fn has_or_awaits(&self, key: &RenderKey) -> bool {
        self.pending.contains(key) || self.shown.iter().any(|shown| shown.key == *key)
    }

    /// Notes that `key` is being rendered.
    pub(crate) fn await_render(&mut self, key: RenderKey) {
        self.pending.push(key);
    }

    /// Installs a finished rendering. Older textures of the same page, and
    /// the oldest beyond the budget, are returned for the caller to free.
    pub(crate) fn install(&mut self, rendered: Rendered) -> Vec<Arc<RenderImage>> {
        self.pending.retain(|key| *key != rendered.key);
        let mut freed = Vec::new();
        let page = rendered.key.page.clone();
        self.shown.retain(|shown| {
            let keep = shown.key.page != page;
            if !keep {
                freed.push(Arc::clone(&shown.image));
            }
            keep
        });
        self.shown.push(rendered);
        while self.shown.len() > TEXTURES {
            let oldest = self.shown.remove(0);
            freed.push(oldest.image);
        }
        freed
    }

    /// Forgets a rendering that failed or is no longer wanted.
    pub(crate) fn abandon(&mut self, key: &RenderKey) {
        self.pending.retain(|pending| pending != key);
    }

    /// Multiplies the zoom by `factor`, starting from the effective scale
    /// when a fit mode was active.
    pub(crate) fn zoom_by(&mut self, factor: f32, effective_scale: f32) {
        let base = match self.zoom {
            Zoom::Scale(scale) => scale,
            Zoom::FitPage | Zoom::FitWidth => effective_scale,
        };
        self.zoom = Zoom::Scale((base * factor).clamp(MIN_SCALE, MAX_SCALE));
    }

    /// A decoded page, if still in memory.
    #[must_use]
    pub(crate) fn decoded(&self, page: &PageRef) -> Option<Arc<Bitmap>> {
        self.decoded
            .iter()
            .find(|(cached, _)| cached == page)
            .map(|(_, bitmap)| Arc::clone(bitmap))
    }

    /// Remembers a decoded page, evicting the oldest beyond the budget.
    pub(crate) fn remember_decoded(&mut self, page: PageRef, bitmap: Arc<Bitmap>) {
        self.decoded.retain(|(cached, _)| *cached != page);
        self.decoded.push_back((page, bitmap));
        while self.decoded.len() > DECODED_PAGES {
            self.decoded.pop_front();
        }
    }

    /// Drops decoded pages and the shown texture key so the page is
    /// prepared and rendered again (after a cleanup setting changes).
    pub(crate) fn forget_rendering(&mut self) {
        self.decoded.clear();
        self.pending.clear();
        for shown in &mut self.shown {
            shown.key.width = 0;
        }
    }

    /// "3 / 7"-style position.
    #[must_use]
    pub(crate) fn position_label(&self) -> String {
        if self.pages.is_empty() {
            return "– / –".to_owned();
        }
        format!("{} / {}", self.page.saturating_add(1), self.pages.len())
    }
}

/// The first page of the spread holding `page` (spreads pair 1–2, 3–4, …).
const fn spread_start(page: usize, layout: ReaderLayout) -> usize {
    if matches!(layout, ReaderLayout::Spread) {
        page - page % 2
    } else {
        page
    }
}

#[cfg(test)]
mod tests {
    use super::{ReaderState, Zoom};
    use riffle_library::settings::{FitMode, ReaderLayout};
    use riffle_library::{Document, PageRef};
    use std::path::PathBuf;

    fn reader(pages: usize, start: usize) -> ReaderState {
        let samples = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/1.001");
        let document = Document::from_file(&samples).unwrap();
        let mut state = ReaderState::new(document, start, FitMode::Page);
        state.set_pages(
            (0..pages)
                .map(|index| PageRef {
                    path: PathBuf::from("x.dcx"),
                    index,
                })
                .collect(),
        );
        state
    }

    #[test]
    fn start_page_is_clamped_and_turns_stay_in_range() {
        let mut state = reader(3, 10);
        assert_eq!(state.page, 2);
        assert!(!state.turn(1, ReaderLayout::Single));
        assert!(state.turn(-5, ReaderLayout::Single));
        assert_eq!(state.page, 0);
        assert_eq!(state.position_label(), "1 / 3");
    }

    #[test]
    fn spreads_turn_two_pages_at_a_time() {
        let mut state = reader(5, 3);
        assert_eq!(state.visible_pages(ReaderLayout::Spread), vec![2, 3]);
        assert!(state.turn(1, ReaderLayout::Spread));
        assert_eq!(state.page, 4);
        // The last spread has one page.
        assert_eq!(state.visible_pages(ReaderLayout::Spread), vec![4]);
        assert!(!state.turn(1, ReaderLayout::Spread));
        assert!(state.turn(-1, ReaderLayout::Spread));
        assert_eq!(state.page, 2);
        assert_eq!(state.visible_pages(ReaderLayout::Single), vec![2]);
    }

    #[test]
    fn textures_replace_older_renders_of_the_same_page() {
        use super::{RenderKey, Rendered};
        use std::sync::Arc;
        let mut state = reader(2, 0);
        let pages = state.pages.clone();
        let key = |index: usize, width: u32| RenderKey {
            page: pages[index].clone(),
            width,
            height: width,
            quarter_turns: 0,
            invert: false,
        };
        let image = || Arc::new(gpui::RenderImage::new(Vec::new()));
        let (small, large, other) = (key(0, 10), key(0, 20), key(1, 10));
        state.await_render(small.clone());
        assert!(state.has_or_awaits(&small));
        let freed = state.install(Rendered {
            key: small.clone(),
            image: image(),
        });
        assert_eq!(freed.len(), 0);
        // Until the large one arrives, the small one stands in.
        assert!(state.texture(&large).is_some());
        let freed = state.install(Rendered {
            key: large.clone(),
            image: image(),
        });
        assert_eq!(freed.len(), 1);
        assert!(!state.has_or_awaits(&small) && state.has_or_awaits(&large));
        assert!(state.texture(&other).is_none());
    }

    #[test]
    fn zoom_starts_from_the_fitted_scale_and_is_bounded() {
        let mut state = reader(1, 0);
        state.zoom_by(2.0, 0.4);
        assert_eq!(state.zoom, Zoom::Scale(0.8));
        state.zoom_by(100.0, 0.0);
        assert_eq!(state.zoom, Zoom::Scale(4.0));
    }
}
