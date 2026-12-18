//! Decodes the real scanned pages shipped in `samples/`.

use std::path::PathBuf;

use riffle_fax::{BitOrder, FaxDocument, FaxFormat};

/// The sample scans are private and stay out of the public repository;
/// these tests run only where `samples/` exists.
fn have_samples() -> bool {
    std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../samples/1.001")).exists()
}

#[cfg(test)]
fn sample_paths() -> Vec<PathBuf> {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.retain(|path| path.extension().is_some_and(|ext| ext == "001"));
    paths.sort();
    paths
}

#[test]
fn every_sample_decodes_cleanly() {
    if !have_samples() {
        return;
    }
    let paths = sample_paths();
    assert_eq!(paths.len(), 7, "expected the seven sample pages");
    for path in paths {
        let bytes = std::fs::read(&path).unwrap();
        let document = FaxDocument::parse(&bytes).unwrap();
        assert_eq!(document.format(), FaxFormat::HayesJt);
        assert_eq!(document.page_count(), 1);
        let page = document.decode_page(0).unwrap();
        assert_eq!(
            (page.bitmap.width(), page.bitmap.height()),
            (1688, 2330),
            "{path:?}"
        );
        assert_eq!(page.report.bit_order, Some(BitOrder::LsbFirst));
        assert_eq!(page.report.damaged_lines, 0, "{path:?}");
        assert_eq!(page.report.irregular_lines, 0, "{path:?}");
        let ink = page.bitmap.black_pixel_count();
        assert!(ink > 100_000, "{path:?} has implausibly little ink: {ink}");
    }
}

#[test]
fn truncated_sample_still_yields_a_partial_page() {
    if !have_samples() {
        return;
    }
    let path = sample_paths().into_iter().next().unwrap();
    let bytes = std::fs::read(path).unwrap();
    let half = &bytes[..bytes.len() / 2];
    let page = FaxDocument::parse(half).unwrap().decode_page(0).unwrap();
    assert!(page.bitmap.height() > 500 && page.bitmap.height() < 2330);
}
