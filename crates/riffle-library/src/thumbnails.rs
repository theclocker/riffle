//! On-disk cache of rendered page previews.
//!
//! Decoding a full fax page takes milliseconds, but a folder of hundreds of
//! pages adds up, so rendered grayscale previews are stored as PNG files in
//! the user's cache directory. Entries are keyed by the page's path, index,
//! size, modification time and the requested height, so editing or
//! replacing a scan invalidates its thumbnail automatically. The cache
//! never writes next to the user's files (unlike the original app).

use std::io::{BufReader, BufWriter, Cursor};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use riffle_fax::GrayImage;

use crate::document::{PageRef, Preparation, prepare_page};

/// Version of the preview rendering, part of every cache key.
const CACHE_VERSION: u8 = 4;
use crate::error::LibraryError;

/// Width-to-height ratio of the box a thumbnail is fitted into; wide enough
/// for a landscape scan, the right shape for an A4 portrait page.
const BOX_ASPECT: f64 = 0.75;

/// A directory of cached previews.
#[derive(Debug, Clone)]
pub struct ThumbnailCache {
    directory: PathBuf,
}

impl ThumbnailCache {
    /// Uses (and lazily creates) `directory` for cache files.
    #[must_use]
    pub const fn new(directory: PathBuf) -> Self {
        Self { directory }
    }

    /// The cache directory.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the preview of `page` fitted to `height` pixels, rendering
    /// and caching it on a miss. A damaged cache entry is re-rendered.
    ///
    /// # Errors
    /// The page cannot be read or decoded.
    pub fn get_or_render(
        &self,
        page: &PageRef,
        height: u32,
        preparation: Preparation,
    ) -> Result<GrayImage, LibraryError> {
        let entry = self.entry_path(page, height, preparation);
        if let Some(entry) = &entry
            && let Ok(image) = read_png(entry)
        {
            return Ok(image);
        }
        let image = render_preview(page, box_width(height), height, preparation)?;
        if let Some(entry) = entry {
            // A failed write only costs a re-render next time.
            let _cache_write = self.store(&entry, &image);
        }
        Ok(image)
    }

    /// Deletes every cached preview, returning the bytes freed.
    ///
    /// # Errors
    /// The cache directory exists but cannot be listed.
    pub fn clear(&self) -> Result<u64, LibraryError> {
        let entries = match std::fs::read_dir(&self.directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(source) => return Err(LibraryError::io("listing", &self.directory, source)),
        };
        let mut freed = 0_u64;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "png") {
                let size = entry.metadata().map_or(0, |meta| meta.len());
                if std::fs::remove_file(&path).is_ok() {
                    freed = freed.saturating_add(size);
                }
            }
        }
        Ok(freed)
    }

    /// Total size of the cache in bytes.
    #[must_use]
    pub fn size_on_disk(&self) -> u64 {
        std::fs::read_dir(&self.directory).map_or(0, |entries| {
            entries
                .flatten()
                .filter_map(|entry| entry.metadata().ok())
                .map(|meta| meta.len())
                .sum()
        })
    }

    fn entry_path(&self, page: &PageRef, height: u32, preparation: Preparation) -> Option<PathBuf> {
        let metadata = std::fs::metadata(&page.path).ok()?;
        let modified = metadata
            .modified()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos();
        let mut hasher = Fnv1a::default();
        hasher.write(page.path.to_string_lossy().as_bytes());
        hasher.write(&page.index.to_le_bytes());
        hasher.write(&metadata.len().to_le_bytes());
        hasher.write(&modified.to_le_bytes());
        hasher.write(&height.to_le_bytes());
        // Bump when the rendering changes, so stale previews are not reused.
        hasher.write(&[CACHE_VERSION, preparation.code()]);
        Some(self.directory.join(format!("{:016x}.png", hasher.finish())))
    }

    fn store(&self, entry: &Path, image: &GrayImage) -> Result<(), LibraryError> {
        std::fs::create_dir_all(&self.directory)
            .map_err(|source| LibraryError::io("creating", &self.directory, source))?;
        let temporary = entry.with_extension("tmp");
        write_png(&temporary, image)?;
        std::fs::rename(&temporary, entry)
            .map_err(|source| LibraryError::io("replacing", entry, source))
    }
}

/// Decodes `page` and renders it into a `max_width` x `max_height` box.
///
/// # Errors
/// The page cannot be read or decoded.
pub fn render_preview(
    page: &PageRef,
    max_width: u32,
    max_height: u32,
    preparation: Preparation,
) -> Result<GrayImage, LibraryError> {
    let bitmap = prepare_page(page, preparation)?;
    // Every supported format stores square 200 dpi pixels.
    Ok(bitmap.render_gray(max_width, max_height, 1.0))
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a thumbnail height is a small positive number"
)]
fn box_width(height: u32) -> u32 {
    (f64::from(height) * BOX_ASPECT).round().max(1.0) as u32
}

/// Encodes an 8-bit grayscale PNG into memory (used for writing the cache
/// and for exporting previews).
///
/// # Errors
/// The image dimensions do not match its pixel data.
pub fn encode_png(image: &GrayImage) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(Cursor::new(&mut bytes), image.width, image.height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
        writer
            .write_image_data(&image.pixels)
            .map_err(|error| error.to_string())?;
    }
    Ok(bytes)
}

fn write_png(path: &Path, image: &GrayImage) -> Result<(), LibraryError> {
    let bytes = encode_png(image).map_err(|message| LibraryError::Thumbnail {
        path: path.to_path_buf(),
        message,
    })?;
    let file =
        std::fs::File::create(path).map_err(|source| LibraryError::io("creating", path, source))?;
    std::io::Write::write_all(&mut BufWriter::new(file), &bytes)
        .map_err(|source| LibraryError::io("writing", path, source))
}

fn read_png(path: &Path) -> Result<GrayImage, LibraryError> {
    let failure = |message: String| LibraryError::Thumbnail {
        path: path.to_path_buf(),
        message,
    };
    let file =
        std::fs::File::open(path).map_err(|source| LibraryError::io("opening", path, source))?;
    let mut reader = png::Decoder::new(BufReader::new(file))
        .read_info()
        .map_err(|error| failure(error.to_string()))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| failure("image too large".to_owned()))?;
    let mut pixels = vec![0_u8; size];
    let info = reader
        .next_frame(&mut pixels)
        .map_err(|error| failure(error.to_string()))?;
    if info.color_type != png::ColorType::Grayscale || info.bit_depth != png::BitDepth::Eight {
        return Err(failure("unexpected pixel format".to_owned()));
    }
    pixels.truncate(info.buffer_size());
    Ok(GrayImage {
        width: info.width,
        height: info.height,
        pixels,
    })
}

/// 64-bit FNV-1a: tiny, dependency-free and stable across Rust releases
/// (unlike `DefaultHasher`), which keeps cache keys valid between versions.
#[derive(Debug)]
struct Fnv1a(u64);

impl Default for Fnv1a {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv1a {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }

    const fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::{Fnv1a, ThumbnailCache, encode_png, read_png};
    use crate::document::PageRef;
    use crate::document::Preparation;
    use riffle_fax::GrayImage;
    use std::path::PathBuf;

    fn sample() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/1.001")
    }

    #[test]
    fn fnv_matches_reference_vectors() {
        let mut hasher = Fnv1a::default();
        hasher.write(b"a");
        assert_eq!(hasher.finish(), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn png_round_trip() {
        let directory = tempfile::tempdir().unwrap();
        let image = GrayImage {
            width: 3,
            height: 2,
            pixels: vec![0, 50, 100, 150, 200, 255],
        };
        let path = directory.path().join("x.png");
        std::fs::write(&path, encode_png(&image).unwrap()).unwrap();
        assert_eq!(read_png(&path).unwrap(), image);
    }

    #[test]
    fn renders_then_serves_from_cache() {
        if !std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/1.001"))
            .exists()
        {
            return;
        }
        let directory = tempfile::tempdir().unwrap();
        let cache = ThumbnailCache::new(directory.path().join("thumbs"));
        let page = PageRef {
            path: sample(),
            index: 0,
        };
        let first = cache
            .get_or_render(&page, 200, Preparation::ORIGINAL)
            .unwrap();
        assert_eq!(first.height, 200);
        assert!(
            first.width < 150 && first.width > 100,
            "A4-ish portrait: {}",
            first.width
        );
        assert!(cache.size_on_disk() > 0);
        let second = cache
            .get_or_render(&page, 200, Preparation::ORIGINAL)
            .unwrap();
        assert_eq!(first, second);
        let cleaned = cache
            .get_or_render(&page, 200, Preparation::CLEANED)
            .unwrap();
        assert_ne!(cleaned, first, "trimming changes the preview");
        assert!(cache.clear().unwrap() > 0);
        assert_eq!(cache.size_on_disk(), 0);
    }
}
