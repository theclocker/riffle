# Scan cleanup for 1-bit tab pages: skew, content crop, despeckle, rotation

Status: prototyped and measured on `samples/1.001` … `samples/7.001` (1688 × 2330 px, 200 dpi, G3 fax pages of *Guitar Techniques*, March 2000).
Prototype source: `<scratch>\cleanup_proto` (≈1,400 lines including the measuring harness; the four algorithms are about 900 lines). Run it with `cargo run --release -- <samples dir> out`; it writes `out/report.txt` and the PNG previews named below.
Timings come from a release build, single thread, AMD Ryzen 9 7900X, median of 9 runs.

## TL;DR

| Task | Recommendation | Cost per page |
|---|---|---|
| Skew detection | Postl projection-profile sweep on a vertically *sheared* cell list, run inside the content box: coarse pass at 0.25° (32×4 px cells), then a fine pass at 0.02° (8×1 px cells), then a parabolic peak fit. This is Leptonica's and ScanTailor's method. | 5.8–7.6 ms (±5°), 7.6–9.8 ms (±10°) |
| Content crop | Flood-fill dark 5×5-cell areas inward from the page edge (marks the border as garbage). Drop "dust" (components of 8 px or less). Group the remaining ink into blocks and discard fringe, speck and sliver blocks. The content box is the union of what remains. | 2.7–4.8 ms (includes full-page connected-component labelling) |
| Despeckle | **Not worth it by default.** 85–99 % of specks of 3 px or less sit in clusters in the halftoned scanner-lid shadow, which the crop already hides. Only 18–95 isolated specks per page remain in the content. Offer it as an option at most. Never use a 3×3 majority filter: it breaks staff and TAB lines. | 1.6–3.7 ms if enabled |
| Rotation | Paeth three-shear rotation on packed bits (whole-row and whole-byte-column shifts). Rotate once per page and cache the result; the existing area-averaging `render_gray` then renders it. | 1.7–2.2 ms vs 12.5–15.9 ms for per-pixel nearest-neighbour |
| Crates | Write our own (about 600–800 lines when ported). `imageproc` has no 1-bit type and its Hough has 1° resolution. The Leptonica bindings need a system C library and libclang on all three OSes. | — |

The whole analysis (crop, skew, rotate, crop again) takes **about 15 ms per page**. It runs on a background thread once per page, and the results (`content: Rect`, `skew_degrees: f32`) are stored as view metadata. The file itself is never rewritten.

Two other findings:
- **Samples 2, 4 and 6 are upside down** (scanned rotated 180°). Their skew is still detected correctly, because a 180° turn does not change line angles. The reader needs a per-page "rotate 180°" control, and automatic orientation detection is a separate follow-up (see the end of this document).
- The scanner's black bar at the page bottom is aligned to the scanner, not the page. Skew is therefore measured inside the content box. The full page gives the same answer to within 0.01° on these samples but costs about 50 % more time and carries more risk.

## Findings per sample

Skew angles are in degrees; positive means text lines descend to the right (content turned clockwise on screen); deskew by rotating `-angle`. Conf is the best coarse score ÷ mean coarse score − 1 (ScanTailor's measure), and the minimum accepted is 2.0.

| Sample | Skew, Postl (conf) | Band cross-check | Synthetic +2°: detected / expected | Residual after deskew | Content box `x, y, w × h` | ≤3 px specks in box (px) | Isolated specks | Skew ms | Crop ms | 3-shear ms | NN rotate ms | Despeckle ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | +0.253 (6.4) | +0.221 | +2.253 / +2.253 | +0.020 | 32, 80, 1536 × 2176 | 1583 (1950) | 95 | 7.6 | 4.8 | 1.82 | 13.9 | 3.7 |
| 2 | +1.431 (11.6) | +1.375 | +3.432 / +3.431 | +0.020 | 32, 64, 1408 × 2192 | 202 (233) | 30 | 6.3 | 3.6 | 2.15 | 15.9 | 2.1 |
| 3 | +0.350 (9.1) | +0.333 | +2.353 / +2.350 | +0.020 | 32, 80, 1456 × 2176 | 1994 (2297) | 21 | 7.0 | 3.8 | 1.85 | 12.9 | 2.6 |
| 4 | +0.020 (10.8) | +0.068 | +2.077 / +2.020 | +0.020 | 48, 48, 1424 × 2176 | 381 (425) | 18 | 6.7 | 3.0 | no-op (< 0.06°) | 12.5 | 2.0 |
| 5 | +0.394 (9.3) | +0.364 | +2.384 / +2.394 | −0.060 | 32, 112, 1472 × 2128 | 1644 (1991) | 41 | 6.9 | 3.7 | 1.71 | 12.7 | 2.4 |
| 6 | +0.396 (9.9) | +0.374 | +2.388 / +2.396 | +0.020 | 32, 48, 1408 × 2192 | 152 (174) | 23 | 5.9 | 2.7 | 1.67 | 12.9 | 1.6 |
| 7 | +0.809 (10.0) | +0.761 | +2.813 / +2.809 | +0.020 | 32, 112, 1440 × 2144 | 2017 (2326) | 52 | 5.8 | 3.2 | 1.84 | 12.9 | 1.9 |

How the columns were measured:
- **Synthetic +2°.** The page was rotated by exactly +2° with our 3-shear rotation and the skew detected again. The error is at most 0.057° (sample 4), and at most 0.010° on the other six. Postl at ±10° returned the same angles on every page (conf 12–21, 7.6–9.8 ms).
- **Residual after deskew.** This is the skew detected again on the deskewed page. It sits at the detector's resolution floor of about ±0.03–0.06° (a 0.5–1.5 px drift across a 1,400 px staff).
- **Band cross-check.** An independent estimator: it correlates the row-ink profiles of the left and right thirds of the content box. It agrees with Postl within 0.06° and takes only 0.3 ms, but it has no confidence measure and fails on pages with uneven layout. Use it only as a sanity check.
- **Specks.** The number of connected components of 1–3 px inside the content box, with their pixel count in parentheses. *Isolated* means the speck has no other such speck in the 3×3 cells around it (48 × 48 px), i.e. real dust rather than halftone texture.

### Skew method comparison (same cells, same search, only the score differs)

| Score | Angles (samples 1–7) | Verdict |
|---|---|---|
| **Postl** (Σ of squared adjacent-bin differences) | +0.253, +1.431, +0.350, +0.020, +0.394, +0.396, +0.809 | Chosen. Sharp peak, confidence 6–12 with a clear floor. |
| Baird (Σ of squared bins) | +0.249, +1.431, +0.350, +0.020, +0.394, +0.395, +0.807 | Same angles, but its peak/mean ratio is only 0.6–0.8, so low-confidence pages cannot be rejected reliably. |
| Hough peak (tallest accumulator bin) | +0.920, +1.500, +0.404, **−0.750**, +0.266, **−0.250**, +0.520 | **Unreliable.** A single long line (frame edge, beam, title bar) dominates. Off by up to 0.77°. |

The projection profile at angle θ *is* the Hough accumulator column for θ. "Hough vs projection" is therefore really a choice of scoring function, and the max-bin score is the weak one. Staff and TAB lines make Postl's peak very sharp: the fine pass needs 0.02° steps, because the peak is only about 1/1400 rad ≈ 0.04° wide at full resolution.

### Crop previews

- `out/montage_crop.png`: all 7 pages at 1/4 scale. Orange marks cells classified as border garbage, the red box is the content box, green marks kept ink blocks, and blue marks blocks rejected as speck, sliver or fringe.
- `out/crop_N.png`: the same overlay at 1/3 scale.
- `out/after_N.png`: the page deskewed and cropped (1/3 scale).
- `out/specks_N.png`: every component of 3 px or less painted red.

What the crop handles on these pages:
- Halftoned lid shadows on the right and at the bottom (samples 1, 3, 5, 7) are marked garbage.
- Solid black scanner bars at the bottom or right (2, 4, 6) are marked garbage.
- The neighbouring page's text sliver at the left edge of sample 1 ("gs rs er …") is rejected as a sliver block.
- The dotted page edge at the top of sample 1 is rejected as a horizontal sliver.
- Stray specks near the top are rejected as specks.
- Magazine title bars ("… guitar 1 … continued") and footers ("march 2000 | guitar techniques | 21") are kept.

Known looseness:
- Sample 1's box extends to x = 1568 because the lighter fringe of the halftone shadow beside the drop-shadowed frame still counts as ink. Erring towards a slightly loose box is deliberate, since clipping real content would be worse.
- Running-header bars that touch the top edge and merge with the lid shadow (the "tracks 2-5" tab on samples 1 and 3) are classified as border. For a tab reader this is acceptable.

## Chosen algorithms (pseudo-code)

### 1. Skew: sheared projection profile (Postl criterion)

```
detect_skew(page, region, opts{max=5°, coarse=0.25°, fine=0.02°, min_conf=2.0}):
    coarse_cells = for each row y in region, for each group of 4 bytes (32 px):
                       w = popcount(bytes); if w > 0: emit (x_centre, y, w)
    fine_cells   = the same with 1 byte (8 px) per cell
    coarse = [score(coarse_cells, a, bin_height=4) for a in -max..=max step coarse]
    best = argmax(coarse)
    if best is the first or last angle: return None          # peak outside the range
    conf = coarse[best] / mean(coarse) - 1
    if conf < min_conf: return None                          # text-free or picture page
    fine = [score(fine_cells, a, bin_height=1) for a in best-coarse..=best+coarse step fine]
    return parabolic_peak(fine)                              # sub-step refinement

score(cells, a, bin_height):
    t = tan(a); hist = zeros(rows/bin_height + margin)
    for (x, y, w) in cells: hist[(y - (x - centre_x)*t + margin) / bin_height] += w
    return Σ (hist[i+1] - hist[i])²                          # Postl's differential square sum
```

Why a list of cells instead of rotating the bitmap:
- Each candidate angle costs one pass over the non-empty bytes, about 150k cells at full resolution.
- No image is copied.
- 8 px cells carry at most ±0.08 px of shear error within a cell at 1°.

### 2. Content crop

Constants: cell 16 px; dark if the 5×5-cell neighbourhood is ≥ 40 % black; dust if a component has ≤ 8 px; ink if a cell has ≥ 3 non-dust black pixels.

```
content_bounds(page):
    counts[c]  = black pixels per 16x16 cell
    dust[c]    = pixels of components with area <= 8 (one run-length CC pass)
    dark[c]    = mean black share over 5x5 cells >= 0.40   # cells outside the page count as black
    garbage    = flood-fill (4-connected) over dark cells, seeded from dark cells on the outer ring
    garbage    = dilate(garbage, 1 cell)                   # swallow the halftone fringe
    ink[c]     = !garbage[c] && counts[c] - dust[c] >= 3
    blocks     = 8-connected groups of ink cells, bridging gaps of up to 2 cells
    keep block unless:
        fringe:  >= 75 % of its cells touch garbage
        speck:   <= 2 cells
        sliver:  narrower than 6 % of the width and within the outer 10 % (left/right),
                 or shorter than 1.5 % of the height and within the outer 5 % (top/bottom)
    return union of the kept blocks' boxes, in pixels (16 px granularity); the full page if none
```

Why each step:
- The 5×5 window (80 px) is wider than title bars and frame drop shadows, which are 15–25 px thick, and narrower than lid shadows and scanner bars, which are 100 px or more. Earlier tries with a 3×3 window and with a "peel rows/columns that are ≥ 45 % dark" rule ate whole staves, because dense notation is dark at 48 px scale.
- Dust removal stops light halftone fringe from welding to real text.
- Blocks, rather than 1-D profiles, let a neighbour-page sliver be rejected even when no white column separates it from the main text.
- The crop is computed on the skewed page; 16 px cells tolerate the ±1.5° seen here. For a tight box after deskew, run it a second time on the rotated page (+3 ms).

### 3. Despeckle (optional)

```
components = run-length CC labelling, 8-connected (union-find over runs; the row above is walked with a cursor)
for each component with area <= max_area (default 3): clear its runs
```

Measured effect:

| Measure | Result |
|---|---|
| Components of ≤ 3 px in the content box | 152–2017 per page |
| Of those, isolated real dust | 18–95 per page |
| Where the rest sit | Clusters in halftone shadow (see `specks_3.png`) |
| Change in a fit-to-1000-px preview | 150–2112 preview pixels shift by more than 8 grey levels, almost all in the shadow regions the crop hides. A 1 px speck at 0.43× scale is a faint grey dot. |
| Isolated-pixel filter (no 8-neighbour) | Removes 135–1764 px. Same conclusion. |
| **3×3 majority filter** | Flips 25,741–71,803 px per page and visibly breaks 1–2 px staff and TAB lines, dashed "let ring" lines and the "8va" text (`majority_7.png` vs `speck_before_7.png`). Rejected. |

Recommendation:
- Do not despeckle by default.
- Reuse the same labelling as the *dust* classifier inside the crop.
- If users want it, expose "Clean specks (≤ 3 px)" as a view toggle that is applied after cropping. It never touches dots of 4 px or more, such as staccato dots, dotted rhythms or i-dots, which are at least 4 px at 200 dpi.

### 4. Rotation: three-shear on packed bits

```
rotate(page, θ):                                    # positive = clockwise on screen
    if |θ| < 0.001 rad: return page.clone()         # Leptonica's MinAngleToRotate
    a = -tan(θ/2); b = sin θ
    return shear_x(shear_y(shear_x(page, a), b), a)

shear_x(page, k): each row y is moved by s = round(k*(y - h/2)) px:
    dst_byte[j] = (src[q] << r) | (src[q+1] >> (8-r))   with q, r = divmod(8j - s, 8)
shear_y(page, k): each column x is moved by s(x) = round(k*(x - w/2));
    when the 8 columns of a byte share one shift, copy the byte from row y - s; otherwise assemble it bit by bit
```

Properties:
- It is a bijection per pass, so no holes or doubled pixels.
- Canvas size is unchanged: corners clip, and uncovered area is white.
- Measured: 1.7–2.2 ms per page, against 12.5–15.9 ms for per-pixel inverse nearest-neighbour (6–8× faster).

Leptonica uses two shears up to 0.06 rad (3.4°), with aspect distortion of about 0.5·θ². Three shears cost only about 0.6 ms more here, so always use three and skip the special case.

Rotating during greyscale resampling was not chosen. It would cost about one bilinear lookup per *output* pixel per frame, and it re-runs on every zoom. Rotating the 1-bit page once and caching it (≈ 490 KB per page) keeps `render_gray` unchanged and fast.

## How established tools do it

These facts come from a source-reading pass over primary sources (source code and man pages). Where the pass could not verify something, it says "unverified".

| Tool | What it does |
|---|---|
| **Leptonica** `pixFindSkewSweepAndSearch`, `pixDeskew` ([skew.c](https://raw.githubusercontent.com/DanBloomberg/leptonica/master/src/skew.c)) | Vertical shear about the corner (`pixVShearCorner`), then row sums, then the differential square sum, i.e. Postl. Defaults: sweep ±7°, sweep delta 1°, binary-search down to 0.01°, reduction 4× for the sweep and 2× for the search. Confidence is max/min score; `MinAllowedConfidence = 3.0`. `pixDeskew` does not rotate if \|angle\| < 0.1° or conf < 3. |
| **Leptonica** 1-bpp rotation ([rotate.c](https://raw.githubusercontent.com/DanBloomberg/leptonica/master/src/rotate.c), [rotateshear.c](https://raw.githubusercontent.com/DanBloomberg/leptonica/master/src/rotateshear.c)) | Shear rotation up to 0.06 rad, sampling above that. Two shears up to 0.06 rad, three up to 0.35 rad. The source notes that sampling is about 25× slower than shear at 2°. |
| **ScanTailor Advanced** `SkewFinder` ([SkewFinder.cpp](https://raw.githubusercontent.com/4lex4/scantailor-advanced/master/src/imageproc/SkewFinder.cpp)) | Same shear-and-Postl score. Range ±7°, coarse step 1°, then interval halving to an accuracy of 0.1°. Confidence = best/mean − 1, with `GOOD_CONFIDENCE = 2.0`, which our threshold copies. |
| **ScanTailor Advanced** `ContentBoxFinder` ([ContentBoxFinder.cpp](https://raw.githubusercontent.com/4lex4/scantailor-advanced/master/src/core/filters/select_content/ContentBoxFinder.cpp)) | Treats the outside of the image as black. Finds shadows by opening with long thin bricks (200×14 and 14×300) and seed-filling them into "garbage", then despeckles. Content blocks near the border are trimmed by weighing their distance to garbage against their distance to content. Our edge-seeded garbage flood and block rejection are a cheap cell-level version of this. |
| **unpaper** ([man page](https://raw.githubusercontent.com/unpaper/unpaper/main/doc/unpaper.1.rst), [deskew.c](https://raw.githubusercontent.com/unpaper/unpaper/main/imageprocess/deskew.c)) | Deskew is edge-based: a tilted scan line moves inward from the left and right edges. Defaults: range 5°, step 0.1°, deviation 1.0. It averages the per-edge angles and refuses if they disagree. Border handling uses blackfilter, noisefilter (intensity 4: clusters of up to 4 dark pixels are deleted) and border-scan / mask-scan bars. Edge-based deskew suits text blocks with straight margins but not the ragged edges of a tab page, so it was not used. |
| **OCRmyPDF** ([v13 release notes](https://ocrmypdf.readthedocs.io/en/latest/releasenotes/version13.html), [tesseract.py](https://raw.githubusercontent.com/ocrmypdf/OCRmyPDF/main/src/ocrmypdf/_exec/tesseract.py), [unpaper.py](https://raw.githubusercontent.com/ocrmypdf/OCRmyPDF/main/src/ocrmypdf/_exec/unpaper.py)) | Since v13, `--deskew` gets its angle from Tesseract `--psm 2` and rotates with Pillow (nearest-neighbour for mode "1"). `--clean` runs unpaper with `--layout none --mask-scan-size 100 --no-deskew --no-grayfilter --no-blackfilter …`. How Tesseract computes the angle internally is unverified. |
| **Literature** | Postl, ICPR 1986: maximise the squared differences of neighbouring projections. Baird, SPSE 1987: maximise Σ c². Both are as characterised in [US5001766](https://patents.google.com/patent/US5001766); the originals were not read. Hough: Srihari & Govindaraju, *Machine Vision and Applications* 2(3), 1989, [doi:10.1007/BF01212455](https://link.springer.com/doi/10.1007/BF01212455). Survey: Hull 1998, [doi:10.1142/9789812797704_0003](https://api.crossref.org/works/10.1142/9789812797704_0003), paywalled and not read. |

Our parameters versus theirs:
- **Range and steps.** We use ±5° with 0.25°/0.02° steps where they use ±7° with 1°/0.01°. Their 4× reduction widens the peak enough for a 1° sweep; we keep full width and step more finely. ±10° costs about 2 ms more and found nothing new, so ±5° is the default and ±10° is a cheap option.
- **No-rotate threshold.** We return the angle and let the caller ignore anything under 0.1°, as Leptonica does, so that "no rotation" is a view decision and not part of the detector.

## Rust crates: build or buy

| Option | Status (from crates.io / docs.rs) | Fit |
|---|---|---|
| `imageproc` 0.27.0 (2026-06-02) | `hough::detect_lines` has a fixed 1° angle resolution; `rotate_about_center` and `connected_components` work on `Luma<u8>` images; no packed 1-bit type | Would need unpacking to 8 bpp (8× memory, about 3.9 MB per page), and the Hough is too coarse for sub-degree skew. Not worth the dependency. |
| `leptonica-sys` 0.4.9 (2024-11) / `leptonica-plumbing` 1.4.0 / `leptess` 0.14.0 | Bind the system `liblept` (pkg-config on Linux/macOS, vcpkg or env vars on Windows) and run bindgen, so libclang is needed at build time | Best-in-class algorithms, but a C library plus libclang on three OSes, unsafe FFI in a codebase with `unsafe_code = "forbid"`, and packaging pain. Rejected. |
| "deskew" crates | No crate named `deskew`; search finds only small app crates (for example `aktujo-scan` 0.4.1) | None are suitable. |
| **Own module (recommended)** | About 600–800 lines after porting, no dependencies | Works directly on `Bitmap`'s packed rows, matches the workspace lint rules, and was measured above. |

## Recommended API (a `riffle-fax`-style module, e.g. `riffle_fax::cleanup` or a new `riffle-scan` crate)

```rust
/// Pixel rectangle `[x, x + width) × [y, y + height)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect { pub x: u32, pub y: u32, pub width: u32, pub height: u32 }

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skew {
    /// Degrees; positive = content rotated clockwise on screen. Deskew with `-degrees`.
    pub degrees: f32,
    /// Best coarse score / mean coarse score − 1; ≥ 2 is trustworthy.
    pub confidence: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct SkewOptions { pub max_degrees: f32, pub coarse_step: f32, pub fine_step: f32, pub min_confidence: f32 }
impl Default for SkewOptions { /* 5.0, 0.25, 0.02, 2.0 */ }

/// `None` for blank/picture pages, angles at the range edge, or low confidence.
pub fn detect_skew(page: &Bitmap, region: Rect, options: &SkewOptions) -> Option<Skew>;

/// Useful content box ignoring scanner borders, lid shadows, neighbour-page slivers and specks.
/// Returns the full page when nothing qualifies.
pub fn content_bounds(page: &Bitmap) -> Rect;

/// Three-shear rotation, same canvas size, white fill. |degrees| < 0.06 returns a clone.
pub fn rotate(page: &Bitmap, degrees: f32) -> Bitmap;

/// Removes 8-connected components of at most `max_area` pixels inside `region`.
pub fn despeckle(page: &Bitmap, region: Rect, max_area: u32) -> (Bitmap, DespeckleStats);
pub struct DespeckleStats { pub components: u32, pub pixels: u64 }

/// One call for the viewer: crop → skew inside the crop → (caller rotates) → crop again.
pub struct PageGeometry { pub content: Rect, pub skew: Option<Skew> }
pub fn analyze_page(page: &Bitmap) -> PageGeometry;
```

Changes `Bitmap` needs in `riffle-fax`, because the prototype had to keep its own `BitPage`:
- `Bitmap::from_packed(width, height, rows) -> Result<Self, FaxError>`, or a crate-internal builder for the new module.
- `Bitmap::crop(rect) -> Bitmap`.
- `Bitmap::resample_region(rect, width, height) -> GrayImage`, so a cropped view can be rendered without copying.
- `clear_span` / `set_pixel` are needed only if despeckle lives outside the crate.

Notes for the viewer:
- Keep the analysis non-destructive. Store `PageGeometry`, the applied rotation and a manual 180° flag per page in the library database, keyed by file hash. Render through `rotate` (cached) and then `resample_region(content)`. Always offer "Show original" and a manual crop/rotate override.
- Porting checklist for the workspace's `pedantic` + `nursery` lints:
  - The prototype passes `unwrap_used`, `expect_used`, `panic`, `indexing_slicing` and `unreachable` with no warnings.
  - It still has 67 pedantic/nursery warnings, mostly `as` casts between `u32`, `f32` and `usize` in the geometry code. Replace them with checked conversions or `#[expect(clippy::cast_…, reason = "…")]` on small, clamped helpers, as `bitmap.rs::to_dimension` already does.
  - Add unit tests:
    - a synthetic rotated staff page recovers its angle within 0.05°;
    - a rotation round trip preserves the black-pixel count within 0.5 %;
    - border-only and blank pages return `None` or the full page;
    - the sliver rule drops a thin block at the edge but keeps a footer.

## Follow-ups not prototyped

- **180° orientation detection.** It is needed for samples 2, 4 and 6. Cheap staff-based heuristic: for each detected staff (rows with long horizontal runs), compare the ink just inside and outside its left end (clef, key signature, "TAB" / "EBGDAE" letters) with its right end (barline only), then take a majority vote. Leptonica has general text-orientation detection in `flipdetect.c`; that was not verified in this pass. Until it exists, provide a one-click per-page 180° flip that is remembered.
- A post-deskew second crop pass for a tighter box (+3 ms).
- Pixel-precise box edges: refine the 16 px cell edges by scanning the boundary cells' columns and rows.
