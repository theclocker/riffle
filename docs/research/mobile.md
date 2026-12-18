# Mobile research: Riffle on iPad, iPhone and Android

Researched 2026-12-18. I read the gpui 0.3.0 crates in the local Cargo registry (`gpui`, `gpui_platform`, `gpui_platform_ios`, `gpui_platform_web`, `gpui-component`). I checked zed-industries/gpui `main` and its open PRs through the GitHub API. I took crate versions from the crates.io API and platform rules from Apple, Google and Android developer docs. Sources are listed at the end. Claims I could not confirm against a primary source are marked **[unverified]**. Effort figures are my own estimates for one developer working full time, so they are **judgement, not data**.

---

## 1. Recommendation

**Go iPad first, on gpui's own iOS backend, behind a two-week spike with a fixed fallback. Leave Android until gpui has an Android backend upstream.**

1. **Phase 0: make the core I/O-agnostic (2–3 weeks).** This pays off whichever UI wins. `riffle-library` currently takes `&Path` everywhere and calls `std::fs` directly. It also keys settings, favorites, history and the thumbnail cache by absolute path. iOS and Android both need two things instead:
   - a document source the platform layer can supply: a security-scoped folder on iOS, a SAF tree URI or an imported copy on Android;
   - stable document IDs (library ID plus relative path) in place of absolute paths.
2. **Phase 1: iPad spike on `gpui_platform_ios` (2 weeks, timeboxed).** gpui 0.3.0, the exact version Riffle already pins, ships an *experimental* iOS backend. It has Metal rendering, touch, gestures (tap, pan with momentum, pinch, long press), a text-input bridge and safe-area handling. The reader (`views/reader.rs`) already uses `on_pinch` and scroll events, so it is the part most likely to carry over. Three gaps are known today:
   - the file picker and save dialog return "not yet implemented for iOS";
   - hardware key presses (`pressesBegan`) do not appear to be bridged, so Bluetooth page-turn pedals would not reach Riffle's `pagedown`/`right` bindings;
   - nothing has been verified about gpui-component's desktop widgets on a touch screen.

   **Gate:** the spike passes if Riffle opens a folder picked in Files, renders thumbnails and reads pages with pinch and swipe on a real iPad. If it passes, continue on gpui. If it fails, switch to option (b): the same Rust core through UniFFI under a SwiftUI iPad app.
3. **Phase 2: iPad MVP (6–8 weeks after the spike), then iPhone (+2 weeks).** iPhone is the same build with a compact layout.
4. **Android: wait, and watch upstream.** zed-industries/gpui has two **open draft PRs** that add `gpui_platform_android` (#330, #581, both opened in December 2026). Reassess in Q2 2027. If Android is needed earlier, use Jetpack Compose over the same core, through the UniFFI layer from the fallback path. Do not use the third-party `gpui-mobile`. It is **AGPL-3.0** and built on a different gpui fork (`gpui-pre` 0.3.12) than the one gpui-component 1.0.0 requires (`gpui =0.3.0`).

**Hard prerequisite:** iOS apps can only be built, signed and run in the simulator on macOS with Xcode. Development happens on Windows today, so a Mac (any Apple-silicon Mac mini will do) or a hosted macOS machine is required. A physical iPad is needed for testing touch and pedals. GitHub's macOS runners can build and upload to TestFlight, but they cannot replace a device for UI work.

---

## 2. Options compared

Estimates are person-weeks for one developer and include the Phase 0 core refactor (2–3 weeks) in every row. "iPad MVP" means the feature set in §6.

| Option | iPad MVP | + Android | Code reuse from today | Native feel (Files, Pencil, print, pedals) | Main risk |
|---|---|---|---|---|---|
| **(a) gpui on iOS** (and Android later) | **10–14** | unknown; +6–10 once an upstream backend lands | Highest: core plus most views, reader, theme and brand | Medium. Pickers, share/print and hardware keys need objc2 glue (unsafe, in a separate crate) | The backend is experimental. Gaps may block the spike. No Android yet. |
| **(b) Rust core + UniFFI + SwiftUI / Compose** | 11–14 | +8–10 | Core only. Every view is rewritten twice, so there are three UIs in all. | **Best**: PencilKit, UIDocumentPicker, UIPrintInteractionController, UIKeyCommand, SAF | Three UI codebases for one person. Requires learning Swift and Kotlin. |
| **(c) Flutter + flutter_rust_bridge** | 12–15 | +3–5 | Core only. One Dart UI for both platforms. | Medium. Pickers and print come from plugins, Pencil support is weaker **[unverified]** | A fourth language. Two UIs, Dart on mobile and gpui on desktop. |
| **(d) Tauri 2 mobile (web UI)** | 12–15 | +3–5 | Core only. The UI becomes HTML/CSS. | Medium-low. Android SAF needs a community plugin. | Page bitmaps cross IPC, so big scans need tiling or PNG round-trips. Tauri says mobile is not yet "first class". |
| **(e1) Slint** | 13–17 | +4–6 | Core only. The UI is rewritten in `.slint`. | Low-medium. No built-in mobile pickers or print **[unverified]**, so you write JNI/objc2 glue. | Rewriting a UI that already works. |
| **(e2) Dioxus** | 13–17 | +4–6 | Core only. The UI is rewritten (RSX). | Low-medium | Mobile is mainly a webview. The native renderer (Blitz) is still labelled experimental. |
| **(f) Web/PWA (core → WASM; gpui has a web backend)** | 5–8 for a reader | included | High if `gpui_platform_web` is used | Low on iOS. Safari has no folder picker; users can pick files, not folders. | It is not an app-store app. Library browsing is poor on iPad. |

**Why (a) over (b):** (a) is the cheapest way to an iPad build and keeps one UI codebase. Its failure mode is cheap to detect (two weeks) and the fallback reuses Phase 0 completely. (b) gives the best iPad experience, but a solo developer would be maintaining three UIs. (c) and (d) only win if Android is needed at the same time as iPad. (f) makes a good "try it in your browser" demo for the website but not a mobile product.

---

## 3. Does gpui or gpui-component run on iOS, iPadOS or Android? (verdict)

**iOS/iPadOS: yes, experimentally, from the crates Riffle already uses.**

- The gpui 0.3.0 README (crates.io, 2026-12-09) says it runs on macOS, Windows, Linux and the web, "with experimental iOS support". The GitHub README says "iOS support is experimental".
- `gpui_platform` 0.3.0 selects `gpui_platform_ios::current_platform` when `target_os = "ios"`, so app code needs no `#[cfg]` to pick a backend. Rendering goes through the shared Apple Metal renderer.
- `gpui_platform_ios` 0.3.0 is about 3,700 lines. It covers the UIKit lifecycle, `UIWindowScene` (full screen or iPad split-screen), CADisplayLink frames, touch with phase and force, a `UIKeyInput` text-input view, safe-area and keyboard insets, the status-bar style, and memory-warning, thermal-state and power-mode callbacks.
- In `gpui` 0.3.0, `gestures.rs` turns raw touches into mouse presses (so existing `on_click` works), pans into `ScrollEvent`s with momentum, plus `PinchEvent`, `LongPressEvent` and `TouchDragEvent`.
- **Gaps in 0.3.0 that are also still on `main`:**
  - `prompt_for_paths` returns `"File picker not yet implemented for iOS"`, and `prompt_for_new_path` returns `"Save dialog not yet implemented for iOS"`.
  - `reveal_path`, app menus and idle-sleep prevention are no-ops or errors.
  - A grep for `pressesBegan`/`UIPress` finds nothing, so hardware keyboards and HID pedals are probably not delivered as key events **[verify on device]**.
  - Open issues #719 and #720 cover dropped text and the software keyboard's Return key.
- **Activity:** 16 commits touched `gpui_platform_ios` between 2026-12-09 and 2026-12-18. Touch and fling PRs (#749–#754) are open this week. The backend is active, but it is not stable.
- The example is built with `cargo build --target aarch64-apple-ios-sim` and `IPHONEOS_DEPLOYMENT_TARGET=15.0`, then a hand-assembled `.app` and an ad-hoc `codesign`. There is no Xcode project or App Store packaging story. You would add one with xcodegen or a small Xcode wrapper project **[unverified which tool fits best]**.
- **gpui-component 1.0.0** has no iOS-specific code. Some pieces handle touch (the carousel uses `TouchPhase`, and attachments say controls stay visible on touch). Its non-wasm dependencies (tree-sitter C grammars, `cpal`, `smol`) should cross-compile for iOS, but nobody has published a build **[unverified]**. Expect hover-only affordances, small hit targets and desktop menus that need touch alternatives.

**Android: no upstream support yet.**

- zed-industries/gpui has no Android backend on `main`. Two draft PRs are open: #330 (built on `android-activity`, by theoparis, opened 2026-12-10) and #581 ("experimental Android backend" with a small Java host plus wgpu, by 0xvasanth, opened 2026-12-15). The rendering path would be `gpui_renderer_wgpu` on Vulkan or GLES.
- **`gpui-mobile`** (github.com/itsbalamurali/gpui-mobile, 629 stars, last push 2026-12-14) supports iOS and Android arm64 (API 26+) through wgpu. It also provides an Android `GpuiPathPicker` that copies picked documents into the app cache. It is **not usable for Riffle**, for two reasons:
  - **License:** it is AGPL-3.0. Riffle is Apache-2.0, and GPL-family licenses are widely reported to conflict with App Store terms (VLC was pulled in 2011) **[unverified legal question; not legal advice]**.
  - **Fork mismatch:** it pins `gpui-pre =0.3.12`, while gpui-component 1.0.0 pins `gpui =0.3.0`.

**Web:** `gpui_platform_web` 0.3.0 runs gpui in the browser through WebAssembly and wgpu. It is relevant to option (f).

**Other blockers, whatever the framework:**

| Concern | iOS / iPadOS | Android |
|---|---|---|
| Graphics | Metal (gpui already uses it) | Vulkan or GLES through wgpu |
| Folder access | Document picker → security-scoped URL → bookmark data saved for later launches. `std::fs` then works inside `start/stopAccessingSecurityScopedResource`. | SAF `ACTION_OPEN_DOCUMENT_TREE` → `content://` URI plus `takePersistableUriPermission`. **`std::fs` does not work on content URIs.** Reads go through `ContentResolver.openFileDescriptor` (a raw fd can be handed to Rust) or a copy into app storage. Google warns that walking large trees is slow. |
| Processes | No `fork`/`exec` in the sandbox, so `std::process::Command` must be compiled out | Same in practice |
| Self-update | Not allowed: App Review rule 2.5.2 forbids downloading executable code | The store updates the app |
| Printing | `UIPrintInteractionController` or the share sheet (AirPrint) | `PrintManager` or a share intent |
| Distribution | $99/year Apple Developer Program. Individuals cannot get the fee waiver. App Review applies. | $25 one-time Play fee. New personal accounts need a closed test with 12 testers for 14 days. Developer verification starts 2026-09-30 in four countries and goes global in 2027. A free "limited distribution" account allows up to 50 devices. |

---

## 4. Options in detail

### (a) Keep gpui

- **What carries over:** the whole core, `riffle-brand` (resvg and Figtree), `theme.rs`, `pixels.rs`, `thumbs.rs`, the reader's render pipeline and most view code.
- **What is new:**
  - an `ios` cfg in `main.rs` (no `ProjectDirs`; use the app container's Application Support and Caches folders);
  - a touch-first shell: a sidebar that collapses into a sheet, larger hit targets, swipe and tap zones in the reader, and no hover-only buttons;
  - a small `riffle-ios` glue crate with `unsafe_code` allowed and a stated reason. It would hold a `UIDocumentPickerViewController` folder picker, bookmark persistence, the share sheet and print, and possibly `UIKeyCommand`s for pedals.

  The glue would be better contributed upstream as `prompt_for_paths` for iOS. The workspace denies `unsafe_code`, so objc2 calls cannot live in `riffle-app`.
- **Trade-off:** you are an early adopter of an experimental backend. Upgrades are pinned in lockstep with gpui-component (=0.3.0 today). If gpui-component lags gpui's iOS fixes, you inherit the lag.
- **Apple Pencil:** `touch_force` is exposed, but there is no PencilKit. Ink annotation would mean drawing strokes as gpui paths yourself. That is fine for simple pen and highlighter marks, far from what forScore offers. Leave it out of the MVP.

### (b) Shared Rust core + native UIs via UniFFI

- UniFFI 0.33.0 (crates.io, 2026-11-25) generates Swift and Kotlin bindings from Rust. Expose a `riffle-core` facade with these calls: `open_library(source)`, `list(folder)`, `pages(doc)`, `render_page(doc, index, size, preparation) -> bytes`, `thumbnail(...)`, `export_pdf(...)` and settings.
- SwiftUI gives you, for free:
  - Files and iCloud Drive folders;
  - PencilKit annotation layers;
  - `UIKeyCommand` for pedals;
  - AirPrint;
  - Split View and Stage Manager;
  - accessibility.

  Compose gives the Android equivalents.
- **Cost:** two more UIs to keep in step with the desktop. Best quality, highest upkeep. It is the natural fallback if the gpui spike fails, and it is reused for Android if gpui's Android backend stalls.

### (c) Flutter + flutter_rust_bridge

- flutter_rust_bridge 2.13.0 (2026-09-12). One Dart UI covers iOS and Android, and Rust renders pages to bytes that Flutter shows as images.
- It is the cheapest way to have both platforms at once. Pickers, SAF and print come from pub.dev plugins of varying quality **[unverified per plugin]**.
- It adds Dart and the Flutter toolchain to a Rust-only project, and the desktop stays on gpui.

### (d) Tauri 2 mobile

- Tauri 2.13.1 (2026-12-13). Tauri 2 has included iOS and Android since its 2024 stable release. The team said at the 2.0 release candidate that mobile is not yet "first class".
- The official fs plugin 2.7.0 fixed a panic on Android content URIs and accepts security-scoped paths on iOS. Full SAF trees need the community `tauri-plugin-android-fs`.
- The UI is HTML/CSS, which suits the site's styling. Large page bitmaps must cross IPC as PNG or WebP, or be tiled, which is slower than drawing on the GPU directly **[unverified; measure]**.

### (e) Slint or Dioxus

- **Slint 1.19.1** (2026-11-24) supports Android and iOS. iOS arrived as a tech preview in 1.12 in June 2025, Android has shipped since 1.3, and 1.15 added safe-area and virtual-keyboard support. It is mature enough, but it means rewriting a working UI in the `.slint` DSL, and pickers and print are still yours to write.
- **Dioxus 0.7.10** runs on mobile mainly through a webview. Its native renderer (Blitz) is still labelled experimental, so it has the same IPC and bitmap concerns as Tauri.
- Neither keeps more of Riffle's code than (a).

### (f) Web/PWA with the core in WASM

- The core crates are pure Rust: `riffle-fax` parses `&[u8]`, and `hayro`, `image`, `png`, `pdf-writer` and `miniz_oxide` are all pure Rust. They should compile to `wasm32` once `std::fs` is behind a source trait **[unverified build]**.
- With `gpui_platform_web`, even the gpui UI could run in a browser.
- **The iPad problem:** Safari on iOS does not support `showDirectoryPicker` (caniuse lists it as unsupported through Safari 27.2, and WebKit's position is "oppose"). A web app can only take individually picked files into OPFS or IndexedDB, so the "point Riffle at my tab folder" library model does not work there.
- It is worth doing later as a demo on the website. It is not the mobile product.

---

## 5. What ports as-is and what must change

I checked the crates for `std::process`, `cfg(windows)`, `std::fs`/`Path`, threads and `unsafe`.

| Crate or file | Verdict | Notes |
|---|---|---|
| `riffle-fax` | **Ports as-is** | `FaxDocument::parse(&[u8])`, `#![forbid(unsafe_code)]`, and depends only on `thiserror` |
| `riffle-scan` | **Ports as-is** | Pure geometry on bitmaps |
| `riffle-print::render_pdf` | **Ports as-is** | Pure `pdf-writer` and `miniz_oxide` |
| `riffle-print::open_with_system_viewer` | **Replace** | Spawns `explorer.exe`, `open` or `xdg-open` through `std::process::Command`. On mobile, hand the PDF bytes to the share sheet or print controller instead. |
| `riffle-library`: `natural`, `search::fuzzy_score`, `history`, `thumbnails::render_preview`, `encode_png` | **Ports as-is** | |
| `riffle-library`: `scan::list_folder`, `document`, `raster`, `search::search`, `thumbnails` (cache), `settings` | **Refactor** | These are path-based and call `std::fs::{read, metadata, read_dir}` directly. They work on iOS inside a security-scoped folder but **not on Android SAF**. Put reads behind a `Source` trait (list entries, read bytes, stat). Replace the absolute-path keys in `settings` (libraries, pinned, favorites, recents, last page, rotation) and in the thumbnail-cache hash with library-relative IDs. Apple advises against storing absolute container paths, because the app's container path can change **[unverified exact doc]**. |
| `riffle-library::raster::pdf_page` | **Watch memory** | Renders PDFs at 200 DPI into full-page buffers, which is fine on desktop. iOS kills apps under memory pressure, so add downscaled render sizes and use gpui's `on_memory_warning` hook to drop caches. |
| `riffle-brand` | **Ports as-is** | resvg and bundled fonts |
| `riffle-app/main.rs` `app_paths()` | **Change** | `directories::ProjectDirs` is a desktop concept, and its behaviour on iOS/Android is **[unverified]**. Use the platform's app-support and cache folders. The print spool uses `std::env::temp_dir`, which works on iOS (the sandbox tmp folder). |
| `riffle-app/update.rs`, `views/update.rs` | **Remove on mobile** | curl through `std::process::Command`, then spawning the installer. Not allowed on iOS (no process spawning, and App Review rule 2.5.2). Gate it with `cfg(not(any(target_os = "ios", target_os = "android")))`. |
| `riffle-app` background work | **Ports** | Everything goes through `cx.background_executor().spawn`. There are no raw threads except a `thread::sleep` in the updater. |
| `riffle-app` `prompt_for_paths` (workspace.rs, print.rs) | **Blocked on iOS** | Returns an error in gpui 0.3.0 and needs the glue crate or an upstream fix. |
| `riffle-app` `reveal_path`, `open_url` | **Adapt** | `reveal_path` is a no-op on iOS, so hide "Show in Explorer". `open_url` works. |
| `riffle-app` key bindings (`pagedown`, `right`, `space` → `NextPage`) | **Ready, if keys arrive** | Pedals in keyboard mode send arrow or Page keys (AirTurn manuals), which already match Riffle's reader bindings. Depends on gpui iOS delivering hardware key events, so check this in the spike. |
| `riffle-app` views (`shell.rs` ~1,000 lines, `workspace.rs` ~1,260, `folder`, `print`, `settings`, `tour`) | **Re-lay-out** | Desktop layout with sidebar, breadcrumb, hover affordances and context menus. Needs a compact/touch variant: tab bar or sheet navigation, long-press menus, and touch targets of at least 44 pt. |
| `riffle-setup` | **Not applicable** | Windows installer only |
| Workspace lints (`unsafe_code = "deny"`) | **Keep** | Put platform glue in its own crate with a documented `allow`. |

Roughly 6,500 of the ~18,200 lines (all of fax, scan, print and brand, plus most of library) are UI-free and port with little change. The ~8,000 lines of `riffle-app` port under option (a) with layout work, and must be rewritten under (b) to (e).

---

## 6. Phased plan and minimal viable mobile feature set

**Why iPad first:** musicians who read from a screen mostly use iPads. The established sheet-music readers (forScore, MobileSheets, Musicnotes) all centre on tablets and Bluetooth pedals. Riffle's pages are A4 scans, which are unreadable on a phone at arm's length. Landscape iPad gives a natural two-page spread.

| Phase | Weeks | Output |
|---|---|---|
| 0. Core refactor | 2–3 | `Source` trait (fs implementation now; iOS-bookmark and Android-fd implementations later), stable document IDs, a settings migration, render-size parameters, updater/process code gated by cfg. Desktop keeps working, and tests cover both sources. |
| 1. iPad spike (gate) | 2 | A Mac setup, a simulator and device build of `riffle-app` for `aarch64-apple-ios`, a minimal objc2 folder picker with bookmark, and the reader with pinch, swipe and pedal keys. Go/no-go written up in `docs/research/`. |
| 2. iPad MVP | 6–8 | A touch shell, the MVP features below, a TestFlight build from CI (macOS runner), and App Store submission. Privacy label: "Data Not Collected". |
| 3. iPhone | ~2 | Compact layout: single page, reader in full screen. |
| 4. Android | reassess Q2 2027 | gpui backend if upstream has merged one. Otherwise Compose over a UniFFI facade of the Phase 0 core. Library model: a SAF tree with an import-to-app-storage cache. |
| Later | — | Apple Pencil ink layer, iCloud sync of settings (`NSUbiquitousKeyValueStore`) **[unverified fit]**, set lists, a web demo through `gpui_platform_web`. |

**Mobile MVP (iPad):**

1. **Add a library folder** from Files, iCloud Drive or a USB drive through the document picker, remembered with a bookmark.
2. **Browse** folders as a thumbnail grid, with Favorites and Recents, and search by title.
3. **Read** in single-page or landscape two-page spread mode. Turn pages by tapping the edge zones, swiping, or pressing a **Bluetooth pedal** (arrow and Page keys). Pinch to zoom. Night mode.
4. **Clean scans**: the existing crop and auto-rotate switches.
5. **Remember** the last page and rotation per document.
6. **Share / print / save as PDF** through the system share sheet, which also covers AirPrint.
7. **Open in Riffle** from Files or other apps' share sheets for single documents (file associations for `.001`, `.dcx`, `.sci`, PDF and images).

Left out of the MVP: Pencil annotation, the print-preview dialog (the share sheet replaces it), the interactive tour, multi-library settings UI, the updater.

**Offline-first:** the app needs no network at all. iCloud Drive folders can contain files that are not downloaded yet. Reads must go through `NSFileCoordinator` and trigger downloads, otherwise thumbnails come back empty **[unverified behaviour; test on device]**.

**Performance on large scans:** fax pages are small (1-bit, about 1728×2200). Multi-page PDFs at 200 DPI are the heavy case. Render to the screen size, keep a few pages in an LRU, and drop the LRU on memory warnings.

**Cost of free distribution:**
- iOS: $99/year. The individual fee waiver does not exist; Apple's waiver is for non-profits, schools and government only.
- Android Play: $25 once, plus the 12-tester, 14-day closed test.
- F-Droid or a direct APK will need Google developer verification from 2027 (globally).
- Neither store takes a commission on a free app with no in-app purchases.

---

## Sources

**Local, primary (crates as published on crates.io):**
- `gpui-0.3.0/README.md`, `build.rs`, `src/gestures.rs`, `Cargo.toml`
- `gpui_platform-0.3.0/src/gpui_platform.rs`, `Cargo.toml`
- `gpui_platform_ios-0.3.0/src/ios/{platform,window,events,text_input}.rs`, `examples/ios/build-simulator.sh`
- `gpui_platform_web-0.3.0/Cargo.toml.orig`; `gpui-component-1.0.0/Cargo.toml`, `src/carousel/scroll_mask.rs`
- Riffle: `Cargo.toml`, `crates/*/Cargo.toml`, `crates/riffle-library/src/{raster,document,settings,thumbnails,scan}.rs`, `crates/riffle-print/src/lib.rs`, `crates/riffle-app/src/{main,update,actions}.rs`, `views/{update,reader,print}.rs`, `workspace.rs`

**gpui and forks:**
- https://github.com/zed-industries/gpui (README: "iOS support is experimental")
- https://api.github.com/repos/zed-industries/gpui/contents/crates (lists `gpui_platform_ios`; no Android crate)
- https://raw.githubusercontent.com/zed-industries/gpui/main/crates/gpui_platform_ios/src/ios/platform.rs (file picker still unimplemented on main)
- https://github.com/zed-industries/gpui/pull/330 and https://github.com/zed-industries/gpui/pull/581 (Android backend drafts)
- https://github.com/zed-industries/gpui/issues/719, https://github.com/zed-industries/gpui/issues/720 (iOS text input)
- https://gpui.rs/docs/ (platform list: macOS, Windows, Linux/FreeBSD, Web)
- https://github.com/itsbalamurali/gpui-mobile and its `Cargo.toml` (AGPL-3.0, `gpui-pre =0.3.12`)

**Other frameworks (versions from the crates.io API, 2026-12-18):**
- uniffi 0.33.0: https://crates.io/crates/uniffi, https://github.com/mozilla/uniffi-rs
- flutter_rust_bridge 2.13.0: https://crates.io/crates/flutter_rust_bridge, https://github.com/fzyzcjy/flutter_rust_bridge
- tauri 2.13.1: https://crates.io/crates/tauri; https://v2.tauri.app/blog/tauri-2-0-0-release-candidate/; https://v2.tauri.app/release/fs/v2.7.0/; https://docs.rs/crate/tauri-plugin-android-fs/latest
- slint 1.19.1: https://slint.dev/blog/slint-1.12-released, https://slint.dev/blog/slint-1.15-released, https://slint.dev/blog/slint-1.17-released, https://docs.slint.dev/latest/docs/slint/guide/platforms/ios
- dioxus 0.7.10: https://crates.io/crates/dioxus, https://docs.rs/crate/dioxus-native/0.7.7

**Platforms and stores:**
- Android SAF: https://developer.android.com/training/data-storage/shared/documents-files
- Android developer verification: https://developer.android.com/developer-verification, https://developer.android.com/developer-verification/guides/limited-distribution.md.txt
- F-Droid open letter: https://f-droid.org/en/2026/02/24/open-letter-opposing-developer-verification.html
- Play registration fee: https://support.google.com/googleplay/android-developer/answer/6112435
- Play closed-testing rule: https://support.google.com/googleplay/android-developer/answer/14151465
- Apple fee waiver (organizations only): https://developer.apple.com/support/fee-waiver
- Apple directory access: https://developer.apple.com/documentation/uikit/providing-access-to-directories (the page body did not load. The API names in §3 are standard UIKit/Foundation, but check details there **[partially unverified]**.)
- iOS Safari `showDirectoryPicker`: https://caniuse.com/mdn-api_window_showdirectorypicker, https://web-platform-dx.github.io/web-features-explorer/features/file-system-access
- Page-turn pedals: https://www.mcgill.ca/library/files/library/bt200_manual.pdf, https://www.mcgill.ca/library/files/library/bt_105_manual.pdf, https://help.musicnotes.com/hc/en-us/articles/205183375-Hands-Free-PageTurn-Support
- App Review rule 2.5.2 (no downloaded executable code): https://developer.apple.com/app-store/review/guidelines/ **[not re-fetched today]**
