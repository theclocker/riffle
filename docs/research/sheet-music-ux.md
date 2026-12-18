# Sheet music and tab reader UX: research round 1

Researched 2026-12-18. Scope: UX patterns from score and tab readers, plus HCI research, to shape a desktop app (Windows, macOS, Linux; Rust + GPUI). The app browses folders of scanned guitar-magazine tab pages (black-and-white, about A4, stored as fax images), previews them, opens them in a reader, and prints them.

**Source reliability.** Most app facts come from vendor docs, App Store listings and forums. Vendor marketing is marked "(vendor claim)". Academic sources are older (2005 and 2011) but still the only controlled studies found. I found no published UX case study (Medium, Behance or agency) on a sheet-music reader. The nearest is a student MuseScore redesign that focuses on gamification, which does not apply here.

---

## 1. What the research says

| Finding | Source | Implication for us |
|---|---|---|
| Musicians read about 1 s or at least 7 notes ahead. Page turns must never leave a gap where the next notes are invisible. | Bell, Church, McPherson, Bainbridge, *Page Turning and Image Size in a Digital Music Stand*, ICMC 2005 ([Waikato](https://researchcommons.waikato.ac.nz/handle/10289/10241)) | Half-page turns and two-up views solve this. A plain single-page swap does not. |
| Six turn methods were compared (single page with stale-line replacement, double page, vertical and horizontal scroll, vertical and horizontal jump). The conclusion: "scrolling techniques did not work as well as page replacement methods", and musicians want to control *when* the display changes. Ratings varied widely (each method had fans and detractors), so the authors recommend offering several methods. **Caveat:** in the paper's own table, vertical scroll had the highest mean rating (3.3 out of 5), which contradicts the text. The sample was tiny. | same | Page replacement triggered by the user is the default. Offer continuous vertical scroll as an option. Make the mode a per-user setting, possibly per score. |
| A small red position marker went unnoticed. Three musicians said "any movement at all became distracting". | same | Do not animate page turns heavily. Give quiet, static feedback (a page counter, or a brief edge tick). |
| Score sizes of about 75% of print can still be read accurately, but users strongly preferred normal or large size (p < 0.001). Use larger music while practising and smaller (fewer turns) once the piece is familiar. | same | Remember zoom per score. Offer quick "fit page / fit width / one size bigger" presets. |
| Musicians sit 0.5 to 1.0 m from the stand. Printed A4 is the legibility benchmark. A 17" monitor was too small for two-up. A 21.5" 1080p display fits **two A4 pages side by side** if top and bottom margins are trimmed. | Laundry, *Sheet Music Unbound*, MSc thesis, Waikato 2011 ([PDF](https://researchcommons.waikato.ac.nz/server/api/core/bitstreams/3912a800-807c-4cc8-8e7f-a2c0504b99aa/content)) | On a desktop, **two-up with automatic margin cropping** is the natural layout for a landscape monitor. Cropping margins is not cosmetic: it is what makes two-up legible. |
| Page turns must finish in under 0.5 s. Transitions need at least 24 fps. | same | Pre-decode the next and previous pages. A turn must never wait on decoding. |
| Musicians whose hands *and* feet are both busy include **electric guitar players using effects pedals**. Pedal turning raises the share of players who can turn without stopping from 5% to 86% across instruments, but guitarists are among those who still cannot. | same (instrument constraint analysis) | Guitarists are the hardest case. Fewer turns (two-up, cropping), a large "next" target, keyboard or pedal support and optional timed or auto turns all matter. |
| Studies of animated turns (Blinov 2007, Pagwiwoko 2008, cited in Laundry) found some visualisation is needed so the reader knows a turn *happened*, especially when something other than the player triggers it. | Laundry 2011, §2.1 | A minimal turn cue (for example, a 150 ms crossfade or a page-number flash) is acceptable. Avoid page-curl animations. |
| Henle users complain that it is "often unclear whether a page turn happened", especially with a Bluetooth pedal, and ask for an optional subtle animation. | [Henle Library App Store reviews](https://apps.apple.com/us/app/id1021283948?l=en-us) | This confirms the point above. Make the cue optional and subtle. |
| In personal information management (PIM) studies, people strongly prefer **folders** over tags for both filing and re-finding, partly from habit. Tag-only and folder-only did about equally well. **Combining both cost more filing time without better retrieval.** | Bergman et al., JASIST 2013 ([abstract](https://ideas.repec.org/a/bla/jamist/v64y2013i10p1995-2012.html)); thesis ([PDF](https://core.ac.uk/download/34088182.pdf)) | Use the folder tree as the primary model, which matches the user's "Google Drive" request. Add *virtual* collections (setlists, favourites, recents) and avoid a heavy tagging workflow in the MVP. |
| eScore (SBCM 2025) is a minimum viable product for synchronised page turning across ensemble devices. It reportedly reduced disruption in live use. | [SBCM 2025](https://sol.sbc.org.br/index.php/sbcm/article/download/43937/43700/) | Only relevant later, if band or multi-device sync is ever wanted. |

---

## 2. Per-app patterns

### forScore (iOS, iPadOS, macOS). The reference app.
Copy:
1. **Half-page turns with a draggable split line that is saved per page.** The top of the next page appears while you finish the bottom of the current one. Version 14.4 added edge arrows that show where the next turn will land. ([KB](https://forscore.co/kb), [14.4](https://forscore.co/fourteen-four/))
2. **Two-up and multi-up**: up to five pages side by side (14.1+), with "landscape sizing" or a fixed 2 or 3 pages. ([KB](https://forscore.co/kb))
3. **Perform mode**: disables everything except paging, expands the *forward* tap zone to the right two-thirds of the screen, blocks accidental annotation, and exits through a single × button. ([Working with scores](https://forscore.co/kb/category/08-working-with-scores/))
4. **Non-destructive Crop** (position, zoom and **deskew up to ±20°**), plus "Crop All Pages Automatically" auto-fit that skips pages already cropped. "Margin Adjustment" is the simpler option for uniform zoom. ([Fixing crooked scans](https://forscore.co/kb/fixing-crooked-scans/), [crop docs](https://forscore.co/documentation/crop))
5. **Links and repeats**: a blue source dot jumps to an orange destination, which flashes twice on arrival. **Rearrange** reorders and duplicates pages so that repeats are one flip away. **Bookmarks** with a page range become "virtual scores" you can add to setlists. **Flags** mark pages for later review. ([Working with scores](https://forscore.co/kb/category/08-working-with-scores/))
6. **Dim pages** for low light without inverting, plus compatibility with Smart Invert. ([Inverting the screen](https://forscore.co/kb/inverting-screen/), [11.1](https://forscore.co/?p=1616))
7. In version 15, the library has a segmented control used *only* to switch lists (All, Recents, Composers, Genres). Sort and filter moved to an overflow popup. There is an optional grid layout with section headers. ([Important updates](https://forscore.co/kb/category/00-important-updates/))

Anti-patterns:
- No true night mode: it defers to OS invert. ([KB](https://forscore.co/kb/inverting-screen/))
- No first-class print. Printing goes through the share sheet.
- Users report slow page-turn recognition and cropping glitches after scanning. ([App Store](https://apps.apple.com/app/id363738376))
- Feature density is very high, and many options are hidden behind gestures. Discoverability is a known cost.

### MobileSheets (Windows, macOS, iOS, Android, e-ink)
Copy:
1. **Display modes**: horizontal pages, vertical scroll, half-page (portrait), two pages. Half-page turn positions can be set per page with a slider so a turn never cuts a bar in half. ([Features](https://www.zubersoft.com/mobilesheets/), [forum](https://zubersoft.com/mobilesheets/forum/thread-11330.html))
2. **Auto-crop on import**, editable later, and per-page cropping where the original file is never modified. Duplicating a page in the page order and cropping each copy differently is a documented trick for splitting a page. ([forum](https://www.zubersoft.com/mobilesheets/forum/showthread.php?tid=3939))
3. **Configurable library tabs** (Songs, Artists, Albums, Collections, Genres, Keys, **Source Type = Sheet Music / Guitar Tab / Lyrics**, Custom Groups and others) with user-chosen order and visibility. It supports up to 20 metadata fields and 10 sort orders. ([Manual](https://www.zubersoft.com/mobilesheets/manual/MobileSheets.htm), [forum](https://zubersoft.com/mobilesheets/forum/showthread.php?tid=4175))
4. **Touch-action mapping**: separate gestures for "turn one page" and "turn two pages", so you can override half-page mode at a page boundary.
5. **Batch print** from library multi-select (songs or setlists), and "Generate Song List" to print a setlist index. ([Scribd guide](https://www.scribd.com/document/512057926/Mobile-Sheets-Pro-Quick), [forum](https://zubersoft.com/mobilesheets/forum/thread-5201.html))
6. Runs on every desktop OS, which shows this app category works on Windows and macOS.

Anti-patterns:
- Night mode is a naive per-pixel invert that changes coloured annotations, and users asked for separate day and night backgrounds. ([forum](https://zubersoft.com/mobilesheets/forum/thread-11319.html))
- "Sharpen" darkens greys but leaves faint strokes faint. ([forum](https://zubersoft.com/mobilesheets/forum/showthread.php?pid=28157))
- The difference between Albums, Collections and Custom Groups confuses users, because too many parallel taxonomies look alike. ([forum](https://zubersoft.com/mobilesheets/forum/showthread.php?tid=4175))
- Two-column mode is ignored when printing.

### Henle Library (classical, publisher-curated)
Copy:
1. **Performance mode** behind a "curtain" icon. It locks settings and hides the metronome, microphone and top bar. Page turns, the repeat jump and playlist auto-advance still work. ([Features](https://henle-library.com/en/features/), [blog](https://blog.henle.de/en/2019/05/13/the-henle-library-app-an-update/))
2. **Tap the left or right third** of the page to go back or forward. A **two-finger tap (or a pedal double-press) jumps back to the start of a repeat**.
3. **Non-destructive annotation copies**: annotating creates a named copy, and the original can never be altered or deleted.
4. **Faceted filters with colour-coded chips** (green composer, red instrumentation, yellow period). Sort options include "Last used".
5. View settings: white or **light-grey background**, printed layout or custom margins and staff spacing, and double-page view in landscape.

Anti-patterns:
- No half-page turn. Reviewers say this makes the app unusable for performing. ([App Store](https://apps.apple.com/us/app/id1021283948?l=en-us))
- No turn feedback (see section 1).
- "The search bar does not tolerate typing errors" (Henle's own docs). Our search must be fuzzy.

### Newzik (iOS and web, ensemble-focused)
Copy:
1. **Non-destructive annotation layers** stacked on the source, which can be toggled and shared, and coloured by author or date. ([newzik.com/app](https://newzik.com/en/app), [blog](https://en.blog.newzik.com/blog/usages-application-newzik-app))
2. **Setlists that reference specific versions or parts** of a score.
3. **Projects** (shared workspaces) sit alongside personal folders.
4. Page turning by pedal, face gesture, half-page, and audio-matched auto-turn (vendor claim).

Anti-patterns: cloud-first design and account gating. A local-folder desktop tool should never require a login.

### nkoda (subscription library)
Copy: **playlists** as curated, shareable collections, and a reader with Bluetooth turning. ([Scoring Notes review](https://www.scoringnotes.com/reviews/nkoda-review/))
Anti-pattern: professionals call it "unusable for performance" because of login and UX bugs. **Reliability is the feature**: no network dependency and no modal surprises mid-performance. ([App Store reviews](https://apps.apple.com/us/app/id1327811418?l=en-us))

### piaScore
Copy: several redundant turn methods (swipe, edge tap, bottom page slider, pedal, remote phone, wink gesture), with a **roughly 2 s debounce** after a gesture turn to prevent double turns. ([Manual](https://piascore.com/manual), [help](https://help.piascore.com/hc/en-us/articles/4407316321037-How-to-turn-a-page-by-gesture-wink))
Anti-pattern: face and gesture features are hard to discover and gated (missing "smile" icon in the FAQ).

### Musicnotes app
Copy: **setlists plus folders**, a "jump to page" control, show or hide annotations, and offline-first behaviour after download. ([Musicnotes Anywhere](https://www.musicnotes.com/anywhere/), [App Store](https://apps.apple.com/ca/app/id924050984))
Anti-pattern: no dark mode or half-page turn found; accessibility "not indicated".

### OnSong (lyrics and chords, PDFs supported)
Copy:
1. **Sets** (for one gig) are distinct from **Books** (long-lived groupings of a large library). This is a clean two-concept model. ([Manual](https://m.onsongapp.com/docs/features/))
2. **Custom metadata** you can browse, sort and display (genre, year and so on).
3. **Pedal "mode chooser"** documents which key codes each pedal mode sends. ([pedal modes](https://onsongapp.com/docs/interface/menubar/utilities-menu/editors/actions/pedals/mode-chooser))

Anti-pattern: basics such as pedals and autoscroll sit behind subscription tiers.

### SongbookPro (Windows, macOS, iOS, Android)
Copy: **auto-crop on import** with later adjustment from "Quick Actions", a **Crop button on the song edit page**, and **tags** added in the edit form. Desktop editing uses keyboard and mouse. ([Release notes](https://songbook-pro.com/release-notes/), [winter 2026 update](https://songbook-pro.com/blog/songbookpro-winter-update-0228), [display settings](https://songbook-pro.com/docs/manual/settings/song-display))

### Ultimate Guitar (Tab Pro)
Copy (guitar-specific reading conventions):
1. **Autoscroll toggle with +/− speed**, or "original speed" synced to the recording. ([Tab tools](https://help.ultimate-guitar.com/en/articles/14880177-what-are-tab-tools-and-how-to-use-them))
2. **Font size stepper (−4 to +5)** plus **Reset** to defaults. The single "reset view" affordance is worth copying.
3. Personal **collections and playlists** with **offline favourites**.

Anti-pattern: tools are split between free and Pro, so one toolbar behaves differently by tier. Text tabs reflow, but our scans cannot reflow (see open questions).

### Songsterr
Copy:
1. A vertical playhead line through the tab, and a search that autocompletes and filters by **instrument, tuning and difficulty**. These are the facets guitarists use. ([Review](https://www.guitarchalk.com/full-songsterr-review/))
2. **High-contrast print**, with a choice of *whole tab* or *selected page*. ([Plus](https://www.songsterr.com/a/wa/plus))
3. Loop a selection, change speed without changing pitch, and count-in before a loop.

Anti-pattern: printing and practice tools are paywalled.

### Soundslice
Copy: "Practice with this image" keeps the **original scanned engraving** while adding interaction. **Drag across the image to define a loop region, and click on the image to seek.** (Aug 2025, [blog](https://www.soundslice.com/blog/291/new-practice-with-a-pdf-or-photo/)) Its optical music recognition (OMR) scanner handles "cruft" on scans. ([Help](https://www.soundslice.com/help/en/creating/importing/74/pdfs)) For us, the lesson is that a *region on a scanned page* can be a first-class object (bookmark, loop or crop) without any OMR.
Anti-pattern: online only, and OMR is still labelled beta.

### Guitar Pro 8 (desktop tab editor)
Copy: named view modes, **Page – Vertical, Page – Grid, Page – Scroll, Screen – Vertical and Screen – Horizontal**, chosen from the View menu or toolbar, with a **preference for the default display mode** when opening files. Page and Grid modes are recommended for print preparation. There is a print preview, and Ctrl+P goes straight to it. ([Display modes](https://www.guitar-pro.com/docs/gp8/display-options/page-screen), [Print](https://www.guitar-pro.com/docs/gp8/import-export/print))
Anti-pattern: the print button vanishes from the toolbar when the window is narrow. Core actions must not depend on window width.

### MuseScore (app and reader)
Copy: practice mode with tempo and loop, and auto-scroll that keeps the current notes visible. ([App Store](https://apps.apple.com/app/musescore-sheet-music/id835731296))
Anti-pattern: reviewers find the scrolling layout harder to navigate than page view, and long scores freeze. Paging should be the default, and large files must stay fast.

### Dorico and Sibelius view modes
Copy: three explicit views with **keyboard shortcuts**: Page (exactly as printed), Galley or Panorama (one continuous strip) and Fill (stretch to window), via Ctrl/Cmd+Alt+1, 2 and 3. ([Dorico view types](https://steinberg.help/dorico/v4/en/dorico/topics/user_interface/user_interface_view_types_r.html), [SOS Dorico 6](https://www.soundonsound.com/reviews/steinberg-dorico-6?amp))
Anti-pattern: switching views loses the reading position (forum complaints). Always preserve the anchor (page and vertical offset) across view and zoom changes.

### Printing conventions (Dorico, Finale, Acrobat, macOS)
- Offer **2-up** (two pages per sheet) and **Booklet** (imposed for fold and staple) as distinct options. Choose landscape automatically for 2-up. ([Dorico page arrangements](https://steinberg.help/dorico/v4/en/dorico/topics/print_mode/print_mode_pages_arrangements_for_printing_exporting_r.html), [Acrobat booklets](https://helpx.adobe.com/acrobat/kb/print-booklets-acrobat-reader.html))
- Jazz and commercial charts are often printed for **fanfold or side-by-side spreads** to avoid turns. Classical music uses booklets. ([Finale blog](https://www.finalemusic.com/?p=5098))
- Without a duplex printer, a two-pass manual duplex fallback is a known need.

### Pedals and hardware
Bluetooth page turners present themselves as **keyboards**. Common modes send **Up/Down arrows, PgUp/PgDn, Left/Right arrows, or Space/Enter**. The PgUp/PgDn and arrow modes are the ones vendors recommend for desktop document apps. Some pedals sleep, so the first press only wakes them, and repeated presses sometimes fail to register unless the foot lifts fully. ([AirTurn BT-200 manual](https://www.mcgill.ca/library/files/library/bt200_manual.pdf), [PEDpro manual](https://cdn.shopify.com/s/files/1/1109/4160/files/apps_PEDpro-Manual-English.pdf), [Gadgeteer review](https://the-gadgeteer.com/?p=195131), [iRig BlueTurn](https://www.guitarworld.com/gear/ik-multimedia-ships-irig-blueturn-wireless-backlit-page-turner))

---

## 3. Recommendations for our app

The recommendations are grouped by priority. **P0** means the MVP must have it, **P1** means soon after, and **P2** means later.

### Library and browsing (Google-Drive-like)
- **P0. The folder tree is the source of truth.** One or more "library roots", with a left sidebar of roots and folders, breadcrumbs, and a grid or list toggle with large page thumbnails. Show a page count badge on multi-page items, and a preview pane that pages through a file without opening it. Section 1 supports folder-first.
- **P0. Recents, Favourites and Search** as fixed sidebar entries above the tree, as forScore 15 does with Recents. Sort by name, date modified and last opened.
- **P0. Fuzzy search** (tolerant of typos and diacritics) over file name, folder path and metadata, with results grouped by folder. Henle's strict search is the anti-pattern.
- **P1. Setlists** ("Sets" in OnSong) as ordered *virtual* lists that reference files or page ranges. They can be reordered by drag, and the reader pages through a whole set seamlessly. Keep **one** virtual-grouping concept beyond folders, not MobileSheets' five.
- **P1. Metadata** stored in a sidecar database, never in the image files: Song, Artist, Magazine, Issue (year and month), Pages, Tuning, Difficulty, Transcriber, plus a Rating or Favourite. Auto-fill from folder and file-name patterns. Facet chips coloured by field, as in Henle. Use Songsterr's facets (instrument, tuning, difficulty) for filtering.
- **P2. Smart collections** (saved filters) and free tags. Defer tags, given the PIM evidence.

### Reader
- **P0. View modes with one-key switching**, like Dorico's 1, 2 and 3: **Single page**, **Two-up**, **Continuous vertical scroll**. Default to two-up when the window is landscape and wide enough, otherwise single page. Remember the choice per score.
- **P0. Fit modes**: fit page, fit width, actual size, plus zoom presets. Remember zoom per score. Preserve the reading anchor across mode and zoom changes.
- **P0. Turning input**: Right, Down, PgDn, Space and the mouse wheel go forward; Left, Up, PgUp and Shift+Space go back. Home and End, a Go to page box, and a page strip or thumbnail scrubber. Clicking the right two-thirds goes forward and the left third goes back, as forScore and Henle do. **Pedal-compatible by construction**, because pedals send these keys.
- **P0. Instant turns.** Pre-decode pages N−1, N+1 and N+2, and turn in under 100 ms (the research ceiling is 0.5 s). Use an optional subtle turn cue (a page-number flash or a 120 ms fade). No page curl.
- **P0. Non-destructive page fixes**: rotate 90 or 180 degrees, **deskew slider (±20°) with an auto-deskew suggestion**, **auto-crop margins** with an "apply to all pages" option and manual handles, all stored as edits in a sidecar. Show an "Edited" badge and a "Reset page" action. Every reference app (forScore, MobileSheets, SongbookPro) is non-destructive.
- **P0. Performance (Stage) mode**: hide all chrome, enlarge the turn targets, disable editing and drag, keep the screen awake, and exit with Esc or a single visible ×. Use a full-screen window.
- **P1. Half-page turns** in single-page mode, with a **per-page draggable split line**, as forScore and MobileSheets do. Also a "turn two pages" key (for example Shift+PgDn) to override the half step.
- **P1. Display tints**: Paper (white), Warm/Sepia, Light-grey (Henle) and **Night (inverted)**. Because the sources are 1-bit black and white, inversion is lossless and avoids MobileSheets' colour problem. Add a **Dim** level, as forScore does. Apply tints to the page image only, never to UI annotations.
- **P1. Scan clean-up toggles** for faint or noisy fax pages: despeckle, thicken strokes (morphological dilate), contrast. These are view-time only. MobileSheets' "sharpen" anti-pattern shows that a dedicated *stroke-darkening* filter is needed for 1-bit scans.
- **P1. Bookmarks, flags and jump links** (forScore's blue-to-orange model) for repeats and D.S./coda, plus a "back to previous position" key after a jump.
- **P2. Autoscroll** with speed control (UG), and timed auto-turn (forScore Autoturn with beats per page). This is especially relevant for guitarists whose feet are on effects pedals.
- **P2. Region objects** on a scan (Soundslice-style drag-select), used for bookmarks, zoom-to-region "staff focus" or loop notes. Annotation layers (Newzik and Henle model, non-destructive, toggleable).

### Printing
- **P0.** A print dialog with an in-app preview. Scope options: current page, page range, whole file, selected files, setlist. Fit to page with the **crop and deskew edits applied**, orientation chosen automatically, and margins. Print 1-bit images at device resolution without blur (integer scale or threshold).
- **P1.** 2-up and **Booklet** imposition, and a "high-contrast" print option (Songsterr) that applies the stroke-thicken filter.
- **P2.** Manual duplex helper (odd pages, then even pages), a printable setlist index ("Generate Song List" in MobileSheets), and export of a cleaned PDF.

### Cross-cutting
- No login and no network dependency (the nkoda lesson).
- Every core action works from the keyboard and the menu, regardless of window width (the Guitar Pro anti-pattern).
- One consistent layout: sidebar plus content, where the reader replaces the content area. Back (Alt+Left or Cmd+[) returns to the exact browse scroll position and selection.

---

## 4. Open questions for round 2

1. **Fax image specifics.** Are the attachments TIFF G3 or G4? Are they at *standard* fax resolution (about 204×98 dpi, which needs 2× vertical aspect correction) or *fine* (204×196)? Are files multi-page? This determines decoding, thumbnail and print paths. Inspect the actual files.
2. **How are the files organised today?** Is there one file per song or one per magazine issue? Do file names encode the song, artist and issue? This decides how much metadata we can infer automatically and whether "split an issue into songs" (bookmarks with page ranges) is P0.
3. **How do guitarists actually turn pages?** Do they use pedals given their pedalboards, a keyboard or mouse at a desk, or just print? Is timed or autoscroll more valuable than half-page turns for this user? This would need a short user interview or a forum and Reddit survey.
4. **Typical display.** Is it a laptop at a desk or a large monitor or TV near the practice spot? This decides the default view (two-up versus single page) and whether a "music stand distance" size preset is needed.
5. **Print priority.** How often does the user print versus read on screen? Are booklet or 2-up imposition needed in the MVP?
6. **Auto-crop and deskew on 1-bit magazine scans.** Which algorithms work reliably (projection-profile deskew versus Hough transform; content bounding box with noise rejection)? Is there a Rust crate, or must we implement them? Benchmark on the real attachments.
7. **Which concept users expect** for groupings beyond folders: Setlist, Collection, Playlist or Book? Validate naming with musician-facing apps and test it.
8. **Annotation.** Does the user need pen or text markup at all? If so, it pushes the layer model and data format into the MVP architecture.
9. **Accessibility in GPUI.** Does it support keyboard focus, screen readers and high-contrast mode across platforms? This needs a GPUI-specific check.
10. **Missing evidence.** There is no modern (2020+) controlled study of half-page versus two-up versus scroll for reading *tablature* rather than standard notation. The Notivo thesis (FH Upper Austria) and the UW "Virtuoso" project materials were found but not read in full. Fetch them, along with forScore's "What's new in 15.2" page.

---

## Sources (consolidated)
- Bell et al. 2005, Page Turning and Image Size in a Digital Music Stand: https://researchcommons.waikato.ac.nz/handle/10289/10241
- Laundry 2011, Sheet Music Unbound (MSc, Waikato): https://researchcommons.waikato.ac.nz/server/api/core/bitstreams/3912a800-807c-4cc8-8e7f-a2c0504b99aa/content
- eScore, SBCM 2025: https://sol.sbc.org.br/index.php/sbcm/article/download/43937/43700/
- UW CSE440 Virtuoso (contextual inquiry): https://courses.cs.washington.edu/courses/cse440/11sp/projects/virtuoso/designprocess/contextual.pdf
- Notivo thesis: https://pure.fh-ooe.at/en/studentTheses/notivo-digital-sheet-music-for-wind-instrumentalists/
- PIM folders vs tags: https://ideas.repec.org/a/bla/jamist/v64y2013i10p1995-2012.html , https://core.ac.uk/download/34088182.pdf
- forScore KB: https://forscore.co/kb , https://forscore.co/kb/category/08-working-with-scores/ , https://forscore.co/kb/fixing-crooked-scans/ , https://forscore.co/kb/inverting-screen/ , https://forscore.co/kb/category/00-important-updates/ , https://forscore.co/fourteen-four/
- MobileSheets: https://www.zubersoft.com/mobilesheets/ , https://www.zubersoft.com/mobilesheets/manual/MobileSheets.htm , forum threads linked inline
- Henle: https://henle-library.com/en/features/ , https://blog.henle.de/en/2019/05/13/the-henle-library-app-an-update/
- Newzik: https://newzik.com/en/app
- nkoda: https://www.scoringnotes.com/reviews/nkoda-review/
- piaScore: https://piascore.com/manual
- Musicnotes: https://www.musicnotes.com/anywhere/
- OnSong: https://m.onsongapp.com/docs/features/
- SongbookPro: https://songbook-pro.com/release-notes/ , https://songbook-pro.com/blog/songbookpro-winter-update-0228
- Ultimate Guitar: https://help.ultimate-guitar.com/en/articles/14880177-what-are-tab-tools-and-how-to-use-them
- Songsterr: https://www.songsterr.com/a/wa/plus , https://www.guitarchalk.com/full-songsterr-review/
- Soundslice: https://www.soundslice.com/blog/291/new-practice-with-a-pdf-or-photo/ , https://www.soundslice.com/help/en/creating/importing/74/pdfs
- Guitar Pro 8: https://www.guitar-pro.com/docs/gp8/display-options/page-screen , https://www.guitar-pro.com/docs/gp8/import-export/print
- MuseScore app: https://apps.apple.com/app/musescore-sheet-music/id835731296
- Dorico: https://steinberg.help/dorico/v4/en/dorico/topics/user_interface/user_interface_view_types_r.html , https://steinberg.help/dorico/v4/en/dorico/topics/print_mode/print_mode_pages_arrangements_for_printing_exporting_r.html
- Printing: https://helpx.adobe.com/acrobat/kb/print-booklets-acrobat-reader.html , https://www.finalemusic.com/?p=5098
- Pedals: https://www.mcgill.ca/library/files/library/bt200_manual.pdf , https://cdn.shopify.com/s/files/1/1109/4160/files/apps_PEDpro-Manual-English.pdf , https://the-gadgeteer.com/?p=195131
