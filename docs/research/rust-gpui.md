# Research: building a strict, polished, cross-platform Rust + GPUI desktop app

*Researched 2026-12-18. Sources are primary (crates.io API, docs.rs, gpui.rs, GitHub, doc.rust-lang.org, cargo-deny docs) unless marked otherwise. Items marked **[unverified]** were not confirmed against a primary source and need a check before you rely on them.*

Target app: a viewer and browser for scanned guitar-tab pages stored as CCITT G3 fax files (`.001`). It needs a Drive-style folder browser with thumbnails and a preview pane, a single-window shell, a page viewer with zoom and pan, printing, and export.

---

## 0. TL;DR (the decisions)

| Topic | Recommendation |
|---|---|
| Toolchain | Pin **Rust 1.100.0** (released 2026-11-12) in `rust-toolchain.toml`. Use edition 2024 and resolver 3. GPUI has **no MSRV** and tracks latest stable. |
| UI framework | **`gpui` 0.3.0 + `gpui_platform` 0.3.0**, from crates.io (released 2026-12-09, Apache-2.0, new standalone repo). Pin both with `=` and upgrade them together. |
| Components | **`gpui-component` 1.0.0** (2026-12-14, Apache-2.0, Longbridge). It pins `gpui = "=0.3.0"`, ships **Lucide** icons, and includes Sidebar, Tree, Table, VirtualList, Breadcrumb, Dock, Tab, Popover, Menu, Dialog, Notification, Kbd, Skeleton, Slider, and more. |
| Bitmap display | Decode on a background task to BGRA, wrap it in `Arc<RenderImage>`, and pass it to `img(...)` (`ImageSource::Render`). Evict with `cx.drop_image`. |
| Zoom and pan | `on_pinch` (`PinchEvent.delta`), `on_scroll` (`ScrollEvent`, Ctrl/Cmd+wheel zooms), and `on_mouse_down/move/up` to drag-pan. Use a precomputed grayscale mip pyramid for downscaled views. |
| Decoder | **Write our own** T.4 (MH plus MR/2-D) and T.6 decoder. `fax` 0.3.0 is **1-D G3 only** (no MR) and needs a leading EOL. Use it as a differential-test oracle. |
| Printing | Use a **per-OS native path with a shared page model**. Windows: `PrintDlgExW` plus GDI `StretchDIBits`. macOS: a PDF from `pdf-writer`, then PDFKit `PDFDocument` print operation. Linux: a PDF through the **xdg-desktop-portal Print** API (`ashpd` 0.14), with `lp` (CUPS) as fallback. |
| PDF export | **`pdf-writer` 0.16.0**. It can embed pages losslessly as `CCITTFaxDecode` (G4, `K=-1`) image streams. |
| File dialogs | GPUI built-in `cx.prompt_for_paths` / `prompt_for_new_path` (portal-backed on Linux). Add `rfd` 0.18 only if you need filters or extra features. |
| Errors | `thiserror` 2.0.x in library crates. `anyhow` 1.0.x only in the app/UI crates, because GPUI's own APIs return `anyhow::Result`. |
| Tests | `proptest` 1.12, `insta` 1.49, `#[gpui::test]` / `#[gpui::property_test]`, `cargo-fuzz` (`libfuzzer-sys` 0.4.13), and `cargo-nextest`. |
| Supply chain | `cargo-deny` 0.22.3 and Cargo's built-in `unused_dependencies` lint (stable in 1.100). |
| Packaging | `cargo-packager` 0.11.8 (.msi/.exe NSIS, .app/.dmg, .deb/.AppImage/pacman) and `winresource` 0.1.34 for the Windows exe icon and version info. |

---

## 1. Rust clean code and strictness

### 1.1 Principles (Rust API Guidelines and Clippy)
- Follow the Rust API Guidelines checklist: naming (`C-CASE`, `C-CONV` for `as_`/`to_`/`into_`), `C-COMMON-TRAITS`, `C-GOOD-ERR`, `C-NEWTYPE`, `C-CUSTOM-TYPE` (no bool params), `C-STRUCT-PRIVATE`, `C-FAILURE` (document `# Errors` and `# Panics`). Source: https://rust-lang.github.io/api-guidelines/checklist.html
- Lints are configured in `Cargo.toml` with `[lints]` / `[workspace.lints]` per tool (`rust`, `clippy`, `cargo`). `priority` is a signed integer, and lower values are overridden by higher ones, so groups get `priority = -1`. Source: https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section
- **New in 2026: Cargo has its own lints** (`[lints.cargo]`), including `unused_dependencies` (style/warn), `unused_workspace_dependencies`, `missing_lints_inheritance`, `redundant_homepage`, and `non_kebab_case_*`. Source: https://doc.rust-lang.org/cargo/reference/lints.html. Rust 1.100 (2026-11-12) also added a Cargo `min-publish-age` setting (secondary coverage: https://phoronix.com/news/Rust-1.100-Released). **[unverified against the release notes]** This is worth enabling as supply-chain hygiene.
- Zed's GPUI repo itself is relatively lax: it allows `clippy::style`, `type_complexity`, `too_many_arguments`, and `large_enum_variant`, and denies `dbg_macro`, `todo`, `redundant_clone`, and `disallowed_methods`. It also sets `unreachable_pub = "warn"`. Source: https://raw.githubusercontent.com/zed-industries/gpui/main/Cargo.toml. We go stricter, but borrow its `type_complexity` and `too_many_arguments` allowances because GPUI listener closures trip both constantly.
- `module_name_repetitions` moved from pedantic to restriction (Clippy PR #13541, per the Clippy CHANGELOG: https://rust.googlesource.com/rust/+/refs/heads/beta/src/tools/clippy/CHANGELOG.md), so it no longer needs allowing.

### 1.2 Workspace layout

Crate names below are placeholders: rename the `tabs-` prefix to the product name.

```
Cargo.toml               # [workspace], [workspace.package], [workspace.dependencies], [workspace.lints], profiles
rust-toolchain.toml
clippy.toml  rustfmt.toml  deny.toml
crates/
  tabs-codec/    # pure: T.4 MH/MR + T.6 decoder (+ encoder for G4 PDF embedding). #![forbid(unsafe_code)], no deps but thiserror.
  tabs-format/   # pure: Ulead ".001" container/header parsing -> FaxPage { width, height, resolution, encoding, bytes }.
  tabs-raster/   # pure: 1-bpp bitmap type, aspect correction (98 vs 196 lpi), area-average downscale -> Gray8 mips, -> BGRA.
  tabs-library/  # domain: folder scanning, Document/Page model, thumbnail cache (directories), settings (serde+toml), notify watcher.
  tabs-print/    # PDF export (pdf-writer) + per-OS print backends. The ONLY crate allowed `unsafe` (windows/objc2), module-scoped.
  tabs-ui/       # gpui views: Shell, Sidebar, FolderBrowser, Preview, PageViewer, PrintDialog glue, theme, actions/keymap.
  tabs-app/      # bin: main(), logging, panic hook, single-instance, CLI args (open file), platform menus, windows_subsystem.
fuzz/                    # cargo-fuzz targets (excluded from workspace members): decode_t4, decode_t6, parse_001
xtask/ (optional)        # icon generation, packaging helpers
tests/fixtures/          # the sample .001 files + golden PNGs
```

Rules:
- The dependency direction is strictly `app -> ui -> {library, print} -> {raster, format} -> codec`. Only `tabs-ui` and `tabs-app` depend on `gpui`, so the pure crates build and test on any CI runner in seconds and can be fuzzed.
- Errors: each library crate has one `#[non_exhaustive]` `thiserror` enum per module boundary, for example `DecodeError { UnexpectedEof { line: u32 }, InvalidCode { line: u32, bit_pos: u64 }, LineTooLong { .. } }`. The UI layer converts them to user-facing messages. `anyhow` is confined to `tabs-ui`/`tabs-app`, because GPUI returns `anyhow::Result` from `open_window` and tasks use `detach_and_log_err` (https://gpui.rs/docs/).
- Decoder robustness is a correctness requirement: never panic on input. Bound every allocation by header-declared dimensions with hard caps (for example width at most 8192 and height at most 16384). Return a partial page plus an error for damaged rows, since fax data is often damaged.

### 1.3 `Cargo.toml` (workspace root)

```toml
[workspace]
resolver = "3"
members = ["crates/*"]
exclude = ["fuzz"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.100"          # = pinned toolchain; also drives clippy's `msrv`
license = "Apache-2.0"          # match gpui/gpui-component (Apache-2.0)
publish = false
repository = "https://example.invalid/tabs"   # placeholder

[workspace.dependencies]
# UI: pin exactly; gpui-component 1.0.0 itself requires gpui =0.3.0
gpui            = "=0.3.0"
gpui_platform   = { version = "=0.3.0", default-features = false }
gpui-component  = "=1.0.0"
# pure / domain
thiserror       = "2.0.21"
anyhow          = "1.0.105"
serde           = { version = "1", features = ["derive"] }
toml            = "1.2.3"
directories     = "6.0.0"
notify          = "9.0.0"       # same major gpui-component already pulls in
tracing         = "0.1.41"
tracing-subscriber = { version = "0.3.24", features = ["env-filter", "fmt"] }
image           = { version = "0.25.10", default-features = false, features = ["png"] }  # gpui uses 0.25.10
pdf-writer      = "0.16.0"
# platform (match versions already in gpui's tree to avoid duplicates)
windows         = "0.62"        # gpui + gpui-component use 0.62; verify with `cargo tree -d`
objc2           = "0.6"
objc2-foundation = "=0.3.2"     # gpui pins =0.3.2
objc2-app-kit   = "0.3.2"
objc2-pdf-kit   = "0.3.2"
ashpd           = { version = "0.14", default-features = false, features = ["print"] }  # gpui already uses ashpd 0.14
# dev
proptest        = "1.12.0"
insta           = { version = "1.49.0", features = ["yaml"] }
fax             = "0.3.0"       # dev-only differential oracle

[workspace.lints.rust]
unsafe_code                   = "deny"     # deny (not forbid) so tabs-print can #[expect] per module; pure crates add #![forbid(unsafe_code)]
unsafe_op_in_unsafe_fn        = "deny"
missing_docs                  = "warn"
missing_debug_implementations = "warn"
unreachable_pub               = "warn"
unused_qualifications         = "warn"
unused_lifetimes              = "warn"
unused_macro_rules            = "warn"
redundant_lifetimes           = "warn"
single_use_lifetimes          = "warn"
trivial_casts                 = "warn"
trivial_numeric_casts         = "warn"
let_underscore_drop           = "warn"
meta_variable_misuse          = "warn"
non_ascii_idents              = "deny"
rust_2018_idioms              = { level = "warn", priority = -1 }
unexpected_cfgs               = "warn"

[workspace.lints.clippy]
# --- groups ---
correctness = { level = "deny", priority = -1 }
suspicious  = { level = "deny", priority = -1 }
complexity  = { level = "warn", priority = -1 }
perf        = { level = "warn", priority = -1 }
style       = { level = "warn", priority = -1 }
pedantic    = { level = "warn", priority = -1 }
nursery     = { level = "warn", priority = -1 }
cargo       = { level = "warn", priority = -1 }

# --- restriction picks: panics & debugging ---
unwrap_used                 = "deny"
expect_used                 = "warn"   # allowed only via #[expect(clippy::expect_used, reason = "...invariant...")]
panic                       = "deny"
todo                        = "deny"
unimplemented               = "deny"
unreachable                 = "warn"
dbg_macro                   = "deny"
print_stdout                = "deny"   # use tracing
print_stderr                = "deny"
exit                        = "deny"
get_unwrap                  = "deny"
unwrap_in_result            = "deny"
panic_in_result_fn          = "deny"
indexing_slicing            = "warn"   # deny in codec via crate attr (see below)
string_slice                = "deny"
missing_assert_message      = "warn"
# --- restriction picks: attributes & unsafe hygiene ---
allow_attributes            = "deny"   # force #[expect(...)] which errors when no longer needed
allow_attributes_without_reason = "deny"
undocumented_unsafe_blocks  = "deny"
multiple_unsafe_ops_per_block = "deny"
mem_forget                  = "deny"
# --- restriction picks: correctness / clarity ---
as_conversions              = "warn"   # prefer From/TryFrom; centralise pixel casts in one `units` module
lossy_float_literal         = "deny"
float_cmp_const             = "deny"
clone_on_ref_ptr            = "warn"
rc_buffer                   = "warn"
rc_mutex                    = "deny"
map_err_ignore              = "warn"
error_impl_error            = "warn"
try_err                     = "warn"
let_underscore_must_use     = "deny"
let_underscore_untyped      = "warn"
wildcard_enum_match_arm     = "warn"
rest_pat_in_fully_bound_structs = "warn"
verbose_file_reads          = "warn"
format_push_string          = "warn"
str_to_string               = "warn"
if_then_some_else_none      = "warn"
empty_structs_with_brackets = "warn"
infinite_loop               = "warn"
renamed_function_params     = "warn"
unused_result_ok            = "warn"
iter_over_hash_type         = "warn"   # deterministic UI ordering
assertions_on_result_states = "warn"
tests_outside_test_module   = "warn"
cfg_not_test                = "warn"
mod_module_files            = "deny"   # use `foo.rs` + `foo/`, never `foo/mod.rs`
shadow_unrelated            = "warn"

# --- pragmatic allowances (each documented) ---
type_complexity        = "allow"  # gpui listener/closure types (Zed allows too)
too_many_arguments     = "allow"  # gpui render helpers take (window, cx, ...) ; revisit
must_use_candidate     = "allow"  # noisy on builder-style gpui element fns
multiple_crate_versions = "allow" # gpui tree has unavoidable dupes; policed by cargo-deny instead
future_not_send        = "allow"  # gpui foreground tasks are intentionally !Send
redundant_pub_crate    = "allow"  # conflicts with rustc `unreachable_pub`
option_if_let_else     = "allow"  # nursery style preference; often less readable
significant_drop_tightening = "allow" # nursery false positives with gpui borrows

[workspace.lints.rustdoc]
broken_intra_doc_links = "deny"
private_intra_doc_links = "warn"
bare_urls = "warn"

[workspace.lints.cargo]
unused_dependencies = "deny"     # built into Cargo (stable as of 1.100)
```

Each member crate contains `[lints] workspace = true`. The Cargo lint `missing_lints_inheritance` warns if you forget it.

Add these per-crate tightening attributes at the crate root:
```rust
// crates/tabs-codec/src/lib.rs  (and tabs-format, tabs-raster)
#![forbid(unsafe_code)]
#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects, clippy::as_conversions)]
```
`arithmetic_side_effects` is too noisy in UI pixel math but exactly right for a bit-level decoder that parses untrusted input.

Notes:
- Lint names verified on clippy.rust-lang.org (excerpt): `allow_attributes`, `allow_attributes_without_reason`, `as_conversions`, `arithmetic_side_effects`, `clone_on_ref_ptr`, `absolute_paths`, `cfg_not_test`, `assertions_on_result_states`, and `cast_*` (pedantic). Source: https://clippy.rust-lang.org/stable/index.html. The rest are long-standing restriction lints, but **[unverified]** for exact group membership in Clippy 1.100. Clippy reports a misspelt or removed name through `unknown_lints`, so run `cargo clippy --workspace --all-targets` once after copying.
- Pedantic `cast_possible_truncation`, `cast_sign_loss`, and `cast_precision_loss` will fire on `f32`↔`u32` pixel math. Put all such conversions in one small `units.rs` with checked helpers and one documented `#[expect]`.

### 1.4 `clippy.toml`
Option names and defaults come from https://doc.rust-lang.org/clippy/lint_configuration.html.
```toml
# msrv is read from workspace.package.rust-version
allow-unwrap-in-tests          = true
allow-expect-in-tests          = true
allow-panic-in-tests           = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests           = true
allow-dbg-in-tests             = false
too-many-lines-threshold       = 80     # default 100
cognitive-complexity-threshold = 15     # default 25
excessive-nesting-threshold    = 5      # default 0 (off)
max-fn-params-bools            = 1      # default 3 -> forces enums (API guideline C-CUSTOM-TYPE)
check-private-items            = true   # missing_errors_doc/panics_doc on private fns too
missing-docs-in-crate-items    = true
avoid-breaking-exported-api    = false  # app, not a published lib: let clippy suggest API fixes
doc-valid-idents = ["CCITT", "T.4", "T.6", "G3", "G4", "Ulead", "GPUI", "PDFKit", "CUPS", "XDG", ".."]  # ".." keeps defaults
disallowed-methods = [
  { path = "std::thread::sleep",   reason = "blocks the UI thread; use cx.background_executor().timer(..)" },
  { path = "std::process::exit",   reason = "skips destructors / settings flush; quit via cx.quit()" },
  { path = "std::env::set_var",    reason = "unsound with threads (unsafe in edition 2024)" },
  { path = "std::fs::read_dir",    reason = "use tabs_library::fs::scan (sorted, filtered, error-typed)" },
]
disallowed-types = [
  { path = "std::collections::HashMap", reason = "use IndexMap/BTreeMap for deterministic UI order, or FxHashMap for caches" },
]
```

### 1.5 `rustfmt.toml` (stable options only)
```toml
edition        = "2024"
style_edition  = "2024"
max_width      = 100
newline_style  = "Unix"
use_field_init_shorthand = true
use_try_shorthand        = true
# Nightly-only (ignored with a warning on stable). If wanted, run `cargo +nightly fmt` in a dedicated CI job:
# imports_granularity = "Module"
# group_imports       = "StdExternalCrate"
# wrap_comments       = true
# format_code_in_doc_comments = true
```
Reference: https://rust-lang.github.io/rustfmt/

### 1.6 `deny.toml` (cargo-deny 0.22.3, released 2026-12-03)
Keys come from https://embarkstudios.github.io/cargo-deny/checks/cfg.html, .../advisories/cfg.html and .../bans/cfg.html.
```toml
[graph]
targets = [
  "x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc",
  "x86_64-apple-darwin", "aarch64-apple-darwin",
  "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
]
all-features = true

[advisories]
unmaintained = "all"        # default "workspace"
unsound      = "all"
yanked       = "deny"       # default "warn"
ignore = [
  # { id = "RUSTSEC-YYYY-NNNN", reason = "...", expiry = "2027-03-01" },
]

[licenses]
confidence-threshold = 0.93
allow = [
  "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "MIT", "MIT-0", "BSD-2-Clause", "BSD-3-Clause",
  "ISC", "Zlib", "Unicode-3.0", "CC0-1.0",   # notify 9 is CC0-1.0
  "BSL-1.0", "MPL-2.0", "NCSA",              # NCSA: libfuzzer-sys (fuzz only)
]
# exceptions = [{ crate = "some-crate", allow = ["OFL-1.1"] }]

[bans]
multiple-versions = "warn"   # gpui's tree has real dupes (windows-sys etc.); tighten later with skip/skip-tree
wildcards         = "deny"
highlight         = "simplest-path"
deny = [
  { crate = "openssl", use-instead = "rustls" },
]
skip-tree = [
  { crate = "windows-sys", reason = "transitive deps pin different windows-sys majors" },
]

[bans.std-replacements]     # flags crates now in std (e.g. once_cell, lazy_static)
scope = "workspace"

[sources]
unknown-registry = "deny"
unknown-git      = "deny"
```

### 1.7 MSRV policy
- GPUI states it makes **no MSRV guarantee**, tracks latest stable, and multithreaded web builds need nightly (https://github.com/zed-industries/gpui). Its workspace sets no `rust-version`.
- Policy: **MSRV = the pinned toolchain**. Bump `rust-toolchain.toml` and `rust-version` together within two weeks of each stable release, in a dedicated PR that also bumps GPUI if needed. Rust 1.100.0 shipped 2026-11-12, so 1.101 is expected around 2026-12-24 on the 6-week cadence.
```toml
# rust-toolchain.toml
[toolchain]
channel    = "1.100.0"
components = ["rustfmt", "clippy"]
profile    = "minimal"
```

### 1.8 Profiles
Zed/GPUI use `release: debug="limited", lto="thin", codegen-units=1` and `opt-level=3` for proc-macro and `taffy`/`resvg` in dev (https://raw.githubusercontent.com/zed-industries/gpui/main/Cargo.toml).
```toml
[profile.dev]
debug = "limited"
[profile.dev.package."*"]
opt-level = 2                 # deps fast in dev (image decode, taffy, resvg)
[profile.dev.package.tabs-codec]
opt-level = 2                 # decoding full pages in debug otherwise feels slow

[profile.release]
opt-level     = 3
lto           = "thin"
codegen-units = 1
debug         = "line-tables-only"   # symbolicated panic backtraces, small binary
split-debuginfo = "packed"
strip         = "none"
# keep panic = "unwind" (default): GPUI/Zed do not set abort; our panic hook logs + writes crash file either way

[profile.release.package.tabs-codec]
overflow-checks = true        # defence in depth on untrusted input (cheap)

[profile.dist]                # used by packaging
inherits = "release"
lto      = "fat"
```
**Windows release note:** a native `--release` GPUI build needs the Windows SDK's `fxc.exe` for shaders. Set `GPUI_FXC_PATH` if it is not found (https://gpui.rs/docs/platforms/windows/). Add `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` to `main.rs` so no console window appears.

### 1.9 Testing strategy
| Layer | Tooling | What |
|---|---|---|
| codec | unit, **proptest 1.12.0**, **cargo-fuzz** | Unit: each MH/MR code table entry and EOL/RTC/fill handling. Property: `encode_g4(bitmap)` → our `decode_t6` == bitmap. Random run-lengths → MH encode → decode. Differential: our MH and G4 decoders vs `fax` 0.3.0 (dev-dep) on random and fixture input. Fuzz: `decode_t4`, `decode_t6` and `parse_001` must never panic or exceed the allocation cap (`libfuzzer-sys` 0.4.13, nightly, Linux CI). |
| format/raster | unit + **insta 1.49.0** | Snapshot the header parse of every fixture (`assert_yaml_snapshot!`). Golden test: decode every `tests/fixtures/*.001`, then compare against a committed PNG (or a hash plus dimensions snapshot). |
| library | unit + tempdir | Scanning, sort order, cache keying and invalidation, settings round-trip (serde/toml). |
| ui | **`#[gpui::test]`** with `TestAppContext` / `VisualTestContext`, `#[gpui::property_test]` | Navigation stack (back/forward), actions and keybindings dispatch, zoom math (`zoom_about(point)` invariants), and selection. Use `run_until_parked()` and `advance_clock()` for deterministic async (https://gpui.rs/docs/concepts/testing/). Enable the `test-support` feature on the `gpui` dev-dependency. |
| all | **cargo-nextest**, `cargo test --doc` | Doc examples on public APIs. |

### 1.10 CI matrix (GitHub Actions sketch)
```yaml
jobs:
  lint:
    runs-on: ubuntu-24.04
    steps: [checkout, rust-toolchain(from file), rust-cache,
            "cargo fmt --all --check",
            "cargo clippy --workspace --all-targets --all-features -- -D warnings",
            "RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps",
            "cargo deny check"]   # taiki-e/install-action: cargo-deny, cargo-nextest
  test:
    strategy: { fail-fast: false, matrix: { os: [ubuntu-24.04, windows-2025, macos-15] } }
    runs-on: ${{ matrix.os }}
    steps:
      - if: runner.os == 'Linux'
        run: sudo apt-get install -y build-essential pkg-config libfontconfig-dev libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1
      - run: cargo nextest run --workspace --all-features
      - run: cargo build --release -p tabs-app   # proves fxc.exe (Windows) / Metal toolchain (macOS) work
  fuzz-smoke:
    runs-on: ubuntu-24.04
    steps: ["cargo +nightly fuzz run decode_t4 -- -max_total_time=60", "... decode_t6", "... parse_001"]
  package:   # on tags
    matrix: [windows-2025, macos-15, ubuntu-22.04]   # build Linux on the OLDEST glibc you support
    steps: ["cargo packager --release --profile dist"]
```
The Linux package list comes from https://gpui.rs/docs/platforms/linux/. Note **macOS needs full Xcode, not just the CLT** (GitHub's macOS images have it), unless you enable `gpui_platform/runtime_shaders` (https://gpui.rs/docs/platforms/macos/).

---

## 2. GPUI today (0.3.0)

### 2.1 Status and how to depend
- **Published on crates.io:** `gpui` 0.3.0 and `gpui_platform` 0.3.0, both released **2026-12-09**, Apache-2.0, repo https://github.com/zed-industries/gpui (crates.io API: https://crates.io/api/v1/crates/gpui, https://crates.io/api/v1/crates/gpui_platform). Earlier 0.2.x (Oct 2025) and the 2022 0.1.0 are older or yanked.
- Zed's announcement "GPUI has its own repository" (Nathan Sobo, 2026-12-09) says Zed keeps merge rights, new core features start as discussions, component kits live in their own repos, and gpui.rs hosts docs and a showcase: https://zed.dev/blog/gpui-own-repository
- The **official install** is `cargo add gpui gpui_platform --features gpui_platform/font-kit,gpui_platform/wayland,gpui_platform/x11`. Standalone apps call `gpui_platform::application()`, and libraries depend on `gpui` only (https://gpui.rs/docs/installation/).
- **Versioning:** GPUI is pre-1.0 and every minor release can break. **Upgrade `gpui` and `gpui_platform` together**: mixing copies yields two distinct `App` types. Check with `cargo tree -d` (https://gpui.rs/docs/reference/versioning/). Release notes and a migration guide are at /docs/reference/release-notes/ and /docs/reference/migrations/.
- **Recommendation:** depend on crates.io with exact pins (`=0.3.0`), not a git rev. There is now a real release stream, and `gpui-component` 1.0.0 pins `gpui = "=0.3.0"` exactly (crates.io deps API), so a git rev would split the graph.
- **Watch out for look-alike crates.** `gpui-pre` 0.3.16 is a snapshot of `zed@344bcda` (https://crates.io/api/v1/crates/gpui-pre). `gpui-fast` 0.1.23 is Longbridge's optimized derivative (https://crates.io/api/v1/crates/gpui-fast). `gpui-box` and `open-gpui` are unofficial. Do not mix them with the official crate.

### 2.2 Platform backends and system requirements
Sources: https://gpui.rs/docs/platforms/windows/, /macos/, /linux/ and the README.

| OS | Renderer / text | Build requirements | Feature flags on `gpui_platform` |
|---|---|---|---|
| Windows 10/11 | **Direct3D 11**, DirectWrite, Win32 | MSVC C++ build tools + Windows 10/11 SDK (`x86_64-`/`aarch64-pc-windows-msvc`). Release builds need SDK `fxc.exe` (`GPUI_FXC_PATH` override). The GNU toolchain is not covered. | none |
| macOS | **Metal**, shader target macOS 12.0 | **Full Xcode** (`xcrun --sdk macosx metal --version` must work), or the `runtime_shaders` feature | `font-kit` (**required for text**) |
| Linux / FreeBSD | wgpu-based (repo has `gpui_renderer_wgpu`). Needs a Vulkan or OpenGL-capable driver. | Debian/Ubuntu: `build-essential pkg-config libfontconfig-dev libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1` (Fedora and Arch equivalents on the page) | `wayland` and/or `x11` (**at least one, none by default**) |

- With both Linux backends enabled, GPUI picks Wayland when `WAYLAND_DISPLAY` is set and otherwise X11. It **does not fall back** if the chosen display fails. The compositor must support `xdg-shell`.
- **Native file dialogs on Linux need `xdg-desktop-portal` plus a backend.** Document this in the .deb dependencies and the AppImage notes.
- No official minimum OS versions are stated for Windows, macOS or Linux. Test on the oldest target, and build Linux artifacts on an old glibc runner.
- Optional `gpui_platform` features: `inspector` (element inspector, great during design polish) and `test-support`.

### 2.3 Core concepts (APIs as of 0.3.0)
Sources: https://gpui.rs/docs/, https://docs.rs/gpui/0.3.0/gpui/

- **App bootstrap:** `gpui_platform::application().run(|cx: &mut App| { cx.open_window(WindowOptions{..}, |window, cx| cx.new(|cx| Shell::new(window, cx))).detach_and_log_err(cx); cx.activate(true); })`, with `QuitMode::LastWindowClosed`.
- **Entities:** `Entity<T>` is a handle to app-owned state, created with `cx.new(..)`. `WeakEntity<T>` lets background code update it without keeping it alive. Mutate state, then call `cx.notify()` to re-render.
- **Views:** implement `Render for T { fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement }`. Elements are flexbox `div()`s styled Tailwind-style (`.flex().size_full().gap_2()`).
- **Contexts:** `App`, `Context<T>` (deref to App plus entity-specific helpers like `cx.listener`), `Window`, and `AsyncApp`.
- **Actions and keys** (https://gpui.rs/docs/concepts/actions/):
  - `actions!(viewer, [ZoomIn, ZoomOut, FitWidth, FitPage, ActualSize, NextPage, PrevPage, GoBack, GoForward, Print]);`
  - `cx.bind_keys([KeyBinding::new("cmd-=", ZoomIn, Some("PageViewer")), ...]);`
  - Elements use `.key_context("PageViewer").track_focus(&self.focus).on_action(cx.listener(Self::zoom_in))`.
  - The deepest context wins, and later bindings override earlier ones, so a user keymap can be layered on top.
  - Menus and the command palette can dispatch the same actions (`cx.set_menus(..)`).
  - Data-carrying actions use `#[derive(Action)]` with `#[action(namespace = ..)]`, plus `serde::Deserialize + JsonSchema` or `#[action(no_json)]`.
  - **[unverified]** whether a `secondary-` keystroke prefix (Cmd on macOS, Ctrl elsewhere) is supported. `PinchEvent` exposes `secondary()` on modifiers, but keymap syntax was not confirmed, so bind per OS with `cfg!` if needed.
- **Focus** (https://gpui.rs/docs/concepts/focus/): `cx.focus_handle()`, `.track_focus(&h)`, `window.focus(&h, cx)`, the `Focusable` trait, `.tab_stop(true).tab_index(n)`, and `window.focus_next/prev`. GPUI does **not** bind Tab, so bind it yourself. Keyboard-first navigation is our job.
- **Virtualized lists:** `uniform_list(id, count, |range, window, cx| -> Vec<impl IntoElement>)` with `UniformListScrollHandle` (fixed row height), and `list(ListState, ..)` for variable heights. For a thumbnail grid, use `uniform_list` where each row renders N cards (N = floor(width / card_w)), or gpui-component's `v_virtual_list`.
- **Async** (https://gpui.rs/docs/concepts/async/):
  - `cx.background_spawn(fut)` takes a `Send + 'static` future and runs it on a background thread. Use it for decode, downscale, thumbnails and directory scans.
  - `cx.spawn(async move |this: WeakEntity<T>, cx| { let r = task.await; this.update(cx, |s, cx| { ...; cx.notify() }) })` runs on the foreground.
  - Dropping a `Task` cancels at the next `.await`. Store tasks in fields to tie their lifetime to the view (for example the current-preview decode is cancelled automatically when the selection changes).
  - Timers: `cx.background_executor().timer(d).await`.
- **Assets and SVG icons:** implement `AssetSource` (for example with `rust-embed`, or reuse gpui-component's bundled `gpui-kit-assets`) and use the `svg().path("icons/zoom-in.svg").text_color(..)` element. SVGs are rasterized with resvg/usvg 0.51 (gpui workspace deps).
- **Platform helpers on `App`** (docs.rs App page): `prompt_for_paths(PathPromptOptions) -> Receiver<Result<Option<Vec<PathBuf>>>>`, `prompt_for_new_path(dir, suggested)`, `reveal_path`, `open_with_system`, `add_recent_document`, `set_menus`, `set_dock_menu`, `write_to_clipboard`, and `drop_image`. **There is no printing API in GPUI** (no `Print*` item in the docs.rs index).
- **Accessibility:** AccessKit integration is documented at /docs/app/accessibility/ (gpui depends on accesskit 0.25.2).

### 2.4 Displaying our own decoded pixels efficiently
- `RenderImage::new(data: impl Into<SmallVec<[image::Frame; 1]>>)` is documented as **"A cached and processed image, in BGRA format"**. It uses `image` 0.25.10's `Frame` (https://docs.rs/gpui/0.3.0/gpui/struct.RenderImage.html).
- `img(source: impl Into<ImageSource>)` works with `ImageSource::Render(Arc<RenderImage>)` (there is `From<Arc<RenderImage>>`). It also accepts `ImageSource::Custom(Arc<dyn Fn(&mut Window,&mut App)->Option<Result<Arc<RenderImage>,_>>>)` for lazy loaders. The default `ObjectFit::Contain` can be overridden with `.object_fit(..)` (img.rs via Context7 `/zed-industries/gpui`).
- **GPU memory:** images live in the window sprite atlas. Evict with `cx.drop_image(arc, Some(window))`. The `image_gallery.rs` example shows a bounded LRU `ImageCache` doing exactly this, which is a good template for the thumbnail grid (https://github.com/zed-industries/gpui/blob/main/crates/gpui/examples/image_gallery.rs).

Recommended pipeline:
1. Decode `.001` into a packed 1-bpp `Bitmap` (about 1728×2200 px at roughly 475 KB) on a background task.
2. **Aspect-correct** the page. G3 "standard" resolution is about 204×98 dpi and "fine" is about 204×196 dpi, so standard pages need ×2 vertical scaling or they look squashed. **[verify against the actual .001 header and fixtures]**
3. Build a **grayscale mip pyramid** (1, 1/2, 1/4, ...) with area averaging. 1-bit line art aliases terribly when the GPU minifies without mips. Convert the chosen level to BGRA (`[v, v, v, 255]`) and wrap it in `Arc<RenderImage>`. Full-res BGRA is about 15 MB per page, so keep at most 2 to 3 pages resident and LRU-evict with `drop_image`.
4. Choose the mip level for the current zoom: the smallest level at or above the on-screen size × `window.scale_factor()`. Above 100% let the GPU upscale. **[unverified]** whether atlas sampling is nearest or linear. If upscales look blurry, render a nearest-neighbour upscaled *viewport tile* instead of the whole page.
5. Thumbnails: about 240 px wide Gray8 to BGRA, cached on disk (§5) and in an LRU `ImageCache`.

### 2.5 Zoom and pan
`InteractiveElement` in 0.3.0 provides `on_pinch(&PinchEvent)`, `on_scroll(&ScrollEvent)` (`on_scroll_wheel` is a deprecated alias), `on_mouse_down/move/up`, `on_drag_move`, `on_key_down`, `on_action`, and `on_back_gesture` (https://docs.rs/gpui/0.3.0/gpui/trait.InteractiveElement.html).
- `PinchEvent { position, delta: f32 /* +0.1 = +10% */, modifiers, phase: TouchPhase }` (https://docs.rs/gpui/0.3.0/gpui/struct.PinchEvent.html). **[unverified]** which platforms emit it (certainly macOS trackpads, possibly Windows precision touchpads and Wayland).
- `ScrollEvent { position, delta: ScrollDelta::{Pixels, Lines}, modifiers, touch_phase, source: ScrollSource::{Pointer, Touch} }`. Use `ScrollDelta::precise` to tell trackpads from wheel notches.
- `on_back_gesture` gives a free OS-native "go back" swipe, which maps nicely to the single-shell back navigation.

Implementation sketch (`PageViewer` view state: `scale: f32`, `offset: Point<Pixels>`, `drag: Option<Point<Pixels>>`):
- Zoom about the cursor `p`: `offset = p - (p - offset) * (new_scale / scale)`. Clamp scale to the range 0.1 to 8.0, then clamp offset so the page can't be lost off-screen.
- Pinch: `new_scale = scale * (1 + delta)`.
- Scroll with `modifiers.secondary()` (Ctrl/Cmd): zoom by `exp(-dy * k)`. Plain scroll: pan by `delta`, so trackpads pan naturally.
- Mouse drag (or space+drag) pans. Double-click toggles fit-width and 100%.
- Render: an outer `div().size_full().overflow_hidden().relative()` with the handlers, holding an inner `img(page).absolute().left(offset.x).top(offset.y).w(w*scale).h(h*scale)`. For maximum control use a `canvas()` element and paint within `window.with_content_mask(..)`.
- Keyboard actions: ZoomIn/Out (`cmd-=`/`cmd--`), ActualSize (`cmd-0`), FitWidth and FitPage, arrow keys and PageUp/PageDown to pan or turn pages, Home/End.

---

## 3. Component libraries on top of GPUI

### `gpui-component` 1.0.0 / GPUI Kit (Longbridge), recommended
- **Version:** 1.0.0 released **2026-12-14**. Weekly releases before that (0.7.3 on 2026-10-12 through 0.13.0 on 2026-12-07). About 1.36 M downloads. **License Apache-2.0** (some docs prose CC BY 4.0). Repo moved to **https://github.com/longbridge/gpui-kit** (https://crates.io/api/v1/crates/gpui-component).
- **Umbrella crate** `gpui-kit` 1.0.0 re-exports GPUI, `gpui-base` (unstyled behaviour for your own design system), `gpui-component` (styled) and `gpui-kit-assets` (icons). Backend features are `gpui-pre` (default, the pinned *official* standalone GPUI) or `gpui-fast` (Longbridge's optimized fork) (https://github.com/longbridge/gpui-kit).
- **Modules in 1.0.0** (docs.rs): `sidebar`, `tree`, `table` (virtualized, resizable and sortable columns), `list`, `breadcrumb`, `input`, `popover`, `tab`, `theme`, `dock` (resizable panels, draggable tabs, nested splits, serializable), `resizable`, `menu` plus `native_menu`, `tooltip`, `dialog`, `notification`, `skeleton`, `slider`, `scroll`, `kbd`, `spinner`, `progress`, and the root types `Icon`/`IconName`, `TitleBar`, `VirtualList` (`v_virtual_list`/`h_virtual_list`) and `Root`. Initialize with `gpui_component::init(cx)` and wrap window content in `Root` (https://docs.rs/gpui-component/1.0.0/gpui_component/index.html).
- **Icons:** **Lucide** (ISC licence), bundled through the default `assets` feature. You can supply your own SVGs.
- **Design:** based on shadcn/ui, macOS/Windows-inspired, with semantic JSON themes (`themes/` and `.theme-schema.json` in the repo).
- **Maturity:** extracted from and used in the shipping **Longbridge Pro** trading app. Self-described as "Production Ready". 1.0 has just shipped, so expect churn in the first weeks.
- **Risk and cost:**
  - Non-optional dependencies are heavy for a viewer: `lsp-types`, `ropey` 2.0 beta, `markdown`, `rust-i18n`, `jiff`, `notify` 9, `schemars`, and more. Tree-sitter and syntect are optional (crates.io deps API). Expect longer clean builds and more cargo-deny review.
  - It exact-pins `gpui =0.3.0`, so we can only upgrade GPUI when they release.
  - Mitigation: depend on `gpui-component` directly (not `gpui-kit`) and keep default features minimal. If the weight becomes an issue, build on `gpui-base` and our own styled layer.

### Alternatives
- **Zed's own `ui` crate** is not published standalone and is tied to Zed's settings and theme. **[unverified for Dec 2026]**
- Unofficial wrappers (`gpui-box`, `guise-ui`, `open-gpui`) exist but are small and unofficial. Not recommended.
- **Hand-rolled components on raw GPUI** give maximum polish and control but take much more work. A reasonable hybrid: gpui-component for complex widgets (Tree, Table, Dock, Input, Popover, Notification, Kbd) and custom views for the signature surfaces (folder grid, preview pane, page viewer).

---

## 4. Printing (GPUI has no print API)

Options found:
- **`printers` 2.3.0**: CUPS and winspool job submission. It sends RAW data on Windows by default and shells out to Ghostscript for non-raw formats. It has **no dialog** (https://docs.rs/crate/printers/latest, https://lib.rs/crates/printers).
- **`winprint` 0.2.1**: Windows only (https://docs.rs/crate/winprint/0.2.1).
- **`print-core`**: Windows and macOS only, stale since 2023.
- **`cpdb-rs` 0.1.0**: Unix CPDB.

None of these gives a cross-platform *native dialog*. Recommended architecture:

1. **Shared page model.** `PrintJob { pages: Vec<PageRef>, fit: Fit::{Page, Width, ActualSize}, orientation, margins, copies }` in `tabs-print`. Pages are our decoded 1-bpp bitmaps plus their physical DPI, so output is physically correct (a 204×196 dpi fax page prints at Letter/A4 size).
2. **PDF as the canonical print and export artifact (`pdf-writer` 0.16.0, 2026-12-14, MIT/Apache-2.0).**
   - `Filter::CcittFaxDecode` plus `DecodeParms::{k, columns, rows, black_is_1, encoded_byte_align, end_of_line}` are supported (https://docs.rs/pdf-writer/0.16.0/pdf_writer/enum.Filter.html, .../writers/struct.DecodeParms.html).
   - Re-encode each page as **G4 (`K = -1`)** with our encoder. This is lossless, gives tiny PDFs (often 30 to 80 KB per page), and prints crisply at device resolution.
   - Alternatively embed the original G3 stream with `K = 0` or `K > 0` if the `.001` data is clean.
   - `krilla` 0.8.2 (higher-level) and `printpdf` are alternatives, but neither is needed.
3. **Per-OS dialog and submission:**
   - **Windows (most robust: raster GDI, no PDF dependency).**
     - `windows` crate (0.62, same as gpui): `PrintDlgExW` (`Win32::UI::Controls::Dialogs`) gives the native dialog and the printer hDC.
     - Then `StartDocW` / `StartPage` / `EndPage` / `EndDoc` (`Win32::Storage::Xps`), and `GetDeviceCaps(LOGPIXELSX/Y, PHYSICALOFFSETX, ...)` with `StretchDIBits` of the 1-bpp DIB (`Win32::Graphics::Gdi`) scaled to the printable area.
     - Monochrome DIBs at the printer's DPI keep output crisp and spool small.
     - Run it on a dedicated thread: the dialog is modal, so parent it to the GPUI window's HWND via `raw-window-handle`.
     - Avoid `ShellExecute("print", pdf)`: it depends on whichever PDF handler is installed.
     - **[unverified]** exact feature names in windows 0.62. Check https://microsoft.github.io/windows-docs-rs/.
   - **macOS:** write the PDF to memory, then `PDFDocument::initWithData` and `printOperationForPrintInfo:scalingMode:autoRotate:` (objc2-pdf-kit 0.3.2), then `runOperationModalForWindow:` on our NSWindow. This gives the full native print panel with preview and "Save as PDF" for free.
   - **Linux:** write the PDF to a temp file, then use the **XDG Print portal** via `ashpd` 0.14.3 (`PrintProxy::prepare_print` shows the native GTK/KDE dialog and returns a token, then `print(fd, token)`) (https://docs.rs/ashpd/latest/ashpd/desktop/print/index.html). GPUI already depends on ashpd 0.14, so this adds no new major dependency.
     - If the portal is not available, fall back to an in-app printer list (`lpstat -e`) and submit with `lp -d <printer> -n <copies> file.pdf`, or use the `printers` crate.
4. **In-app print preview** (consistent on all OSes): render the PDF page layout with our own raster pipeline inside a GPUI sheet (pages, copies, fit, orientation, range). Then hand off to the OS dialog for the printer choice, or skip the dialog on Linux and Windows when the user picks a printer in-app.

---

## 5. Other crates (versions as of 2026-12-18)

| Need | Crate | Version (date) | License | Notes |
|---|---|---|---|---|
| File/folder dialogs | **GPUI built-in** `prompt_for_paths` / `prompt_for_new_path` | gpui 0.3.0 | Apache-2.0 | Portal-backed on Linux. Fall back to `rfd` **0.18.0** (2026-11-07, MIT) only if you need filters. |
| Directory watching | `notify` | **9.0.0** (2026-11-21) | **CC0-1.0** | Already in gpui-component's tree. Debounce yourself or with `notify-debouncer-full` (check its version matches notify 9). |
| App dirs (cache, config) | `directories` | 6.0.0 (2025-01-12) | MIT/Apache | `ProjectDirs::from("", "", "Tabs").cache_dir()/thumbs/` and `config_dir()/settings.toml`. |
| Thumbnail cache key | `blake3` or std `DefaultHasher` (version unchecked) | | | Key = hash(canonical path, len, mtime, decoder_version). Store 240 px Gray8 PNG. Treat a corrupt or old entry as a cache miss. |
| Image encode (export PNG) | `image` | **0.25.10** (2026-03-10) | MIT/Apache | Same version gpui uses. Disable default features and enable `png`. For 1-bit PNG use `png` directly. |
| TIFF | `tiff` | 0.11.3 (2026-02-10) | MIT | Has a default `fax` feature (decode side, via `fax34`). **[unverified]** G4 *encode* support, so prefer PNG and PDF for export. |
| CCITT | `fax` (pdf-rs) | **0.3.0** (2026-07-13) | MIT | Has `decode_g3` (1-D MH only: no MR/2-D tag bit handling, needs a leading EOL, no width param), `decode_g4(input, width, height, cb)`, and an `encoder` module (source: https://docs.rs/fax/0.3.0/src/fax/decoder.rs.html). **Use only as a test oracle.** Our own decoder must handle MR (K>1), missing or garbled EOLs, damaged-line recovery and bit order. |
| PDF | `pdf-writer` | **0.16.0** (2026-12-14) | MIT/Apache | `CcittFaxDecode` passthrough (§4). |
| Linux print | `ashpd` | **0.14.3** (2026-11-21) | MIT | Feature `print`. |
| macOS print | `objc2-pdf-kit` / `objc2-app-kit` | 0.3.2 | Zlib/Apache/MIT | Match `objc2-foundation =0.3.2` (gpui pins it). |
| Windows print | `windows` | 0.62 (match gpui) | MIT/Apache | crates.io shows a newer release (reported as 0.101.0, 2026-11-30, **[unverified]**). Stay on gpui's version to avoid duplicates. |
| Errors | `thiserror` / `anyhow` | 2.0.21 (2026-09-23) / 1.0.105 (2026-11-23) | MIT/Apache | |
| Settings | `serde` + `toml` | 1.x / **1.2.3** (2026-11-25) | MIT/Apache | Use a versioned `Settings { version: u32, .. }` with `#[serde(default)]` for forward compatibility, and write atomically (temp file then rename). |
| Logging | `tracing` + `tracing-subscriber` | 0.1.41 / **0.3.24** (2026-12-14) | MIT | Log to `ProjectDirs::data_local_dir()/logs` with rotation (e.g. `tracing-appender`). GPUI uses `log`, so bridge it with the subscriber's `tracing-log` feature. |
| Testing | `proptest` / `insta` / `libfuzzer-sys` | 1.12.0 / 1.49.0 / 0.4.13 | MIT/Apache, Apache, (MIT/Apache)+NCSA | |
| Lint/supply chain | `cargo-deny` | 0.22.3 (2026-12-03) | | |
| Packaging | **`cargo-packager`** | 0.11.8 (2025-11-27) | MIT/Apache | Builds .app/.dmg, NSIS .exe and WiX .msi, .deb/.AppImage/pacman. Configure in `[package.metadata.packager]` or `Packager.toml`. Has an updater crate. The README does not cover signing or notarization, so script `codesign`/`notarytool` and `signtool` yourself (https://github.com/crabnebula-dev/cargo-packager). |
| Release pipeline (alternative) | `cargo-dist` ("dist") | 0.34.0 (2026-11-02) | | Good for GitHub Releases and installers, but its GUI-bundle story is weaker than packager's **[unverified]**. |
| Windows exe icon and version info | `winresource` | 0.1.34 (2026-10-12) | MIT | Use in `build.rs` with `#[cfg(windows)]` to embed `app.ico` (16/24/32/48/64/256). |
| App icons per OS | | | | **Windows:** `.ico` with 16 to 256 px layers. **macOS:** `.icns` (`iconutil -c icns AppIcon.iconset`, 16 to 1024 px with @2x) in `Contents/Resources` via packager. **Linux:** hicolor PNGs at 16 to 512 px plus a `.desktop` file (`Icon=`, `MimeType=` for the `.001` association) through packager's deb/AppImage config. Generate all from one 1024 px master in `xtask`. |

---

## 6. Surprises and risks

1. **GPUI 0.3.0 is nine days old**, in a brand-new repo, and gpui-component 1.0.0 is four days old. Both are pre-stable in practice. Pin exactly, read the release notes before every bump, and budget for API churn (for example `ScrollWheelEvent` was renamed to `ScrollEvent` in 0.3.0).
2. **Two GPUI copies is a hard failure mode** (two `App` types). Never mix `gpui`, `gpui-pre`, `gpui-fast` or git revs. Check with `cargo tree -d -i gpui` in CI.
3. **The `fax` crate cannot decode 2-D (MR) G3**, which 1990s fax software often produced. Plan our own decoder plus fuzzing from day one.
4. **There is no printing in GPUI**, and no crate offers a cross-platform native print dialog. Printing needs three small per-OS backends, and is the only place `unsafe` is needed.
5. **Release builds have native toolchain gates:** `fxc.exe` on Windows, full Xcode on macOS. Linux runtime needs Vulkan/GL drivers and `xdg-desktop-portal` for dialogs and printing. GPUI does not fall back between Wayland and X11.
6. **Fax pixel aspect ratio** (98 vs 196 lpi) and **1-bit minification aliasing** both need explicit handling, or pages will look squashed or shimmer when zoomed out.
7. gpui-component drags in editor-grade dependencies (LSP types, rope, markdown, i18n). Expect build-time and licence-review cost.
