# Navigation & File-Browsing UX: Research for the Tab Library app

Researched 2026-12-18. Target: cross-platform desktop app (Windows / macOS / Linux), Rust + gpui (GPUI Kit, formerly gpui-component), for browsing folders of scanned guitar-tab page images (fax `.001` files), with thumbnails, a preview pane, a page reader (zoom/pan), and printing.

Each rule below says how sure we are of it:
- **[P]** comes straight from a primary source (the URL is given).
- **[C]** is common practice in the apps we compared, checked against each vendor's help pages where possible.
- **[R]** is our own recommendation, built from the rules around it.

---

## 1. App shell: layout, panels, responsive behaviour

### Rules
1. **Use a split view: sidebar, content and an optional inspector/preview.** Apple calls the split view the normal way to show a navigation sidebar, with a leading pane for top-level collections and further panes for children and details. An inspector "typically presents information on the trailing side of a split view." [P] https://developer.apple.com/design/human-interface-guidelines/split-views
2. **Persistently highlight the current selection in every pane that leads to the detail view.** It keeps people oriented. [P] (same URL)
3. **Sidebar depth: "show no more than two levels of hierarchy in a sidebar."** For deeper data, put a content list between the sidebar and the detail view. [P] https://developer.apple.com/design/human-interface-guidelines/sidebars
   For us, the sidebar holds roots and pinned items (level 1) plus at most one disclosure level. Deep folder trees are browsed in the content area with breadcrumbs. An optional collapsible folder tree is fine as a secondary aid.
4. **Let people hide the sidebar, but don't hide it by default.** Provide "a show/hide button or add Show Sidebar and Hide Sidebar commands", and "Avoid hiding the sidebar by default." [P] (sidebars URL)
5. **Auto-collapse the sidebar when the window gets narrow.** Apple: "Consider automatically hiding and revealing a sidebar when its container window resizes." [P] (sidebars URL)
6. **Don't put critical actions at the bottom of the sidebar,** because the bottom edge is often off-screen. [P] (sidebars URL)
7. **Let people customise sidebar contents and order** (pin and reorder). [P] (sidebars URL)
8. **Give panes sensible minimum and maximum sizes, offer several ways to reveal a hidden pane (a button and a shortcut), and use a 1 pt thin divider.** [P] (split-views URL)
9. **Windows adaptive thresholds (NavigationView `Auto`):** below 640 px, menu button only (LeftMinimal). From 641 to 1007 px, an icon-only rail (LeftCompact). At 1008 px and above, the expanded pane. Content margins are 12 px in Minimal mode and 24 px otherwise. [P] https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview
10. **List/details:** use the stacked style (one pane at a time) from 320 to 640 epx and side-by-side from 641 epx up. In stacked mode, the details pane is reached by drill-down and left with Back. [P] https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/list-details
11. **Material / Android window size classes**, a cross-check for the breakpoints:

    | Class | Width |
    |---|---|
    | Compact | < 600 dp |
    | Medium | 600–839 |
    | Expanded | 840–1199 |
    | Large | 1200–1599 |
    | Extra-large | ≥ 1600 |

    Width is the class that matters, and the class can change at runtime. [P] https://developer.android.com/develop/ui/compose/layouts/adaptive/window-size-classes

### Proposed responsive behaviour [R]
| Window width (logical px) | Sidebar | Content | Preview / Info panel |
|---|---|---|---|
| ≥ 1200 | Expanded (240 px default, resizable 200–360) | Grid or list | Docked on the right (320 px default, resizable 280–480) when toggled on |
| 840–1199 | Expanded | Grid or list | Opens as an overlay sheet over the content. Restored as docked when the window widens |
| 640–839 | Icon rail (56 px) | Grid or list | Overlay only |
| < 640 | Hidden; menu button in the top bar | Single pane | Overlay only |

Set a minimum window size of about 640×480. The Reader always uses the full content area. The sidebar stays where it is (or collapses), but the Reader has a focus mode that hides all chrome (see §4).

---

## 2. Back/forward navigation and history

### Rules
1. **Back button at the top left, in the title bar or toolbar.** It should go to the previous location in the app's navigation history. [P] https://learn.microsoft.com/en-us/windows/apps/develop/ui/navigation/navigation-history-and-backwards-navigation. GNOME agrees ("the standard position for the back button is the top-left") [P] https://developer.gnome.org/hig/patterns/nav/browsing.html
2. **When there is no back history, show the back button disabled rather than hiding it,** so nothing jumps around. [P] (MS URL above)
3. **Standard accelerators:** Windows and Linux use Alt+Left (back), Alt+Right (forward) and Alt+Up (up). GNOME adds Alt+Home (home). [P] https://developer.gnome.org/hig/reference/keyboard.html; File Explorer also maps Backspace to Back [P] https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec. On macOS Finder: ⌘[ back, ⌘] forward, ⌘↑ enclosing folder, ⌘↓ open. [P] https://support.apple.com/en-us/102650
4. **Mouse back/forward side buttons (XButton1/XButton2)** are a standard Windows back input. [P] (MS back-navigation docs). gpui exposes them as `MouseButton::Navigate(NavigationDirection::Back | Forward)` [P] https://docs.rs/gpui/latest/gpui/enum.MouseButton.html. Map these at the window root so they work from any pane. On macOS, also map the trackpad two-finger horizontal swipe if gpui exposes it (open question).
5. **Breadcrumbs show hierarchy, not history.** They supplement navigation rather than replace it. The current location comes last and is not a link. Use ">" or "/" as the separator. On desktop, always show the full trail. [P] https://www.nngroup.com/articles/breadcrumbs/
   For us: the breadcrumb is the path *within a library root* (Root > Artist > Album). Back/Forward is *history*. Keep them as separate controls.
6. **Users expect Back to close an overlay that looks like a page** (lightbox, sheet, Quick Look) rather than jump past it. [P] https://www.nngroup.com/articles/accidental-overlay-dismissal/
7. **Restore the previous state on relaunch,** including fine detail such as scroll position and window placement. "Avoid making people retrace steps." [P] https://developer.apple.com/design/human-interface-guidelines/launching
8. **Header and title update per view** in the browsing pattern. [P] (GNOME browsing URL)

### History semantics for our app [R]
- **Model:** a browser-style `back: Vec<Entry>`, `current: Entry`, `forward: Vec<Entry>`. Pushing a new entry clears `forward`. Cap `back` at 100 entries, dropping the oldest.
- **Entry = Route + ViewState snapshot.**
  - `Route`: `Home | Folder(path) | Search{scope, query} | Recent | Favorites | Reader{doc_id, page} | Settings`.
  - `ViewState`: scroll offset, selected ids, focused id (the anchor), view mode, thumbnail size, preview-panel open, reader zoom/fit/pan/rotation/invert.
  - Snapshot the outgoing entry's ViewState *before* each navigation, so Back puts the user exactly where they were with the same item focused.
- **These push a new entry:** opening a folder (double-click, Enter, breadcrumb, sidebar), Up, opening a document in the Reader, committing a search, going to Recent/Favorites/Home/Settings.
- **These replace the current entry** (no new history):
  - search query edits while typing (debounced),
  - turning pages inside the Reader (the page lives in the entry, so Back leaves the Reader instead of stepping back through pages),
  - sort, filter, view mode, thumbnail size, panel toggles, selection changes.
- **Don't push duplicates:** navigating to the same route as `current` is a no-op.
- **Overlays aren't history entries,** but Back and Escape close them first. Overlays are Quick Look, menus, dialogs, the print sheet and the shortcuts sheet. The order is: close overlay, then exit fullscreen/focus mode, then navigate.
- **Escape in the Reader:** go back to the browser with the document selected and scrolled into view. If the previous entry is the containing folder, this is the same as Back. Otherwise (for example, the Reader was opened from Recent or a CLI argument), push `Folder(parent)` with the file selected. This matches Lightroom, where Esc goes from Loupe to Grid [C] https://helpx.adobe.com/lightroom-classic/desktop/introduction-to-lightroom-classic/keyboard-shortcuts.html
- **Escape in the browser** clears the selection (as Google Drive does) [P] https://support.google.com/drive/answer/2563044. It never navigates.
- **Missing targets:** if a history entry's folder or file has been deleted or moved, skip it and show a non-blocking toast ("Folder no longer exists").
- **Persist across launches:**
  - current entry, back stack (last 20), window geometry, panel sizes and visibility, theme,
  - per-folder view prefs (view mode, sort, thumbnail size),
  - recent docs (50) and pinned folders.
  - If the restored target is gone, fall back to Home.
- **Long-press or right-click on Back/Forward** shows a dropdown of history entries, as in browsers and Finder [C].

---

## 3. File-browser UX

### Rules from the benchmark apps
1. **Grid for visual content, list for scanning and comparing.** NN/g found that image-led content works better in grids than with tiny list thumbnails, and that photo galleries suit a regular grid. Lists are more scannable for comparing attributes. [P] https://www.nngroup.com/articles/image-vs-list-mobile-navigation/, https://www.nngroup.com/articles/cards-component/
   Offer both, defaulting to **Grid** for folders of tab pages and **List** for search results. Remember the choice per folder.
2. **Switching views and sizing thumbnails:**
   - Finder: ⌘1–⌘4 (icons, list, columns, gallery) [P] https://support.apple.com/en-us/102650.
   - File Explorer: Ctrl+Shift+1–9 changes the view style and Ctrl+mouse wheel changes icon size [P] (MS shortcuts URL).
   - Lightroom: G for grid, E for loupe, =/- for thumbnail size, F6 for the filmstrip [P] (Adobe URL).
   - Google Drive: Alt+V then L for grid/list, Alt+V then D for the details pane [P] (Drive URL).
   - Provide a **thumbnail size slider** in the status bar (e.g. 96–320 px in 5 steps) plus Ctrl/⌘+wheel and Ctrl/⌘ +/−.
3. **Quick Look / peek.** Space previews the selected item in Finder (⌘Y as an alternative) [P] https://support.apple.com/en-us/102650. Explorer toggles the Preview pane with Alt+P and the Details pane with Alt+Shift+P [P] (MS URL). Drive previews with Ctrl+Alt+P and closes with Esc [P] (Drive URL).
   We offer both: **Space** toggles a large Quick Look overlay, and the **preview panel** toggle (Alt+P / ⌥⌘I) docks a persistent preview of the selection.
4. **Keyboard navigation:**
   - arrows move focus, Shift+arrows extend the selection,
   - Ctrl+arrows move focus without changing the selection, Shift+Space toggles an item, Ctrl+A selects all, Esc clears [P] (Drive URL),
   - F2 renames [P] (Drive and MS URLs).
   - Add type-ahead: typing letters jumps to the first matching name [C] (Finder, Explorer, GNOME Files). Reset the buffer after about 1 s.
5. **Multi-select** with Ctrl/⌘-click and Shift-click range. This enables batch Print, Add to favorites and Export [C].
6. **Drag and drop:**
   - drop a folder onto the window or sidebar to add it as a library root,
   - drag files out to other apps as file paths,
   - drag between panes [P] (Apple split-views: "Consider letting people drag and drop content between panes").
7. **Search and filters:**
   - Ctrl/⌘+F focuses search, `/` works as an alternative (Drive) [P].
   - Ctrl+L / Alt+D focus the path bar [P] (MS).
   - Search is scoped to the current folder by default, with a chip to widen it to "All libraries".
   - Filter chips (e.g. page count, date, favourites). Results show as a list, with the folder path shown.
8. **Empty, loading and error states** [P] https://www.nngroup.com/articles/empty-state-interface-design/
   - (a) Show system status, never a misleading "No items" while content is still loading.
   - (b) Use empty states as in-context learning cues.
   - (c) Give a direct path to the key task (an "Add a folder" button).
9. **Loading feedback** [P] https://www.nngroup.com/articles/response-times-3-important-limits/, https://www.nngroup.com/articles/skeleton-screens/, https://www.nngroup.com/articles/progress-indicators/
   - Under 0.1 s feels instant, so show nothing.
   - Over about 1 s, show an indicator.
   - Skeletons suit page loads under 10 s, spinners suit 2–10 s, and percent-done bars suit anything over 10 s.
   - Applied here: a thumbnail grid shows a placeholder tile at once (file icon plus name), and the decoded thumbnail fades in. A large first-time folder scan shows "Indexing 1,240 / 5,000 files" with a percentage.
10. **Progressive thumbnails** [R]:
    - decode off the UI thread with a bounded worker pool,
    - prioritise visible cells, then ±1 screen of prefetch, and cancel requests for cells scrolled away,
    - keep an on-disk cache keyed by (path, mtime, size, thumb_px),
    - generate 2 sizes (256 and 512) and downscale for display,
    - virtualise the grid (gpui `uniform_list` or a virtual grid).
11. **Recent, favourites and pinned.**
    - Drive and Finder expose Recents (Finder: ⇧⌘F) [P].
    - Sidebar items are user-customisable [P] (Apple sidebars).
    - Recent tracks *opened documents*. Favourites is a star on folders or documents. Pinned folders appear in the sidebar.
12. **First run and onboarding.** Home is empty until a folder is added. One primary button, "Add tab folder…", opens the OS folder picker, and drag-and-drop works too. Explain the `.001` format in one line [R, based on the NN/g empty-state rules].
13. **Lightroom/Bridge/Eagle/Photo Mechanic patterns to borrow** [C]:
    - a **filmstrip** in the Reader (F6 toggles it in Lightroom),
    - a **loupe** (single item, large) vs **grid** split,
    - a metadata/info panel on the right,
    - star ratings and tags. Ratings and tags are optional, for a later version.
    - Photo Mechanic's selling point is fast culling on embedded previews. Our equivalent is the thumbnail cache.

---

## 4. Viewer (Reader) UX for scanned pages

### Rules and conventions
1. **Zoom commands:**
   - Preview: ⌥⌘0 actual size, ⌥⌘9 zoom to fit, ⌥⌘+ / ⌥⌘− zoom, ⌥↓ / ⌥↑ next/previous page, ⌃⌘F full screen, ⌘P print [P] https://support.apple.com/guide/preview/keyboard-shortcuts-cpprvw0003/mac
   - GNOME: Ctrl++ / Ctrl+- / Ctrl+0 for zoom in, zoom out and normal size [P] https://developer.gnome.org/hig/reference/keyboard.html
   - Lightroom loupe: Ctrl/⌘ = and − [P] (Adobe URL)
2. **Fit modes:** Fit Page (default for a single scanned page), Fit Width (default when a page is taller than about 1.6× the viewport aspect, which suits tab sheets read top to bottom), and Actual Size (100% = 1 image px per physical px, honouring the scan DPI if known) [R].
3. **Zoom input:**
   - Ctrl/⌘+wheel and trackpad pinch zoom **around the cursor**.
   - A plain wheel scrolls vertically.
   - Double-click toggles between Fit and 100% at the click point.
   - Zoom steps: 25, 33, 50, 67, 75, 100, 125, 150, 200, 300, 400%.
   - Zoom range: 10–800% [R/C].
4. **Panning:**
   - drag with the left button when zoomed,
   - hold Space and drag (Adobe/Figma convention),
   - arrow keys scroll when zoomed in and turn pages when the page fits,
   - Page Down/Up and Space/Shift+Space go to the next or previous page (or screen) [C].
5. **Page navigation:**
   - Left/Right or PgUp/PgDn, Home/End for the first and last page, Ctrl+G for "Go to page".
   - A collapsible **page strip / filmstrip** (F6) of thumbnails.
   - Page indicator "3 / 7" in the toolbar [C].
6. **Rotate** 90° left/right: Ctrl/⌘+L and Ctrl/⌘+R, matching Preview's rotate commands [C]. Rotation is remembered per document.
7. **Invert / dark reading mode** (white notation on black) as a toggle, plus "paper" tint options (white, cream). On macOS, avoid ⌃⌥⌘8, which is the system's invert-colours shortcut [P] (Apple keyboards HIG). Use **I** in the Reader.
8. **Full screen / focus mode:**
   - F11 on Windows/Linux, ⌃⌘F on macOS [P].
   - Chrome auto-hides after 2 s idle and reappears on mouse move.
   - Esc leaves full screen first, before leaving the Reader [R].
9. **Print from the Reader** prints the current document. Options: all pages or a range, fit to paper, keep aspect, scale %, orientation auto from page aspect, 2-up. Ctrl/⌘+P [P].

---

## 5. Visual language

### Rules
1. **Type size:** the macOS default is 13 pt and the minimum 10 pt [P] https://developer.apple.com/design/human-interface-guidelines/accessibility. The Fluent 2 (Windows) ramp, in px (size / line height):

   | Style | Size / line height |
   |---|---|
   | Caption | 12/16 |
   | Body | 14/20 |
   | Body Large | 18/24 |
   | Subtitle | 20/28 |
   | Title | 28/36 |
   | Large Title | 40/52 |
   | Display | 68/92 |

   [P] https://fluent2.microsoft.design/typography
   **Proposed ramp:** 12/16, 13/18 (UI default), 14/20, 16/22, 20/28, 28/36, 40/52. All line heights are multiples of 4 except 18 and 22, so pick 13/20 if strict.
2. **Spacing:** "The base unit is four pixels". The Fluent ramp is 2, 4, 6, 8, 10, 12, 16, 20, 24, 28, 32, 36, 40, 48, 52, 56 [P] https://fluent2.microsoft.design/layout. Use a **4 px base with an 8 px rhythm**; 2, 6 and 10 are for optical icon padding only.
3. **Hit targets:**
   - WCAG 2.2 SC 2.5.8 (AA) requires at least 24×24 CSS px, or enough spacing [P] https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html. AAA 2.5.5 asks for 44×44.
   - Apple macOS: 28×28 pt default and 20×20 pt minimum. About 12 pt padding around bezeled controls and 24 pt around unbezeled ones [P] (Apple accessibility URL).
   - Fluent: 44×44 for touch/web [P] (Fluent layout).
   - **Rule for us:** toolbar buttons are 32×32 with a 16–20 px icon. Nothing clickable is smaller than 24×24. Sidebar rows are 32 px high, list rows 32–36 px.
4. **Contrast** (WCAG AA): text ≤ 17 pt needs 4.5:1, while text ≥ 18 pt or bold needs 3:1. Check light *and* dark modes, and don't use colour alone to carry meaning [P] (Apple accessibility). Non-text UI and focus indicators need 3:1 (WCAG 1.4.11).
5. **Focus rings:**
   - WCAG 2.4.7 says focus must be visible.
   - 2.4.13 (AAA) sets an indicator at least as large as a 2 CSS px perimeter, with 3:1 contrast between focused and unfocused states [P] https://www.w3.org/WAI/WCAG22/Understanding/focus-appearance.html.
   - **Rule:** a 2 px accent ring with a 2 px offset, shown only for keyboard focus (`focus-visible` semantics), never removed.
   - Grid cells show selection fill *and* focus ring independently.
6. **Motion:**
   - WinUI durations are 83, 167 and 250 ms. Entering motion uses "fast out, slow in" `cubic-bezier(0,0,0,1)`; exiting uses `cubic-bezier(1,0,1,1)` [P] https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing
   - Fluent React tokens: 50, 100, 150, 200 (normal), 250, 300, 400 and 500 ms [P] (@fluentui/react-motion type defs).
   - Fluent 2: top-level navigation should use a **quick fade, not slides**. Bigger elements get longer durations. Provide a no-motion setting [P] https://fluent2.microsoft.design/motion
   - **Rule:** content-area route changes cross-fade in 150 ms. Panels open in 200 ms and close in 150 ms. Hover and press take 83–100 ms. Reader zoom animates over 150 ms, but follows the pointer directly when driven by wheel or pinch.
7. **Reduced motion:** when the OS setting is on, replace translations and zooms with fades or instant changes, avoid animated blur, and keep only feedback motion [P] (Apple accessibility "Reduce Motion" list). Also add an in-app "Reduce motion" toggle.
8. **Themes:** light, dark and system. Follow the OS accent colour where gpui allows it [P] (Apple sidebars: icons should honour the system accent). The Reader canvas has its own background setting (neutral grey, paper or black), independent of the app theme.
9. **Text scaling:** support enlarging UI text to 200% [P] (Apple accessibility). Provide a UI scale setting (90–150%).

---

## 6. Icon library comparison and recommendation

Figures below were checked against the GitHub repositories, npm packages and license files on 2026-12-18.

| Library | License | Icons (approx.) | Style | Grid | Music icons present | Notes |
|---|---|---|---|---|---|---|
| **Lucide** | ISC; Feather-derived icons MIT | ~2,200 on main; `lucide-static@1.94.0` is latest | 2 px stroke, round caps | 24 | `guitar`, `guitar-electric`, `metronome`, `music`, `list-music`, `file-music`, `keyboard-music`, `piano`, `drum`, `disc-3`, `mic-vocal`, `headphones`, `eighth-note(s)`, `half-note` | **The set GPUI Kit (gpui-component) bundles.** Very active |
| Phosphor | MIT | ~1,512 × 6 weights | thin/light/regular/bold/fill/duotone | 256 (16 px base) | `guitar`, `metronome`, `music-note(s)`, `playlist`, `piano-keys`, `vinyl-record` | Weights are nice, but the core repo was last pushed in Jan 2026 |
| Tabler | MIT | ~5,600 outline (+ filled) | 2 px stroke | 24 | `guitar-pick`, `metronome`, `music`, `playlist`, `piano`, `vinyl`, `file-music` (no guitar body) | Biggest set; style is close to Lucide |
| Remix Icon | **Remix Icon License v1.0 (Jan 2026)**, custom and no longer Apache | ~3,000 | line + fill | 24 | music, album, … | Custom license; avoid for simplicity |
| Material Symbols | Apache-2.0 | ~3,800+ (variable font) | outlined/rounded/sharp, variable weight/fill | 24 | `music_note`, `queue_music`, `piano`, `album` | Looks Android-native; best used as a variable font, which suits gpui less well |
| Iconoir | MIT | ~1,600 | 1.5 px stroke | 24 | few music icons | |
| Heroicons | MIT | ~320 | outline/solid | 24 | `musical-note` only | Too small |
| Fluent UI System Icons | MIT | thousands | regular/filled; 16/20/24/28/32/48 | multi-size | `MusicNote`, `Guitar`, … | Looks Windows-native |
| Bootstrap Icons | MIT | ~2,000 | mixed | 16 | `music-note`, `music-player` | Looks dated on desktop |

Sources:
- https://github.com/lucide-icons/lucide (LICENSE)
- https://github.com/phosphor-icons/core
- https://github.com/tabler/tabler-icons
- https://github.com/Remix-Design/RemixIcon (License)
- https://github.com/google/material-design-icons
- https://github.com/iconoir-icons/iconoir
- https://github.com/tailwindlabs/heroicons
- https://github.com/microsoft/fluentui-system-icons
- https://github.com/twbs/icons

### GPUI Kit facts
- The repo `longbridge/gpui-component` now redirects to `longbridge/gpui-kit`. Both crates `gpui-kit` and `gpui-component` are at 1.0.0 (2026-12-14).
- The README says the default `assets` feature "bundles the Lucide icon set as `gpui-kit-assets`", registered via `with_assets(gpui_kit::assets::Assets)`.
- The bundled set is **1,830 Lucide SVGs**. `IconName` is generated at build time from the asset folder.
- Custom icons implement `IconNamed::path()`, or use `Icon::empty().path("icons/x.svg")`.
- Sizes: xsmall 12, small 14, medium 16 (default) and large 24 px.
- https://github.com/longbridge/gpui-kit, https://gpui-kit.com/component/icon

### Recommendation: **Lucide**, as already bundled in GPUI Kit
- Zero extra integration work, and the license is permissive (ISC/MIT).
- It is the only set with **both** `guitar` and `metronome` *and* the full set of file-browser and viewer glyphs.
- The single stroke style suits a calm, editorial UI.
- Pin the asset version. Lucide's `main` renames some icons (e.g. `triangle-alert` becomes `triangle-exclamation-point`, `trash-2` is gone, and `circle-help` becomes `circle-question-mark`). Use the names present in the GPUI Kit bundle. Copy any missing ones (e.g. `circle-help`, `history`) from `lucide-static@1.94.0` into our own `assets/icons/` and expose them through our own `AppIcon: IconNamed` enum.
- Rule: **never use more than one icon family.** App-specific glyphs (a `.001` fax-page document, a tab staff) are drawn on the Lucide 24 px grid with a 2 px stroke.

### Icon list we need (Lucide names)
| Purpose | Icon |
|---|---|
| Back / Forward / Up | `arrow-left`, `arrow-right`, `arrow-up` (or `chevron-left`/`chevron-right` in compact toolbars) |
| Breadcrumb separator | `chevron-right` |
| Home | `house` |
| Recent | `clock` (`history` if added) |
| Favorites | `star` |
| Pinned | `pin` |
| Library root / folder / open folder / add folder | `library` or `folders`, `folder`, `folder-open`, `folder-plus` |
| Folder tree / search in folder | `folder-tree`, `folder-search` |
| Tab document (generic) | `file-music`; app-brand alternative: `guitar` |
| Missing / corrupt file | `file-x`, `image-off` |
| Search / filter / sort | `search`, `list-filter` (or `funnel`), `arrow-down-a-z`, `arrow-down-wide-narrow` |
| Grid / list view | `layout-grid`, `layout-list` |
| Thumbnail size | `image` (small) / `images` (large) at the slider ends |
| Sidebar toggle | `panel-left`, `panel-left-close`, `panel-left-open` |
| Preview/info panel toggle | `panel-right`, `panel-right-close`, `panel-right-open`, `info` |
| Quick Look | `eye` / `scan-eye` |
| Reader zoom | `zoom-in`, `zoom-out` |
| Reader fit page / fit width / actual size | `scan` (fit page), `move-horizontal` (fit width), `ratio` or text "1:1" |
| Pan / hand tool | `hand`, `hand-grab` |
| Rotate | `rotate-ccw`, `rotate-cw` |
| Previous / next page | `chevron-left`, `chevron-right`; `chevrons-left`/`chevrons-right` for first/last |
| Page strip | `gallery-thumbnails` (or `gallery-horizontal-end`) |
| Full screen / exit | `maximize` / `minimize` (or `fullscreen` / `shrink`) |
| Invert / reading mode | `contrast`; theme `sun`, `moon`, `sun-moon` |
| Print | `printer` |
| Export / open externally / copy path | `file-down`, `external-link`, `copy` |
| Refresh / rescan | `refresh-cw` |
| Overflow menu | `ellipsis`, `ellipsis-vertical` |
| Settings | `settings` |
| Keyboard shortcuts | `keyboard` |
| Help | `circle-help` (from lucide-static) |
| Status icons | `loader-circle` (spinner), `triangle-alert` (warning), `circle-alert` (error), `circle-check` (done), `x` (close) |
| Music accents (empty states, branding, onboarding) | `guitar`, `guitar-electric`, `metronome`, `music`, `list-music`, `disc-3` |

---

## 7. Proposed navigation model for our app

### Shell (one persistent layout; only the content area changes)
```
┌──────────────────────────────────────────────────────────────────────────┐
│ [≡] [←][→][↑]  Library › Beatles › Abbey Road       [ Search…  ] [⊞|≣] [ⓘ] [⋯] │  top bar (44 px; title bar on Win/Linux; unified toolbar on mac)
├────────────┬─────────────────────────────────────────────┬───────────────┤
│ Sidebar    │  CONTENT (route)                            │ Preview/Info  │
│  Home      │  Home | Folder grid/list | Search | Recent  │ (toggle;      │
│  Recent    │  | Favorites | Reader | Settings            │  docked or    │
│  Favorites │                                             │  overlay)     │
│ ─ Pinned ─ │                                             │               │
│  …         │                                             │               │
│ ─ Libraries│                                             │               │
│  ▸ Tabs A  │                                             │               │
│  ▸ Tabs B  │                                             │               │
│ [+ Add folder] (top of section, not bottom)              │               │
├────────────┴─────────────────────────────────────────────┴───────────────┤
│ 128 items · 3 selected                            thumbnail ◂──●──▸  │  status bar (28 px)
└──────────────────────────────────────────────────────────────────────────┘
```
- **The Reader keeps the same shell.** The top bar shows the document title, page "3 / 7", zoom controls, fit, rotate, invert and print. The status bar becomes the page strip. Focus mode (F11 / ⌃⌘F) hides sidebar, top bar and status bar.
- **The top bar is contextual** (GNOME: the header bar updates per view). The Back/Forward/Up cluster and search **always stay in the same place**.

### Screens (routes)
1. **Home.** Continue reading (last 6 docs), pinned folders, and library roots with counts. First-run empty state: "Add tab folder…".
2. **Folder.** Breadcrumb path, subfolders first, then documents. Grid or list, sort (name, date, pages), and filter chips.
3. **Search.** Scoped results list with path, match highlight, and scope chip.
4. **Recent.** Opened documents grouped as Today / This week / Earlier.
5. **Favorites.** Starred folders and documents.
6. **Reader.** One document (all its pages), with zoom/fit/pan, page strip, invert, rotate and print.
7. **Settings.** Library roots, appearance (theme, accent, UI scale, reduce motion), reader defaults (fit mode, background, invert), cache size, keyboard shortcuts reference, about.

Overlays, which are not routes: Quick Look, Print dialog, Go to page, Keyboard shortcuts sheet, context menus, toasts.

### Sidebar contents
- **Fixed:** Home, Recent, Favorites.
- **Pinned:** user-ordered, drag to reorder, right-click to Unpin.
- **Libraries:** each root folder, with one disclosure level of subfolders. Deeper levels are browsed in the content area with breadcrumbs. "Add folder…" sits in the section header.
- Settings is in the top-bar overflow (⋯) and on the shortcut Ctrl/⌘+, so nothing critical sits at the sidebar bottom.

### Keyboard map
Commands are listed against Windows, Linux (GNOME conventions) and macOS. "Ctrl" on Win/Linux corresponds to "⌘" on macOS unless noted.

| Command | Windows | Linux | macOS |
|---|---|---|---|
| Back | Alt+←, Backspace*, Mouse4 | Alt+←, Mouse4 | ⌘[, Mouse4, (swipe) |
| Forward | Alt+→, Mouse5 | Alt+→, Mouse5 | ⌘], Mouse5 |
| Up to parent folder | Alt+↑ | Alt+↑ | ⌘↑ |
| Home | Alt+Home | Alt+Home | ⇧⌘H |
| Open selected | Enter | Enter | ⌘↓ or Return |
| Quick Look | Space | Space | Space (⌘Y) |
| Toggle preview/info panel | Alt+P | Alt+P (F9 = sidebar) | ⌥⌘I |
| Toggle sidebar | Ctrl+B | F9 / Ctrl+B | ⌃⌘S (Finder uses ⌥⌘S) |
| Search | Ctrl+F, / | Ctrl+F, / | ⌘F, / |
| Focus path bar | Ctrl+L / Alt+D | Ctrl+L | ⇧⌘G (Go to folder) |
| Grid / List view | Ctrl+Shift+1 / Ctrl+Shift+2 | same | ⌘1 / ⌘2 |
| Thumbnail size ± | Ctrl+= / Ctrl+-, Ctrl+wheel | same | ⌘= / ⌘−, ⌘+wheel |
| Select all / clear | Ctrl+A / Esc | same | ⌘A / Esc |
| Extend selection | Shift+arrows | same | ⇧+arrows |
| Rename (if supported) | F2 | F2 | Return |
| Favourite toggle | Ctrl+D | Ctrl+D | ⌘D |
| Add library folder | Ctrl+O | Ctrl+O | ⌘O |
| Refresh / rescan | F5 | Ctrl+R / F5 | ⌘R in browser only |
| **Reader:** exit to folder | Esc | Esc | Esc |
| Next / previous page | →/←, PgDn/PgUp, Space/Shift+Space | same | same (plus ⌥↓/⌥↑) |
| First / last page | Home / End | same | Home / End (⌘↑/⌘↓ when zoomed) |
| Go to page | Ctrl+G | Ctrl+G | ⌘G is taken by Find Next, so use ⌥⌘G |
| Zoom in / out | Ctrl+= / Ctrl+-, Ctrl+wheel, pinch | same | ⌘= / ⌘−, pinch |
| Fit page / fit width / actual size | Ctrl+0 / Ctrl+9 / Ctrl+1 | same | ⌘0 / ⌘9 / ⌥⌘0 |
| Rotate left / right | Ctrl+L / Ctrl+R | same | ⌘L / ⌘R |
| Invert (night) | I | I | I |
| Toggle page strip | F6 | F6 | F6 |
| Full screen / focus | F11 | F11 | ⌃⌘F |
| Print | Ctrl+P | Ctrl+P | ⌘P |
| Settings | Ctrl+, | Ctrl+, | ⌘, |
| Shortcuts sheet | Ctrl+/ or F1 | Ctrl+? | ⌘/ |
| Close window / quit | Ctrl+W / Alt+F4 | Ctrl+W / Ctrl+Q | ⌘W / ⌘Q |

\*Backspace means Back only when no text field has focus, as in File Explorer.

Notes:
- Ctrl+L means *Focus path* in the browser and *Rotate left* in the Reader. This is acceptable because gpui key contexts are per view. Alternatively, use `[`/`]` for rotation (decide in round 2).
- Don't repurpose standard macOS shortcuts. Avoid Control as a macOS modifier, and use Option sparingly [P] https://developer.apple.com/design/human-interface-guidelines/keyboards.
- Bind shortcuts through gpui `KeyBinding` with a `key_context` per view (`Browser`, `Reader`, `QuickLook`), so the same physical key can mean different things in each.

---

## 8. Open questions for round 2
1. **What is a document?** Are `.001`, `.002`, … sibling files the pages of one song? If so, the browser groups them as one item with a page-count badge, and the Reader shows all pages. We need the real attachment samples and the reverse-engineered iPhoto Plus behaviour (how it opened multi-page fax sets).
2. **Metadata:** is there any title, artist or date inside the `.001` header (fax/TIFF-like?), or only the filename and folder? This decides what can be sorted, grouped and searched, and whether Info panel fields can be edited (tags, artist, tuning, key).
3. **Library model:** do we keep watched library roots with a persistent index (fast search, recent, favourites across roots), or browse the filesystem live? Should a file watcher (`notify` crate) be used?
4. **Setlists / collections:** do musicians want user-made playlists or setlists of tabs (the music-player analogy) in v1? That would add a sidebar section and a route.
5. **gpui capabilities to verify:**
   - trackpad swipe back/forward and pinch events on all 3 OSes,
   - native print dialog access (gpui has no print API; we may need platform crates or a "render to PDF, then hand to the OS print dialog" flow),
   - `prefers-reduced-motion` and the OS accent colour per platform,
   - a virtualised grid component in GPUI Kit,
   - title-bar integration of the Back button on Windows and Linux (client-side decorations).
6. **Reader layout:** single page vs continuous vertical scroll vs two-page spread for multi-page tabs. Would musicians on a stand or laptop prefer "half-page turns"?
7. **Shortcut conflicts:** should Ctrl+L / Ctrl+R be used for rotate or for path focus and refresh? Should the Reader also use Space-drag pan *and* Space for next page? We need usability tests.
8. **Thumbnail strategy for 1-bit fax scans:** use a cleaner downscale (area-average plus contrast boost) and decide whether to auto-crop the white margins for thumbnails.
9. **Accessibility:** what is the state of gpui's screen-reader (AccessKit) support in late 2026? This sets how far we can go beyond keyboard-only access.
10. **Branding:** should Lucide `guitar` be the in-app mark, or a custom icon built on the same grid to match the generated app icon?

---

## Sources (primary)
- Apple HIG:
  - Sidebars: https://developer.apple.com/design/human-interface-guidelines/sidebars
  - Split views: https://developer.apple.com/design/human-interface-guidelines/split-views
  - Accessibility: https://developer.apple.com/design/human-interface-guidelines/accessibility
  - Launching: https://developer.apple.com/design/human-interface-guidelines/launching
  - Keyboards: https://developer.apple.com/design/human-interface-guidelines/keyboards
- Apple Support:
  - Mac shortcuts: https://support.apple.com/en-us/102650
  - Preview shortcuts: https://support.apple.com/guide/preview/keyboard-shortcuts-cpprvw0003/mac
- Microsoft Learn:
  - Back navigation: https://learn.microsoft.com/en-us/windows/apps/develop/ui/navigation/navigation-history-and-backwards-navigation
  - NavigationView: https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview
  - List/details: https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/list-details
  - Timing & easing: https://learn.microsoft.com/en-us/windows/apps/design/motion/timing-and-easing
  - Windows shortcuts: https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec
- Fluent 2:
  - Typography: https://fluent2.microsoft.design/typography
  - Layout: https://fluent2.microsoft.design/layout
  - Motion: https://fluent2.microsoft.design/motion
- GNOME HIG:
  - Browsing: https://developer.gnome.org/hig/patterns/nav/browsing.html
  - Keyboard: https://developer.gnome.org/hig/reference/keyboard.html
- Android / Material window size classes: https://developer.android.com/develop/ui/compose/layouts/adaptive/window-size-classes
- Google Drive shortcuts: https://support.google.com/drive/answer/2563044
- Adobe Lightroom Classic shortcuts: https://helpx.adobe.com/lightroom-classic/desktop/introduction-to-lightroom-classic/keyboard-shortcuts.html
- NN/g:
  - Breadcrumbs: https://www.nngroup.com/articles/breadcrumbs/
  - Empty states: https://www.nngroup.com/articles/empty-state-interface-design/
  - Response times: https://www.nngroup.com/articles/response-times-3-important-limits/
  - Skeleton screens: https://www.nngroup.com/articles/skeleton-screens/
  - Progress indicators: https://www.nngroup.com/articles/progress-indicators/
  - Overlay dismissal: https://www.nngroup.com/articles/accidental-overlay-dismissal/
  - Image vs list: https://www.nngroup.com/articles/image-vs-list-mobile-navigation/
- W3C WCAG 2.2:
  - 2.5.8: https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
  - 2.4.13: https://www.w3.org/WAI/WCAG22/Understanding/focus-appearance.html
- gpui:
  - MouseButton: https://docs.rs/gpui/latest/gpui/enum.MouseButton.html
  - NavigationDirection: https://docs.rs/gpui/latest/gpui/enum.NavigationDirection.html
- GPUI Kit: https://github.com/longbridge/gpui-kit, https://gpui-kit.com/component/icon
- Icon repos: see §6.
