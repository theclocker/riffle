//! Runs the page analysis on the real scanned pages in `samples/`.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use riffle_fax::{Bitmap, FaxDocument, Rect};
use riffle_scan::{Orientation, analyze_page, content_bounds, detect_orientation};

/// Samples 2, 4 and 6 were scanned rotated by 180 degrees.
const UPSIDE_DOWN: [u32; 3] = [2, 4, 6];

/// The sample scans are private and stay out of the public repository;
/// these tests run only where `samples/` exists.
fn have_samples() -> bool {
    std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/1.001")).exists()
}

#[cfg(test)]
fn load(index: u32) -> Bitmap {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../samples/{index}.001"));
    let bytes = std::fs::read(&path).unwrap();
    FaxDocument::parse(&bytes)
        .unwrap()
        .decode_page(0)
        .unwrap()
        .bitmap
}

#[cfg(test)]
fn expected_orientation(index: u32) -> Orientation {
    if UPSIDE_DOWN.contains(&index) {
        Orientation::UpsideDown
    } else {
        Orientation::Upright
    }
}

#[test]
fn content_box_excludes_borders_and_covers_the_text() {
    if !have_samples() {
        return;
    }
    for index in 1..=7 {
        let page = load(index);
        let content = content_bounds(&page);
        let inner = Rect::new(1, 1, page.width() - 2, page.height() - 2);
        assert!(
            inner.contains_rect(content),
            "sample {index}: {content:?} touches the page edge"
        );
        // The scanner bars and lid shadows are at least ~100 px thick.
        assert!(
            content.width <= page.width() - 100 && content.height <= page.height() - 100,
            "sample {index}: {content:?} does not exclude the borders"
        );
        // The main text block of every sample lies inside this box.
        let main_text = Rect::new(64, 128, 1344, 2016);
        assert!(
            content.contains_rect(main_text),
            "sample {index}: {content:?} clips the text"
        );
        // Nearly all ink outside the box belongs to the borders, which are
        // dense; the box itself must hold most of the page's non-border ink.
        let cropped = page.crop(content).unwrap();
        assert!(
            cropped.black_pixel_count() > 100_000,
            "sample {index}: box holds too little ink"
        );
    }
}

#[test]
fn orientation_matches_how_each_sample_was_scanned() {
    if !have_samples() {
        return;
    }
    let mut wrong = Vec::new();
    for index in 1..=7 {
        let page = load(index);
        let found = detect_orientation(&page, content_bounds(&page));
        if found != expected_orientation(index) {
            wrong.push((index, found));
        }
    }
    assert!(
        wrong.is_empty(),
        "misdetected samples (index, found): {wrong:?}"
    );
}

#[test]
fn rotating_a_sample_flips_its_orientation() {
    if !have_samples() {
        return;
    }
    for index in [1, 2] {
        let page = load(index).rotate_180();
        let found = detect_orientation(&page, content_bounds(&page));
        let expected = match expected_orientation(index) {
            Orientation::Upright => Orientation::UpsideDown,
            _ => Orientation::Upright,
        };
        assert_eq!(found, expected, "sample {index} turned by 180 degrees");
    }
}

#[test]
#[expect(
    clippy::print_stderr,
    reason = "per-page results and timings for `--nocapture` runs"
)]
fn analyze_page_is_fast_and_consistent() {
    if !have_samples() {
        return;
    }
    let mut slowest = Duration::ZERO;
    for index in 1..=7 {
        let page = load(index);
        let geometry = analyze_page(&page);
        let mut times = Vec::new();
        for _ in 0..5 {
            let start = Instant::now();
            let again = analyze_page(&page);
            times.push(start.elapsed());
            assert_eq!(again, geometry, "sample {index}: analysis is deterministic");
        }
        times.sort_unstable();
        slowest = slowest.max(times[times.len() / 2]);
        let skew = geometry
            .skew
            .unwrap_or_else(|| panic!("sample {index}: no skew found"));
        assert!(
            skew.degrees.abs() < 2.0 && skew.confidence >= 2.0,
            "sample {index}: {skew:?}"
        );
        assert_eq!(
            geometry.orientation,
            expected_orientation(index),
            "sample {index}"
        );
        eprintln!(
            "sample {index}: {geometry:?}, median {:?}",
            times[times.len() / 2]
        );
    }
    // Timing is only meaningful with optimisations (`cargo test --release`).
    if !cfg!(debug_assertions) {
        assert!(
            slowest < Duration::from_millis(50),
            "slowest median analysis took {slowest:?}"
        );
    }
}
