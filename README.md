<p align="center"><img src="site/img/logo.svg" alt="Riffle" height="72"></p>

<p align="center"><b>A calm library and reader for your guitar tabs.</b><br>
Browse your folders, preview pages, read comfortably, and print or save as PDF or images.</p>

<p align="center">
<a href="https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe"><b>Download for Windows</b></a> ·
<a href="https://theclocker.github.io/riffle/">Website</a> ·
<a href="https://github.com/theclocker/riffle/releases">Releases</a>
</p>

![Riffle's library](site/img/library.png)

## Install

Download **[Riffle-Setup.exe](https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe)**
and run it. It installs for your user account only (no administrator
password), adds Start menu and optional desktop shortcuts, and appears in
*Settings › Apps* so it can be removed like any other app. Riffle checks
GitHub for new versions and updates itself in place.

If Windows SmartScreen says *"Windows protected your PC"*, click
**More info → Run anyway**: the installer is not yet signed with a paid
code-signing certificate.

## What it does

- **Opens** PDF, PNG, JPEG, TIFF, GIF, BMP and WebP tabs, and the 1990s PC
  fax formats of Ulead iPhoto Plus 4.0: Hayes JT FAX (`.001`, `.002`, …,
  where sibling files form one document), SciFAX (`.sci`), Intel DCX
  (`.dcx`) and headerless G3 (`.fax`). The fax formats were
  reverse-engineered from the original `U32FAX.FIO` plug-in
  ([notes](docs/re/fax-formats.md)).
- **Browses** your folders like a drive: one window with a sidebar (Home,
  Recent, Favorites, pinned folders and libraries), a breadcrumb, a
  thumbnail grid or list, a preview panel and search.
- **Reads** one page, two pages side by side, or a continuous strip that
  scrolls down or sideways; zoom, fit, rotate, night mode and a page strip.
- **Cleans scans** without touching your files: crops black scanner borders
  and turns upside-down fax scans upright, each with its own switch.
- **Prints and saves** from one dialog with a live preview: an optional
  title printed at the top of each page, all pages or one, A4 or Letter,
  then Print, Save as PDF or Save as images (PNG).
- **Guides newcomers** with a one-minute interactive tour, and every
  command works with the mouse alone.

The `demo/` folder holds a few original tabs (PDF and PNG) to try it with.

## Build

Rust 1.100 (pinned in `rust-toolchain.toml`) and each platform's gpui
prerequisites: MSVC build tools on Windows, Xcode on macOS, or the Vulkan,
Wayland/X11 development packages on Linux.

```sh
cargo run --release -p riffle-app -- demo          # a folder, or a single file
cargo test --workspace
cargo clippy --workspace --all-targets             # must print zero warnings
```

On Windows with a long checkout path, set a short build directory (the MSVC
linker has a 260-character path limit), for example
`CARGO_TARGET_DIR=C:\riffle-target`.

`RIFFLE_HOME=<dir>` keeps settings and the thumbnail cache in `<dir>`.
`RIFFLE_OPEN=<screens>` opens screens at launch for demos and screenshots:
`home`, `recent`, `favorites`, `settings`, `search:<query>`, `page:<n>`,
`zoom:<percent>`, `layout:<single|spread|vertical|horizontal>`, `print`,
`tour:<step>`, `notour`, `list`, `quicklook`, `shortcuts` (comma-separated).

### Releases (built on Linux)

Pushing a tag `vX.Y.Z` that matches the workspace version runs
`.github/workflows/release.yml` on Ubuntu. It cross-compiles the Windows app
with [cargo-xwin](https://github.com/rust-cross/cargo-xwin) (no Windows
machine involved), builds the installer around it, and publishes
`Riffle-Setup.exe` with its SHA-256 to a GitHub release, using the notes in
`release-notes/vX.Y.Z.md`. gpui's Direct3D shaders are precompiled in
`build/windows-shaders` because their compiler only runs on Windows
(regenerate with `build/compile-shaders.ps1` when gpui is updated). The
website in `site/` is published to GitHub Pages by `pages.yml`.

## Workspace

| Crate | Role |
|---|---|
| `riffle-fax` | Fax codecs: format detection, MH (T.4 1-D) and PCX decoding, the 1-bit bitmap and greyscale rendering. Denies implicit arithmetic and `as` casts. |
| `riffle-scan` | Scan analysis: content bounds, skew and 180° orientation. |
| `riffle-library` | Documents (fax, image and PDF pages), folder scanning, search, history, settings and the thumbnail cache. |
| `riffle-print` | Lossless 1-bit PDF export with an optional title line. |
| `riffle-brand` | The logo, pixel-snapped SVG rendering and the bundled Figtree fonts. |
| `riffle-app` | The gpui application: shell, screens, tour, updater, print dialog. |
| `riffle-setup` | The Windows installer, updater and uninstaller (also gpui). |

Linting is strict and workspace-wide (`[workspace.lints]` in `Cargo.toml`,
`clippy.toml`): pedantic and nursery lints are on; `unwrap`, `expect`,
`panic`, indexing, `unsafe` and `allow` are denied; any exception is an
`#[expect]` with a reason.

## Docs

`docs/re`: the reverse engineering. `docs/research`: UX, visual, Rust/gpui,
icon, logo and scan-cleanup research. `docs/design`: the design spec
and the logo (`docs/design/logo`).

## Licences

Riffle is Apache-2.0 ([LICENSE](LICENSE)). Figtree is SIL OFL 1.1
(`crates/riffle-brand/assets/fonts/OFL.txt`); the Lucide icons are ISC;
PDFs are drawn by [hayro](https://github.com/LaurenzV/hayro) (Apache-2.0 or
MIT).
