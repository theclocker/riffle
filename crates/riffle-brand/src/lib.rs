//! Riffle's brand: the logo artwork drawn pixel-perfect, and the bundled
//! Figtree fonts. Shared by the app and its installer.
//!
//! # Artwork
//!
//! `img()` on an SVG rasterizes it at twice its view-box size (hundreds of
//! pixels for these traced artworks) and lets the GPU shrink that texture
//! without mipmaps, which turns a 32 px logo jagged and soft. Here each SVG is
//! drawn at the window's pixel size with its outlines snapped to whole pixels
//! (see [`snap`]), so the texture lands 1:1 on the screen with edges as
//! hard as hinted text. Renders are cached per artwork and size, and dropped
//! when the display scale changes, such as after moving to another monitor.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use gpui::{
    AnyElement, App, IntoElement, RenderImage, Styled as _, Window, div, img, px,
    swap_rgba_pa_to_bgra,
};
use image::{Frame, RgbaImage};

pub mod snap;

/// A piece of brand artwork.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Artwork {
    /// The dog-eared page whose corner is a pick. A white-page variant of
    /// `docs/design/logo/final/symbol.svg` that holds up on the tinted chrome.
    Mark,
    /// The "riffle" lettering with its pick-shaped dot.
    Lettering,
    /// Mark and lettering side by side, as designed.
    Lockup,
}

impl Artwork {
    const fn svg(self) -> &'static [u8] {
        match self {
            Self::Mark => include_bytes!("../assets/brand/symbol.svg"),
            Self::Lettering => include_bytes!("../assets/brand/wordmark.svg"),
            Self::Lockup => include_bytes!("../assets/brand/lockup.svg"),
        }
    }

    /// Width over height of the artwork's view box.
    const fn aspect(self) -> f32 {
        match self {
            Self::Mark => 1.0,
            Self::Lettering => 1093.6 / 378.3,
            Self::Lockup => 1649.6 / 545.3,
        }
    }
}

/// Renders for one display scale, by artwork and device size.
struct Cache {
    scale: f32,
    rasters: HashMap<(Artwork, u16, u16), Option<Arc<RenderImage>>>,
}

thread_local! {
    /// gpui renders on the main thread only, so one cache per thread is one cache.
    static CACHE: RefCell<Option<Cache>> = const { RefCell::new(None) };
}

/// The UI typeface, registered by [`load_fonts`].
pub const FONT: &str = "Figtree";

/// Registers the bundled Figtree weights (SIL OFL 1.1, see
/// `assets/fonts/OFL.txt`) so the UI looks the same on every platform.
pub fn load_fonts(cx: &App) {
    let fonts: Vec<std::borrow::Cow<'static, [u8]>> = vec![
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Figtree-Regular.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Figtree-Medium.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Figtree-SemiBold.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Figtree-Bold.ttf")),
        std::borrow::Cow::Borrowed(include_bytes!("../assets/fonts/Figtree-ExtraBold.ttf")),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::error!(%error, "could not load the bundled Figtree fonts; using the system font");
    }
}

/// `which` at `height` logical pixels (width follows its aspect), drawn 1:1.
/// An empty element of the same size stands in if rendering fails.
pub fn artwork(which: Artwork, height: f32, window: &mut Window, cx: &mut App) -> AnyElement {
    let scale = window.scale_factor();
    let device_height = device_pixels(height, scale);
    let device_width = device_pixels(height * which.aspect(), scale);
    let raster = cached(which, device_width, device_height, window, cx);
    let (shown_width, shown_height) = (
        px(f32::from(device_width) / scale),
        px(f32::from(device_height) / scale),
    );
    match raster {
        Some(image) => img(image).w(shown_width).h(shown_height).into_any_element(),
        None => div().w(shown_width).h(shown_height).into_any_element(),
    }
}

/// The render for this size, made on first use; clears the cache (and frees
/// its textures) when the display scale changes.
fn cached(
    which: Artwork,
    width: u16,
    height: u16,
    window: &mut Window,
    cx: &mut App,
) -> Option<Arc<RenderImage>> {
    let scale = window.scale_factor();
    let expired = CACHE.with_borrow_mut(|slot| match slot {
        Some(cache) if cache.scale.eq(&scale) => Vec::new(),
        _ => slot
            .replace(Cache {
                scale,
                rasters: HashMap::new(),
            })
            .map_or_else(Vec::new, |old| {
                old.rasters.into_values().flatten().collect()
            }),
    });
    for image in expired {
        cx.drop_image(image, Some(window));
    }
    CACHE.with_borrow_mut(|slot| {
        let cache = slot.as_mut()?;
        cache
            .rasters
            .entry((which, width, height))
            .or_insert_with(|| rasterize(which.svg(), width, height))
            .clone()
    })
}

/// Renders SVG bytes at an exact size with outlines snapped to the pixel
/// grid; `None` (and a log line) on failure.
fn rasterize(bytes: &[u8], width: u16, height: u16) -> Option<Arc<RenderImage>> {
    let pixmap = match snap::rasterize(bytes, u32::from(width), u32::from(height)) {
        Ok(pixmap) => pixmap,
        Err(error) => {
            tracing::warn!(%error, "could not render the brand artwork");
            return None;
        }
    };
    let (pixel_width, pixel_height) = (pixmap.width(), pixmap.height());
    let mut buffer = RgbaImage::from_raw(pixel_width, pixel_height, pixmap.take())?;
    // tiny-skia writes premultiplied RGBA; gpui wants straight BGRA.
    for pixel in buffer.as_chunks_mut::<4>().0 {
        swap_rgba_pa_to_bgra(pixel);
    }
    Some(Arc::new(RenderImage::new(vec![Frame::new(buffer)])))
}

/// A logical length in whole device pixels, at least one.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 1..=4096 before the cast"
)]
fn device_pixels(logical: f32, scale: f32) -> u16 {
    (logical * scale).round().clamp(1.0, 4096.0) as u16
}

#[cfg(test)]
mod tests {
    use super::{Artwork, device_pixels};

    #[test]
    fn device_pixels_round_and_clamp() {
        assert_eq!(device_pixels(32.0, 1.0), 32);
        assert_eq!(device_pixels(32.0, 1.5), 48);
        assert_eq!(device_pixels(24.0, 1.25), 30);
        assert_eq!(device_pixels(0.0, 2.0), 1);
        assert_eq!(device_pixels(1e9, 2.0), 4096);
    }

    #[test]
    fn every_artwork_renders() {
        for which in [Artwork::Mark, Artwork::Lettering, Artwork::Lockup] {
            let width = device_pixels(40.0 * which.aspect(), 1.0);
            assert!(
                super::rasterize(which.svg(), width, 40).is_some(),
                "{which:?}"
            );
        }
    }
}
