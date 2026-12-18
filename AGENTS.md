# Working on Riffle

Riffle is a free Windows desktop app (Rust 2024, gpui) to organise, read and print guitar
tabs and sheet music from PDF, images and 1990s fax files. See README.md for the crate map.

- Build and test: `cargo test --workspace`; lint: `cargo clippy --workspace --all-targets`
  must print zero warnings. Format with `cargo fmt --all`.
- Lints are strict: no `unwrap`/`expect`/`panic`/indexing/`unsafe`/`allow`; exceptions are
  `#[expect(lint, reason = "...")]`. `riffle-fax` also denies implicit arithmetic and `as`.
- UI-independent logic lives in `riffle-fax`, `riffle-scan`, `riffle-library`, `riffle-print`;
  keep it there and unit-test it. `riffle-app` and `riffle-setup` are gpui front ends.
- Tests that need the private `samples/` scans skip when it is absent; `demo/` holds public
  sample tabs.
- On Windows use a short `CARGO_TARGET_DIR` (MSVC path limit). Releases are cross-built on
  Linux by `.github/workflows/release.yml` when a `vX.Y.Z` tag matching the workspace version
  is pushed; write `release-notes/vX.Y.Z.md` first.
