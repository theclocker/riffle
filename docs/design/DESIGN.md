# Riffle: design specification

Riffle is a calm, fast library and reader for scanned guitar-tab pages stored as
1990s PC fax files. It replaces Ulead iPhoto Plus 4.0, but only the parts that
mattered for this use: open, browse, view and print fax pages.

Sources: `docs/re/*` (reverse engineering) and `docs/research/*` (UX, visual
language, Rust/GPUI, icon). The logo and app icon
(dog-eared page with a pick corner, rounded "riffle" lettering) are in
`docs/design/logo` (earlier icon studies in `docs/design/icon`).

## 1. Product principles

1. **Paper is the hero.** The chrome frames white scans and never competes
   with them. One accent colour, used under 5% of pixels.
2. **One window, one layout.** The top bar, sidebar, content area, optional
   preview panel and status bar never move. Only the content area changes.
3. **Back is always one keystroke away.** Browser-style history:
   Alt+← / ⌘[ / mouse back button / Esc in the reader.
4. **Never touch the user's files.** Rotation and other page adjustments are
   stored by Riffle, not written into the scans.
5. **Fast feels calm.** Thumbnails load progressively in the background and
   page turns are pre-decoded. Nothing blocks the UI thread.

## 2. Formats (from `docs/re/fax-formats.md`)

| Format | Detection | Pages | Notes |
|---|---|---|---|
| Hayes JT FAX `.001`… | exact 23-byte header | 1 per file; siblings `name.002`… form one document | the user's files |
| SciFAX `.sci` | `DT=\0\x80` | 1 | |
| Intel DCX `.dcx` | magic `B1 68 DE 3A` | many (page table) | original read only page 1; Riffle reads all |
| Generic G3 `.fax` | leading EOL | 1 | |

All are 200 × 200 dpi (square pixels). The decoder conceals damaged lines
instead of truncating the page, as the original did.

## 3. Information architecture

**Routes:** Home · Folder · Search · Recent · Favorites · Reader · Settings.
**Overlays** (they never create history entries): Quick Look (Space), print
dialog, keyboard-shortcut sheet, context menus, toasts.

**Sidebar:** Home, Recent, Favorites · PINNED (user folders) · LIBRARIES (root
folders, one level of subfolders, "+ Add folder" in the header) · Settings at
the bottom.

**What is a document?** A single fax file, or a Hayes sibling set
(`song.001`, `song.002`, …), which is shown as one item with a page-count badge.

### History semantics
- New entries come only from: opening a folder, opening the reader, Up, a
  committed search, and sidebar jumps.
- These update the current entry in place: page turns, sort, view mode, zoom,
  typing in search.
- Each entry stores its view state (selection, scroll, page, zoom), so Back
  restores exactly where the user was.
- Esc closes any overlay first. In the reader it goes back to the folder with
  that document selected.

## 4. Screens

- **Home:** "Pick up where you left off" (recent documents with a progress line),
  pinned folders as cards, library roots with page counts. First run shows an
  empty state with "Add a tab folder…".
- **Folder:** serif title and caption ("7 documents · 7 pages"), subfolder cards,
  then a grid of document thumbnails (or a list). Sort by name, date or size,
  with natural ordering. The thumbnail size slider is in the status bar. The
  preview panel shows a large page preview, museum-label metadata, and
  Open / Print.
- **Reader:** the sidebar collapses to the icon rail. The top bar shows Back, the
  breadcrumb, page *n / m*, zoom −/%/+, fit width / fit page, rotate, invert and
  print. The page sits on a neutral surround with a 1 px edge and a soft shadow.
  The status bar becomes the page strip.
- **Search:** recursive file-name search under the current library, with
  fuzzy subsequence matching.
- **Settings:** libraries, appearance (System/Light/Dark), reader defaults
  (surround, fit mode, invert), thumbnail cache, about.

## 5. Visual language: "Sonic Blue" + Figtree (chosen by the user, round 3)

Light-only by decision: there is no dark theme. The research and the
palette chooser are in `docs/research/typefaces-round3.md`,
`docs/research/light-palettes-round3.md` and the chooser page.

| Token | Value |
|---|---|
| canvas | `#EDF2F5` |
| sidebar / chrome | `#E2EAF0` |
| raised / card | `#F8FAFC` |
| hover | `#DCE5EC` |
| hairline (decorative) | `#CCD7E0` |
| control border (≥3:1) | `#6F8190` |
| text (14.7:1) | `#142029` |
| text-2 | `#465663` |
| text-3 | `#6E7D89` |
| accent (5.3:1) | `#1D6A93` |
| on-accent | `#FFFFFF` |
| accent wash (selection) | `#D3E5EF` |
| paper edge | `#B3C0CA` |

**Reader surrounds** (neutral): Auto/Paper `#D5DDE3`; Studio `#3A3B3E` and
Ink `#141414` for night practice with inverted pages.

**Type.** Figtree (Erik Kennedy, SIL OFL 1.1) is bundled in
`crates/riffle-app/assets/fonts` in five static weights. Headings use
ExtraBold and the UI uses Regular–SemiBold. Tabular figures are on
app-wide. Paths and key caps use Consolas, Menlo or DejaVu Sans Mono.

**Scan cleanup** (`riffle-scan`, on by default and switchable in
Settings): scanner borders, lid shadows and neighbour-page slivers are
trimmed (a 2 mm margin is kept), and pages scanned upside down are turned
upright. Files on disk are never changed.

**Spacing.** 4 px base. Row 32 px. Top bar 48 px, status bar 30 px,
sidebar 248 px (rail 60 px), preview 340 px.

**Shape.** Radius 2 px for paper, 6 px for controls, 10 px for cards. The
selection is a 2 px accent outline outside the paper.

**Icons.** Lucide, via GPUI Kit (ISC).

## 6. Keyboard map (Ctrl ↔ ⌘ on macOS)

| Action | Keys |
|---|---|
| Back / Forward / Up | Alt+← / Alt+→ / Alt+↑ (⌘[ ⌘] ⌘↑); mouse buttons 4/5 |
| Home | Alt+Home (⇧⌘H) |
| Open selection | Enter |
| Quick Look | Space |
| Search | Ctrl+F or / |
| Toggle sidebar / preview | Ctrl+B / Alt+P |
| Grid / List | Ctrl+Shift+1 / Ctrl+Shift+2 |
| Thumbnail size | Ctrl+= / Ctrl+- |
| Add library folder | Ctrl+O |
| Reader: next / previous page | → ← PgDn PgUp Space Shift+Space |
| Reader: first / last page | Home / End |
| Reader: zoom | Ctrl+= / Ctrl+- / Ctrl+wheel |
| Reader: fit page / fit width / 100% | Ctrl+0 / Ctrl+9 / Ctrl+1 |
| Reader: rotate | [ / ] |
| Reader: invert | I |
| Full screen | F11 (⌃⌘F) |
| Print | Ctrl+P |
| Settings | Ctrl+, |
| Shortcuts | Ctrl+/ or F1 |

## 7. Printing

GPUI has no print API. Riffle renders the selected pages to a PDF
(`pdf-writer`), with the bilevel image embedded losslessly and scaled to fit the
paper with a margin. On Windows it then opens the system's own print window
(`PrintDlgExW`: the print page on Windows 11, the Print window on Windows 10) and
sends the PDF's pages to the chosen printer. Other systems only run development
builds, which open the PDF in the default viewer.

"Export as PDF…" uses the same pipeline and saves the file instead. Options:
page range, fit or actual size, paper size (A4 / Letter) from the locale.

## 8. Architecture

```
riffle-app  (gpui + gpui-component: views, theme, actions, keymap, main)
   │
   ├── riffle-print    (PDF generation + OS print hand-off)
   └── riffle-library  (pure domain: scanning, documents, history, settings,
   │                    thumbnail cache, fuzzy search)
            └── riffle-fax (pure codec: formats, MH/PCX decode, bitmap, resample)
```

- The pure crates have no GPUI dependency, are `forbid(unsafe_code)`, and are
  unit-tested.
- Heavy work (scan, decode, thumbnails, PDF) runs on the GPUI background
  executor. Results flow back to entities.
- Lints are strict workspace-wide (`Cargo.toml`). The codec also denies
  implicit arithmetic and `as` casts.
