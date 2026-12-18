//! Progressive, bounded thumbnail loading.
//!
//! Views ask for a page preview at a display height while rendering. Misses
//! are queued and rendered on the background executor (at most a few at a
//! time, so scrolling a large folder never floods the CPU), going through
//! the on-disk [`ThumbnailCache`]. Finished textures are kept in memory up
//! to a budget; evicted ones are handed back to GPUI so their GPU atlas
//! space is freed.

use crate::workspace::IfAlive as _;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use gpui::{Context, RenderImage, Window};
use riffle_library::thumbnails::ThumbnailCache;
use riffle_library::{PageRef, Preparation};

use crate::pixels::{Presentation, to_render_image};

/// Rendered heights, in device pixels; requests round up to one of these so
/// slightly different display sizes share cache entries.
const BUCKETS: [u32; 6] = [160, 240, 320, 480, 720, 1080];
const LARGEST_BUCKET: u32 = 1080;
/// Background renders in flight at once.
const MAX_IN_FLIGHT: usize = 4;
/// Textures kept in memory before the oldest are released.
const MAX_TEXTURES: usize = 400;

/// What a view needs to draw a preview.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct ThumbKey {
    /// The page.
    pub(crate) page: PageRef,
    /// Bucketed height in device pixels.
    pub(crate) height: u32,
}

impl ThumbKey {
    /// A key for showing `page` at `logical_height` on a display with
    /// `scale_factor` device pixels per logical pixel.
    #[must_use]
    pub(crate) fn new(page: PageRef, logical_height: f32, scale_factor: f32) -> Self {
        let wanted = logical_height * scale_factor.max(1.0);
        let height = BUCKETS
            .iter()
            .copied()
            .find(|&bucket| bucket_fits(bucket, wanted))
            .unwrap_or(LARGEST_BUCKET);
        Self { page, height }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "bucket heights are small integers"
)]
fn bucket_fits(bucket: u32, wanted: f32) -> bool {
    bucket as f32 >= wanted
}

/// Load state of one preview.
#[derive(Debug, Clone)]
pub(crate) enum Thumb {
    /// Queued or rendering.
    Loading,
    /// Ready to draw.
    Ready(Arc<RenderImage>),
    /// The page could not be decoded.
    Failed,
}

/// Owns preview textures for a view of type `V`.
#[derive(Debug)]
pub(crate) struct ThumbStore {
    cache: ThumbnailCache,
    preparation: Preparation,
    entries: HashMap<ThumbKey, Thumb>,
    /// Ready keys in insertion order, oldest first, for eviction.
    order: VecDeque<ThumbKey>,
    queue: VecDeque<ThumbKey>,
    in_flight: usize,
}

impl ThumbStore {
    /// A store backed by `cache`.
    #[must_use]
    pub(crate) fn new(cache: ThumbnailCache, preparation: Preparation) -> Self {
        Self {
            cache,
            preparation,
            entries: HashMap::new(),
            order: VecDeque::new(),
            queue: VecDeque::new(),
            in_flight: 0,
        }
    }

    /// The on-disk cache.
    #[must_use]
    pub(crate) const fn cache(&self) -> &ThumbnailCache {
        &self.cache
    }

    /// Changes how pages are prepared; call [`ThumbStore::clear`] after.
    pub(crate) const fn set_preparation(&mut self, preparation: Preparation) {
        self.preparation = preparation;
    }

    /// Returns the preview's state, queueing a render on first request.
    pub(crate) fn get(&mut self, key: &ThumbKey) -> Thumb {
        if let Some(thumb) = self.entries.get(key) {
            return thumb.clone();
        }
        self.entries.insert(key.clone(), Thumb::Loading);
        self.queue.push_back(key.clone());
        Thumb::Loading
    }

    /// Starts queued renders up to the concurrency limit. `owner` maps the
    /// view to its store so finished renders can be delivered.
    pub(crate) fn pump<V: 'static>(&mut self, cx: &mut Context<V>, owner: fn(&mut V) -> &mut Self) {
        while self.in_flight < MAX_IN_FLIGHT {
            let Some(key) = self.queue.pop_front() else {
                break;
            };
            self.in_flight = self.in_flight.saturating_add(1);
            let cache = self.cache.clone();
            let request = key.clone();
            let preparation = self.preparation;
            let render = cx.background_executor().spawn(async move {
                cache
                    .get_or_render(&request.page, request.height, preparation)
                    .ok()
                    .and_then(|gray| to_render_image(&gray, Presentation::default()))
            });
            cx.spawn(async move |view, cx| {
                let image = render.await;
                view.update(cx, |view, cx| {
                    let store = owner(view);
                    store.in_flight = store.in_flight.saturating_sub(1);
                    store.finish(key, image, cx);
                    store.pump(cx, owner);
                    cx.notify();
                })
                .if_alive();
            })
            .detach();
        }
    }

    fn finish<V: 'static>(
        &mut self,
        key: ThumbKey,
        image: Option<Arc<RenderImage>>,
        cx: &mut Context<V>,
    ) {
        let Some(image) = image else {
            self.entries.insert(key, Thumb::Failed);
            return;
        };
        self.entries.insert(key.clone(), Thumb::Ready(image));
        self.order.push_back(key);
        while self.order.len() > MAX_TEXTURES {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if let Some(Thumb::Ready(texture)) = self.entries.remove(&oldest) {
                cx.drop_image(texture, None);
            }
        }
    }

    /// Forgets every preview (e.g. after clearing the disk cache), freeing
    /// their GPU textures.
    pub(crate) fn clear(&mut self, window: &mut Window, cx: &mut gpui::App) {
        #[expect(
            clippy::iter_over_hash_type,
            reason = "releasing every texture; order is irrelevant"
        )]
        for (_, thumb) in self.entries.drain() {
            if let Thumb::Ready(texture) = thumb {
                cx.drop_image(texture, Some(window));
            }
        }
        self.order.clear();
        self.queue.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::ThumbKey;
    use riffle_library::PageRef;
    use std::path::PathBuf;

    fn page() -> PageRef {
        PageRef {
            path: PathBuf::from("a.001"),
            index: 0,
        }
    }

    #[test]
    fn heights_round_up_to_buckets() {
        assert_eq!(ThumbKey::new(page(), 100.0, 1.0).height, 160);
        assert_eq!(ThumbKey::new(page(), 200.0, 1.5).height, 320);
        assert_eq!(ThumbKey::new(page(), 5000.0, 2.0).height, 1080);
    }
}
