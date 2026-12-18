# Riffle logo

Chosen direction: **A, Dog-ear pick** (a page of tab whose dog-eared corner is
a guitar pick) with the chunky rounded "riffle" lettering whose i is dotted with
a pick. Exploration: `round1/` (wordmarks, symbols), `round2/` (lockups, app
icons), `board/` (the comparison page), research in
`docs/research/logo-concepts.md` and `docs/research/wordmark-lettering.md`.

`final/` holds the artwork, vectorized by Magnific from the chosen drafts:

| File | Use |
| --- | --- |
| `lockup.svg` | Symbol + lettering, for headers, README, About |
| `wordmark.svg`, `wordmark-white.svg` | Lettering alone, on light / dark grounds |
| `symbol.svg` | The page mark as drawn (pale page) |
| `symbol-ui.svg` | White page, heavier lines: the sidebar mark on tinted chrome |
| `icon.svg` | App icon, 48 px and up |
| `icon-small.svg` | Hand-simplified app icon for 16-32 px, where the traced corner vanishes |
| `traced-*.svg` | Raw Magnific traces |

The app uses `crates/riffle-app/assets/brand/{symbol,wordmark}.svg` in the
sidebar, drawn at exact device pixels with outlines snapped to the pixel grid
(`src/snap.rs`, `src/views/brand.rs`) so they are as crisp as hinted text, and `assets/icons/riffle.ico` as the Windows window and executable icon
(embedded by `build.rs`).
