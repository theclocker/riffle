<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/img/logo-on-dark.svg">
    <img src="site/img/logo.svg" alt="Riffle" height="80">
  </picture>
</p>

<h1 align="center">Riffle: a free guitar tab and sheet music reader for Windows</h1>

<p align="center">Organise, read and print your tabs and sheet music: PDFs, scans and pictures.<br>
Browse folders with page previews, read one page, two pages or a scrolling strip, and print or save exactly what you need.</p>

<p align="center">
  <a href="https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe"><img src="site/img/readme-download.svg" alt="Download Riffle for Windows" height="56"></a><br>
  <sub>Free · open source · Windows 10 and 11 · <a href="https://theclocker.github.io/riffle/">Website</a> · <a href="https://github.com/theclocker/riffle/releases">All releases</a></sub>
</p>

<p align="center"><img src="site/img/reader.jpg" alt="Riffle showing two pages of a guitar tab side by side, with page thumbnails below" width="860"></p>

**Riffle is a free, open-source Windows app for organising, reading and printing guitar
tabs and sheet music.** It reads PDF, PNG, JPEG, TIFF, GIF, BMP and WebP files, and it also
opens 1990s PC fax files (`.001`, `.sci`, `.dcx`, `.fax`) from old scanner software such as
Ulead iPhoto Plus. It works fully offline.

## What it does

- **Your library at a glance:** add your tab folders and see every song as a real page
  preview, with recent tabs, favourites, pinned folders and search by name.
- **Four ways to read:** single page, two pages side by side, or one continuous strip that
  scrolls down or sideways, with zoom, fit, rotate and a night mode.
- **Print and save your way:** a live preview, an optional song title printed at the top
  of each page, all pages or one, A4 or Letter, then print, save as PDF or save as PNG.
- **Scan cleanup:** crop black scanner borders and turn upside-down fax pages the right way
  up, each with its own switch. Your files never change.
- **Even 1990s fax files:** Hayes JT Fax pages (`.001`, `.002`…, as saved by Ulead iPhoto
  Plus 4.0), SciFAX `.sci`, Intel DCX `.dcx` and raw G3 `.fax`, with no plugins or
  converting. [How to open old .001 fax files](https://theclocker.github.io/riffle/fax-files/).
- **Made for the mouse:** every command is a click away, and a one-minute tour shows you
  around the first time. Riffle updates itself when a new version comes out.

## Will it open my files?

| What you have | File endings | Opens? |
|---|---|---|
| PDF tab books and downloads | `.pdf` | Yes |
| Photos and scans | `.png` `.jpg` `.tif` `.gif` `.bmp` `.webp` | Yes |
| 1990s fax pages (Ulead iPhoto Plus, Hayes JT Fax) | `.001`, `.002`… (one document) | Yes |
| SciFAX, Intel DCX and G3 fax files | `.sci` `.dcx` `.fax` | Yes |

## Install

1. Download **[Riffle-Setup.exe](https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe)**.
2. Run it. It installs for your user account only, so no administrator password is needed.
3. Add the folders where your tabs live.

> [!NOTE]
> If Windows says *"Windows protected your PC"*, click **More info**, then **Run anyway**.
> Riffle isn't signed with a paid certificate yet. Each [release](https://github.com/theclocker/riffle/releases)
> lists the installer's SHA-256, and the installer is built by GitHub Actions from this repository.

To remove Riffle, use Windows Settings › Apps like any other app; your tab files stay where they are.

<details>
<summary><b>Questions</b></summary>

**Is it free?** Yes: free and open source (Apache-2.0), with no account and no ads.

**Does it change my files?** No. Riffle only reads them; cleanup happens on screen and in
what you print or save.

**Does it work offline?** Yes. The only thing it does online is check GitHub for a newer
version, which you can turn off in Settings.

**How do I open a `.001` fax file?** Install Riffle and drag the file onto it. Pages saved as
`.001`, `.002`, `.003` with the same name open as one document. (A `.001` file such as
`backup.zip.001` is part of a split archive instead; open that with 7-Zip.)

**How do I convert old fax files or scans to PDF?** Open them in Riffle, choose Print, then
**Save as PDF**.

**Mac, iPad or phone?** Not yet: Riffle runs on Windows 10 and 11 (64-bit).
</details>

---

## For developers

Riffle is written in Rust with [gpui](https://github.com/zed-industries/zed) and GPUI Kit.
Rust 1.100 is pinned in `rust-toolchain.toml`; each platform needs gpui's prerequisites
(MSVC build tools on Windows, Xcode on macOS, Vulkan and Wayland/X11 development packages on
Linux).

```sh
cargo run --release -p riffle-app -- demo     # a folder, or a single file
cargo test --workspace
cargo clippy --workspace --all-targets        # must print zero warnings
```

`demo/` holds a few original tabs (PDF and PNG) to try it with. On Windows with a long
checkout path, set a short build directory (MSVC's linker has a 260-character path limit),
for example `CARGO_TARGET_DIR=C:\riffle-target`.

<details>
<summary>Settings location, scripted launches and releases</summary>

`RIFFLE_HOME=<dir>` keeps settings and the thumbnail cache in `<dir>`. `RIFFLE_OPEN=<screens>`
opens screens at launch for demos and screenshots: `home`, `recent`, `favorites`, `settings`,
`search:<query>`, `page:<n>`, `zoom:<percent>`, `layout:<single|spread|vertical|horizontal>`,
`print`, `tour:<step>`, `notour`, `list`, `quicklook`, `shortcuts` (comma-separated).

**Releases are built on Linux.** Pushing a tag `vX.Y.Z` that matches the workspace version runs
`.github/workflows/release.yml` on Ubuntu: it cross-compiles the Windows app with
[cargo-xwin](https://github.com/rust-cross/cargo-xwin), builds the installer around it and
publishes `Riffle-Setup.exe` with its SHA-256, using `release-notes/vX.Y.Z.md`. gpui's
Direct3D shaders are precompiled in `build/windows-shaders` because their compiler only runs on
Windows (regenerate with `build/compile-shaders.ps1` when gpui changes). The website in `site/`
is published to GitHub Pages by `pages.yml`.
</details>

| Crate | Role |
|---|---|
| `riffle-fax` | Fax codecs: format detection, MH (T.4 1-D) and PCX decoding, 1-bit bitmaps |
| `riffle-scan` | Scan analysis: content bounds, skew and 180° orientation |
| `riffle-library` | Documents (fax, image and PDF pages), folders, search, history, settings, thumbnails |
| `riffle-print` | Lossless 1-bit PDF export with an optional title line |
| `riffle-brand` | The logo, pixel-snapped SVG rendering and the bundled Figtree fonts |
| `riffle-app` | The gpui application: library, reader, tour, updater, Print & save |
| `riffle-setup` | The Windows installer, updater and uninstaller |

Linting is strict and workspace-wide (`[workspace.lints]` in `Cargo.toml`, `clippy.toml`):
pedantic and nursery lints are on; `unwrap`, `expect`, `panic`, indexing, `unsafe` and
`allow` are denied, and any exception is an `#[expect]` with a reason. Research and design
notes are in `docs/` (`docs/re` has the reverse-engineered fax formats).

## Licences

Riffle is Apache-2.0 ([LICENSE](LICENSE)). Figtree is SIL OFL 1.1
(`crates/riffle-brand/assets/fonts/OFL.txt`); the Lucide icons are ISC; PDFs are drawn by
[hayro](https://github.com/LaurenzV/hayro) (Apache-2.0 or MIT).
