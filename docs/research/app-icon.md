# App icon research: Riffle

Research date: 2026-12-18. Scope: platform icon specs (macOS, Windows, Linux), an audit of competitor icons, design principles, six concepts, and ready-to-use image-generation prompts.

Visual direction: "Liner Notes".

| Token | Hex | Use in icon |
|---|---|---|
| Paper | `#F2F0EB` | page surface, light plate |
| Paper shade | `#E4E0D6` | back pages, page edges (derived) |
| Ink | `#1A1917` | staff lines, dark plate, outlines |
| Ink deep | `#161514` | dark-mode plate |
| Press Red | `#B5321F` | the single accent: corner, ribbon, label |
| Press Red deep | `#8E2414` | shadow side of red (derived) |
| Press Red light | `#FF7B5E` | dark-appearance accent |

---

## 1. Platform guidelines and the files to produce

### 1.1 Apple macOS (Tahoe 26, Golden Gate 27)

**What the HIG says now.** These points come from the [HIG App icons page](https://developer.apple.com/design/human-interface-guidelines/app-icons). Its change log has entries dated 28 Oct 2026 ("app icon format options") and 8 Jun 2026 ("Refined guidance for Liquid Glass").

- **Layers.** macOS icons are built from a background layer and one or more foreground layers. The system adds Liquid Glass effects: specular highlights, refraction and translucency.
- **Shape and canvas.** The layout is square at **1024×1024 px**. The system applies the rounded-rectangle mask itself.
  - Provide **square, unmasked layers**. Pre-masked layers make edges look jagged and spoil the specular highlights.
  - Keep primary content centred so the mask does not truncate it.
- **Appearances.** macOS has Default, Dark, Clear light, Clear dark, Tinted light and Tinted dark. The system generates any variant you don't provide.
  - Keep the same core features in every appearance.
  - Base the dark variant on the light one.
- **Effects.** Don't bake in highlights, drop shadows between layers, bevels, blurs or glows. The system adds these dynamically.
- **Edges and shapes.** Prefer clearly defined edges in foreground layers, not feathered ones. Filled, overlapping shapes work better than outlined ones.
- **Content.**
  - Avoid text unless it's essential.
  - Prefer illustration to photos.
  - Avoid extremely thin lines and sharp corners.
  - Don't replicate UI components or screenshots.
- **Colour spaces.** sRGB, Gray Gamma 2.2 or Display P3.
- **Formats.** You can supply either a nonlayered bitmap or a layered Icon Composer `.icon` file.
  - From a bitmap, the system tries to split it into two layers automatically. It does *not* apply glass to thin lines or text.
  - The `.icon` file is recommended for control.

**Icon Composer.** Source: [Creating your app icon using Icon Composer](https://developer.apple.com/documentation/xcode/creating-your-app-icon-using-icon-composer).

- Draw layers on a 1024×1024 canvas and export them as **SVG**. Use PNG only for raster or mesh-gradient art. Convert any text to outlines.
- Don't export the canvas mask, and don't bake in background, blur, shadow or opacity. You set those in Icon Composer.
- Use at most **four groups**. Liquid Glass settings apply per group: mode (Individual or Combined), specular, blur, refraction, translucency and shadow.
- Annotate the Default, Dark and Mono appearances. Clear and tinted are previews of Mono.
- When an app also targets older macOS versions, Xcode generates fallback images for them from the `.icon` file.
- Icon Composer 2 (beta at WWDC 2026) has a 26 / 27 rendering comparison toggle.
  - In versions earlier than 27, Refraction has no visible effect.
  - Specular comes out as simply on or off.

**What changed in macOS 26 and 27.**

- **macOS 26 Tahoe forces every app icon into Apple's squircle.** Non-conforming icons are shrunk onto a grey plate, often called "squircle jail". Sources: [9to5Mac](https://9to5mac.com/2025/08/07/macos-26-icon-changes/) and the [Apple Developer Forums thread](https://developer.apple.com/forums/thread/797971).
- **macOS 27 Golden Gate refined the rendering:** sharper, less blurry, with directional specular removed. Sources: [Michael Tsai roundup](https://mjtsai.com/blog/2026/06/09/liquid-glass-27-icons/) and [MacStories](https://www.macstories.net/linked/wwdc-2026-macos-27-icon-refinements/).
- **Third-party icons still appear to be held to the squircle.** As of June 2026 developers were still asking Apple to lift the rule ([Rogue Amoeba, "Free the icons"](https://weblog.rogueamoeba.com/2026/06/26/free-the-icons/)).
- **Implication for Riffle:**
  - Design to the full-bleed square with the system mask.
  - Never use a custom silhouette on macOS.
  - The fanned-page shape lives *inside* the squircle.

**How a non-Xcode Rust/GPUI app ships this.** These are community-sourced findings; verify them on CI.

- Compile `AppIcon.icon` with `actool` from Xcode 26 or later into `Assets.car`. Set `CFBundleIconName = AppIcon` in Info.plist.
  - The folder must be named `AppIcon.icon`. Otherwise actool silently writes nothing.
  - Sources: [CodexBar icon notes](https://tangled.org/alice.mosphere.at/CodexBar/raw/main/docs/icon.md) and [electron-builder #9254](https://github.com/electron-userland/electron-builder/issues/9254).
- Tauri's bundler uses the same approach. It only emits `Assets.car` when actool is version 26 or later ([tauri-bundler icon.rs](https://docs.rs/crate/tauri-bundler/2.9.2/source/src/bundle/macos/icon.rs)).
- Also ship `AppIcon.icns` (`CFBundleIconFile`) as the fallback for macOS 11–15 and for tools that read only `.icns`.

### 1.2 Windows 11 (Fluent)

**Design rules.** Source: [App icon design](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-design), updated 2026-07-14.

- **Metaphor.** Use one metaphor, two at most. Prefer a literal one. No typography.
- **Grid.** Design on a **48×48 grid**. Exterior corner radius is 2 px and interior is 1 px at 48 px.
- **Silhouette.** Keep it distinctive, with few shapes and few corners. Add detail only to the most prominent layer.
- **Gradients.** Keep them subtle: one or two steps, default angle **120°**, with light coming from the top left.
- **Palette.** Use a monochrome or analogous palette.
- **Contrast.**
  - At least **half the icon must pass 3:1** against both the light and the dark theme.
  - Red is hard to keep legible on the dark theme.
- **Perspective.** Draw it **front-facing (straight-on)**. Use perspective only when the object can't be read without it.
- **Layers and shadows.** Layers are flat and parallel to the viewer. Subtle inner and object shadows separate layers.
- **High contrast.** Windows 11 no longer requires high-contrast assets.

**Sizes and files.** Source: [App icon construction](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction), updated 2026-08-05.

| Scale | 100% | 125% | 150% | 200% | 250% | 300% | 400% |
|---|---|---|---|---|---|---|---|
| Title bar, tray, context menu | 16 | 20 | 24 | 32 | 40 | 48 | 64 |
| Taskbar, search, all apps | 24 | 30 | 36 | 48 | 60 | 72 | 96 |
| Start pins | 32 | 40 | 48 | 64 | 80 | 96 | 256 |

- **Minimum `.ico` set:** 16, 24, 32, 48 and 256. Windows only ever scales down, so the 256 frame is required.
- **Plating.** Transparent (unplated) icons are preferred. Plated icons must handle light and dark theming themselves.
- **MSIX (Store) packages:**
  - Provide `AppList.targetsize-{16,20,24,30,32,36,40,48,60,64,72,80,96,256}.png` in three variants: plain, `_altform-unplated` (dark) and `_altform-lightunplated` (light).
  - Without the unplated variants, Windows shrinks the icon onto a backplate.
- **Store also requires:**
  - `StoreLogo.scale-{100,125,150,200,400}` (50 px base).
  - `MedTile` (Square150x150) at least at scale-100.
  - `Square44x44Logo` at scale 100, 200 and 400.
  - Optionally `Wide310x150`, `LargeTile`, `SmallTile` and `SplashScreen`.

### 1.3 Linux (freedesktop, GNOME, KDE, Flathub)

- **freedesktop Icon Theme Spec** ([spec](https://specifications.freedesktop.org/icon-theme/latest/)):
  - "Minimally you should install a 48x48 icon in the hicolor theme."
  - SVG goes in `hicolor/scalable/apps/`. PNG and SVG are supported. Extensions must be lowercase.
  - The file name is the app ID, and the `.desktop` file has `Icon=<app-id>`.
- **GNOME HIG** ([App icons](https://developer.gnome.org/hig/guidelines/app-icons.html)):
  - **Canvas.** 128×128 with a **2 px grid**. Don't fill the canvas, avoid extreme aspect ratios, and sit the icon on the template baseline.
  - **Style.** Simple and geometric, but **not flat**. A darker "front profile" (about 4 px) sits at the bottom.
  - **Colour and light.** Flat colour on flat surfaces, with gradients only on curved ones. Light comes from straight above.
  - **Shadows.** No shadows outside the silhouette.
  - **Metaphor.** Physical domain objects or their older analogue forms are encouraged. "Icons must be unique."
  - **Symbolic version.** A symbolic (monochrome 16×16 SVG) version is required, named `<app-id>-symbolic.svg` and installed in `hicolor/symbolic/apps/`.
  - **Tool.** Use [App Icon Preview](https://flathub.org/apps/org.gnome.design.AppIconPreview) to build and test.
- **Flathub** ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements), [quality guidelines](https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines/quality-guidelines)):
  - Provide SVG, or PNG of at least 256×256.
  - Keep a reasonable footprint, off the edges.
  - It must contrast on both light and dark backgrounds: avoid single-colour glyphs and dark edges.
  - No baked-in shadows or glows.
  - Not too detailed, but not a flat one-colour symbol either.
- **KDE Breeze** accepts the same hicolor install. Its HIG ([develop.kde.org/hig/icons](https://develop.kde.org/hig/icons)) favours flat, colourful shapes, so the GNOME-style SVG works in both.

### 1.4 Deliverables checklist

The app ID `com.example.Riffle` is a placeholder; replace it with the real reverse-DNS ID.

**Master sources (vector, in repo `assets/icon/`)**

- [ ] `riffle-master.svg`: 1024×1024 full-bleed square, with layers named `00-background`, `10-pages-back`, `20-page-front` and `30-accent`.
- [ ] `riffle-unplated.svg`: the motif only, on a transparent background, sized for Windows and Linux.
- [ ] `riffle-symbolic.svg`: 16×16 monochrome, `currentColor`-friendly.
- [ ] `riffle-small.svg`: a hand-hinted 16/24/32 px version with detail removed (see §3).

**macOS**

- [ ] `AppIcon.icon` (Icon Composer bundle): SVG layers, at most 4 groups, with Default, Dark and Mono annotated.
- [ ] `Assets.car`, compiled by `actool` (Xcode 26+) in CI. Set `CFBundleIconName=AppIcon`.
- [ ] `AppIcon.icns` from `AppIcon.iconset`. Set `CFBundleIconFile=AppIcon`. It contains 10 PNGs: `icon_16x16`, `@2x` (32), `icon_32x32`, `@2x` (64), `icon_128x128`, `@2x` (256), `icon_256x256`, `@2x` (512), `icon_512x512` and `@2x` (1024). Build with `iconutil -c icns`.
  - These legacy PNGs need the squircle baked in with transparent margin. Use Apple's macOS app icon template from [Apple Design Resources](https://developer.apple.com/design/resources/).
- [ ] Optional: a document icon for any associated file types. Note that the `.icns` for documents is generated by the system on macOS 11+.

**Windows**

- [ ] `riffle.ico` with frames 16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96 and 256. Store the 256 frame PNG-compressed and the rest as 32-bit BMP/PNG. The required minimum is 16, 24, 32, 48 and 256.
- [ ] Hand-tune 16, 20 and 24, not just downsample (see §3).
- [ ] Embed the `.ico` as the exe resource (e.g. via the `winresource` or `embed-resource` crate). Also set it as the window and taskbar icon at runtime.
- [ ] If shipping MSIX or the Store: `AppList.targetsize-*` × 3 variants, `Square44x44Logo.scale-{100,200,400}`, `Square150x150Logo.scale-{100,200,400}`, `StoreLogo.scale-{100,125,150,200,400}`, and optionally `Wide310x150Logo` and `SplashScreen`.

**Linux**

- [ ] `share/icons/hicolor/scalable/apps/com.example.Riffle.svg`
- [ ] `share/icons/hicolor/symbolic/apps/com.example.Riffle-symbolic.svg`
- [ ] PNG fallbacks at `share/icons/hicolor/{16,22,24,32,48,64,128,256,512}x{…}/apps/com.example.Riffle.png`. 48 is mandatory per spec, and 256+ for Flathub, AppImage and Snap.
- [ ] `com.example.Riffle.desktop` with `Icon=com.example.Riffle`, plus AppStream `com.example.Riffle.metainfo.xml`.
- [ ] Ensure the window `app_id` (Wayland) and `WM_CLASS` (X11) equal `com.example.Riffle` so the compositor matches the window to the `.desktop` icon.
- [ ] Optional: a `-devel` / nightly variant with a striped band, as App Icon Preview generates.

**In-app and web**

- [ ] A 512 PNG for the About dialog, a 32/16 favicon, and a 1200×630 social card.
- [ ] Rendering sheet: every size at 1× and 2× on paper `#F2F0EB`, ink `#161514`, the Windows accent and the GNOME default wallpaper. Review it before sign-off.

---

## 2. Competitor and adjacent icon audit

Method: current US App Store artwork was pulled from each listing on 2026-12-18 and viewed side by side at 96 px and at a true **16 px**.

| App (listing) | Dominant motif | Colour | Shape and finish | What survives at 16 px |
|---|---|---|---|---|
| [forScore](https://apps.apple.com/us/app/forscore/id363738376) | Black calligraphic "fs" ligature, like an integral or f-hole | Cyan-to-teal gradient plate, ink glyph | Flat squircle | Bright cyan tile with a dark vertical squiggle. The colour does all the work. |
| [MobileSheets](https://apps.apple.com/us/app/mobilesheets/id1620569987) | White treble clef | Sky-blue `~#13B3F0` plate | Flat | Blue tile with a thin white mark. The clef becomes a hairline, so it reads only as "blue". |
| [Newzik](https://apps.apple.com/us/app/newzik-sheet-music-reader/id966963109) | Single white eighth-note flag/stem, oversized and cropped | Peach-to-coral gradient | Soft gradient | Peach tile with a white tick. Warm and calm. |
| [Songsterr](https://apps.apple.com/us/app/songsterr-tabs-chords/id399211291) | White guitar headstock with tuning pegs, merged into an "S" | Saturated blue gradient | Glossy-flat | Blue tile with a white blob. The headstock detail is lost. |
| [Ultimate Guitar](https://apps.apple.com/us/app/ultimate-guitar-chords-tabs/id357828853) | Bold yellow "G" with a circular arrow (seasonal: holiday sparkles and trees in Dec 2026) | Black plate, yellow glyph | Flat, high contrast | Black tile with a yellow ring. Strongest small-size contrast in the category. |
| [Guitar Pro](https://apps.apple.com/us/app/guitar-pro/id400666114) | White guitar pick with "gp" monogram | Azure blue gradient | Flat | Blue tile with a white pick silhouette. The pick shape survives. |
| [MuseScore (mobile)](https://apps.apple.com/us/app/musescore-sheet-music-chords/id835731296) | Cyan "S/3" swirl, a stylised clef-like curl | Deep aubergine/navy plate, cyan glyph | Flat | Dark tile with a cyan curl. |
| Soundslice ([site](https://www.soundslice.com/), web-first) | Ink "∫" stroke over **staggered horizontal coral/amber lines (staff lines)** | White plate, coral `#EA684A`, amber `#E9A353` | Flat | Orange stripes. **Owns the "coloured staff lines" idea, so avoid it.** |
| [Henle Library](https://apps.apple.com/us/app/henle-library/id1021283948) | Serif "G H" publisher monogram, engraved | Slate-blue-grey gradient, ink glyph | Muted, editorial | Grey tile. Elegant but invisible at 16 px. Closest in *tone* to Riffle. |
| [Moises](https://apps.apple.com/us/app/moises-the-musicians-app/id1515796612) | Two cyan sine waves (stems) | Black plate, electric cyan | Flat neon | Black tile with cyan zig-zags. |
| [Fender Tune](https://apps.apple.com/us/app/fender-tune-guitar-tuner-app/id1107017950) | White Fender script over a Strat headstock | Fender red-orange gradient | Brand wordmark | Red tile. Text unreadable. |
| [GarageBand](https://apps.apple.com/us/app/garageband/id408709785) | Orange/brown photoreal electric-acoustic guitar body | Black plate | Rendered 3D (Liquid Glass) | Orange guitar on black. |
| [Spotify](https://apps.apple.com/us/app/spotify-music-and-podcasts/id324684580) | Green circle with three curved black "sound-wave" bars | Spotify green `#1ED760` on black | Flat | Green dot. The category's gold standard for small sizes. |
| [TIDAL](https://apps.apple.com/us/app/tidal-music-hifi-sound/id913943275) | Four white diamonds (tetromino-like) | Pure black plate, white | Flat, monochrome | Black tile with a white diamond cluster. Proves a monochrome icon can work. |
| [Apple Music](https://apps.apple.com/us/app/apple-music/id1108187390) | Black beamed eighth notes | White/near-white plate (27-era, criticised as colourless) | Liquid Glass | White tile with a black note. Generic. |
| [Musicnotes](https://apps.apple.com/us/app/musicnotes-sheet-music-reader/id924050984) | Geometric white note built from a quarter-circle and stem | Navy `~#0E2236` | Flat | Navy tile with a white mark. |
| [Piascore](https://apps.apple.com/us/app/piascore-sheet-music-reader/id406141702) | Blue music stand holding a score | White plate, blue | Skeuo-lite | Blue lectern. The *object* metaphor is unique in the category. |
| [Chordify](https://apps.apple.com/us/app/chordify-songs-chords-tuner/id1073624757) | White "C" crescent | Teal | Flat | Teal tile. |

**Liquid Glass-era and editorial references:**

- [Apple Books](https://apps.apple.com/us/app/apple-books/id364709193): an open white book on an orange plate. This is the canonical "pages" icon, and orange is *taken* for open-book reading apps.
- [Apple Podcasts](https://apps.apple.com/us/app/apple-podcasts/id525463029): a layered glass capsule on purple. Shows foreground translucency.
- [Things 3](https://apps.apple.com/us/app/things-3/id904237743): a blue tile with a white checkbox. Overlapping filled shapes with a subtle bevel; textbook "single strong silhouette".
- [Halide Mark III](https://apps.apple.com/us/app/halide-mark-iii-pro-camera/id885697368): a satin-metal aperture on a grey squircle. The tactile, material-honest approach.
- [Kindle](https://apps.apple.com/us/app/amazon-kindle-reading-app/id302584613): a reader-under-tree silhouette on a cyan gradient.
- [Goodnotes](https://apps.apple.com/us/app/goodnotes-ai-notes-docs-pdf/id1444383602): cyan text lines with a black pen on a white plate. **Horizontal lines plus a white page is close to our territory, so differentiate.**

**Takeaways**

1. **Blue and cyan are saturated.** Used by forScore, MobileSheets, Songsterr, Guitar Pro, Chordify, Kindle, Goodnotes, Musicnotes and MuseScore. Black-with-neon belongs to Moises, UG and Spotify. **Warm paper with Press Red is unoccupied.** The nearest are Newzik (peach) and Fender (brand red), and neither pairs cream paper with ink black.
2. **Notes and clefs are generic.** Apple Music, Newzik, MobileSheets and Musicnotes all use a note or clef, and none of them is memorable. Guitar bodies (GarageBand) and headstocks (Songsterr, Fender) are taken, and so is the pick (Guitar Pro).
3. **Nobody uses the page/document object** except Piascore (music stand) and Books (open book). A *stack of loose, riffled tab sheets* is free. Use **six lines** as the domain signal: TAB has six lines, standard staff has five. The lines must be **ink-black and straight**, not coloured or staggered, to stay clear of Soundslice and Goodnotes.
4. **What wins at 16 px is one colour block plus one contrasting silhouette** (Spotify, UG, TIDAL). Fine glyphs (clefs, monograms, scripts) disappear.

---

## 3. Design principles for Riffle's icon

1. **One silhouette, recognisable in pure black.** Test by filling the motif solid black at 32 px. If you can't tell it's "a stack of pages", it's too subtle.
2. **Three colours maximum: paper, ink, red.** Red is the accent and covers no more than about 15% of the area. It is the *recognition hook* at 16 px, like Spotify's green.
3. **Use the page as the object and the six lines as the domain.**
   - Draw six horizontal ink rules on a cream page: TAB, not a five-line staff.
   - At 1024 px they can carry two or three tiny note-heads or fret dots. Drop them at 64 px and below.
   - At 16–24 px, collapse to three heavier lines. Six 1-px lines at 16 px merge into grey.
4. **"Riffle" means motion through a stack.** Express it with a fan or offset of 2–3 sheets: a small rotation of about 6–10° per sheet around a shared bottom corner. Don't use motion blur.
5. **Front-facing, flat layers.** Windows requires straight-on views, GNOME wants a subtle front profile, and Apple adds its own depth. So draw flat, parallel sheets and let each platform's renderer add the glass or shadow. The only depth cue we draw is the slight darkening of the back sheets (`#E4E0D6`).
6. **Plate per platform.**
   - **macOS:** a full-bleed square plate, which the system masks. Use **ink `#1A1917`** (default) so the cream pages pop. Pages on a cream plate would vanish.
   - **Windows and Linux:** **unplated** pages on transparent. The cream fill plus a 2 px (at 48) ink outline passes 3:1 on both light and dark taskbars.
   - **Dark appearance (macOS):** plate `#161514`, accent `#FF7B5E`.
   - **Tinted and clear:** the pages carry the shape; red maps to the tint.
7. **Contrast budget.**
   - Press Red on ink `#161514` is about **3.0:1**, which is borderline. Never let red sit directly on the dark plate without a cream neighbour. Put it on the page (about **5.3:1** on paper) or switch to `#FF7B5E` in dark mode.
   - Cream on ink is about 15:1, so the page silhouette carries accessibility.
8. **Hand-made small sizes.** Draw 16/20/24/32 separately on a pixel grid:
   - one or two sheets instead of three,
   - three lines instead of six,
   - the red element enlarged to at least 3×3 px at 16.
   - Export these into the `.ico`, the `hicolor` 16–32 PNGs, and as the GNOME symbolic base.
9. **No text and no mnemonic "R".** Apple, Microsoft and GNOME all discourage typography, and the AI generator will otherwise invent pseudo-letters.
10. **Corners.** Use a slight rounding on sheet corners, about a 2 px radius at 48 (Fluent). No hairline strokes under about 1/48 of the canvas.

---

## 4. Six icon concepts

All dimensions refer to the 1024 canvas. "Plate" means the macOS full-bleed background; Windows and Linux use the same motif unplated.

### Concept 1: Riffle Fan (recommended)
- **Motif.** Three loose sheets of paper fanned from a common bottom-left corner, like a riffled stack.
- **Composition.**
  - The front sheet is upright and slightly rotated (−4°). It carries six horizontal ink rules in its upper two-thirds.
  - The two back sheets peek out to the right at +6° and +14°, in `#E4E0D6` and `#D6D1C4`.
  - The front sheet's top-right corner is folded down as a small **Press Red dog-ear**.
- **Colours.** Plate ink `#1A1917`; sheets `#F2F0EB`, `#E4E0D6` and `#D6D1C4`; rules `#1A1917`; dog-ear `#B5321F` with underside `#8E2414`. Dark appearance: plate `#161514`, dog-ear `#FF7B5E`.
- **Finish.** Matte, uncoated paper sheets as separate flat layers. On macOS, group 1 is the back sheets, group 2 the front sheet and rules, and group 3 the red corner. Specular is set to Individual, so each sheet catches its own edge light.
- **At 16 px.** A cream fan wedge on dark with a red corner pixel-block, and three lines.

### Concept 2: Folio
- **Motif.** A single upright tab page with a large folded corner.
- **Composition.**
  - The page is centred and occupies about 62% of the canvas height, with portrait ratio 1:1.3.
  - Six ink rules are grouped as one TAB system.
  - The bottom-right corner is folded over as a bold triangle in Press Red.
- **Colours.** Plate `#B5321F` (red) with the page `#F2F0EB`, rules `#1A1917` and fold `#8E2414`. Alternatively, an ink plate with a red fold.
- **Finish.** Flat paper. The fold is a separate glass layer for a subtle specular crease.
- **At 16 px.** A cream rectangle with a dark triangle corner on red. Extremely legible, but less unique (it is close to a generic "document" icon).

### Concept 3: Ribbon
- **Motif.** A closed songbook or binder seen front-on, with a red ribbon bookmark hanging out of the bottom.
- **Composition.**
  - An ink-black cover fills about 70% of the canvas.
  - A cream page-block edge shows on the right.
  - Six debossed (tone-on-tone) lines are pressed into the cover.
  - A Press Red ribbon with a V-notch tail hangs below the bottom edge, offset left of centre.
- **Colours.** Plate paper `#F2F0EB`; cover `#1A1917`; page edge `#E4E0D6`; deboss `#2A2825`; ribbon `#B5321F`.
- **Finish.** Cloth-bound cover with a faint linen texture (flattened for SVG). The ribbon is satin, with a single soft highlight.
- **At 16 px.** A black block with a red tail. Strong, but reads as "book or bookmarks app" more than "tabs".

### Concept 4: Liner Sleeve
- **Motif.** A record sleeve with a tab sheet sliding out of the top. "Liner notes" made literal.
- **Composition.**
  - A square ink-black sleeve occupies the lower 70%.
  - The sleeve has a circular thumb-cut in Press Red near its top edge, a nod to a vinyl label.
  - A cream sheet with six ink rules rises out of the sleeve's top edge by about 35% of its height, slightly tilted (+3°).
- **Colours.** Plate paper `#F2F0EB`; sleeve `#1A1917`; label/cut `#B5321F`; sheet `#F2F0EB`, rules `#1A1917`.
- **Finish.** Matte board sleeve and paper sheet. The red circle is glassy, the only glossy element.
- **At 16 px.** A black square with a cream tab on top and a red dot. Distinct, though it uses two metaphors.

### Concept 5: Page Turn
- **Motif.** The six TAB lines run across a cream page, and the page's lower-right corner curls up mid-turn.
- **Composition.**
  - A full page occupies about 78% of the canvas.
  - Six ink rules span the page.
  - The lower-right quarter lifts in a smooth curl, revealing a Press Red underside and a sliver of the next page.
  - The curl clips the ends of the lower rules, which "riffle" into the turn.
- **Colours.** Plate ink `#1A1917`; page `#F2F0EB`; curl underside `#B5321F` grading to `#8E2414`; next page `#E4E0D6`.
- **Finish.** Paper with a single soft curl gradient: the only gradient, on a curved surface, which suits GNOME's rule.
- **At 16 px.** A cream square with a red corner. Close to Folio; the curl is lost below 32 px.

### Concept 6: Press Block
- **Motif.** A letterpress printing block: a squat block whose top face carries six raised rails, freshly inked red, with its impression on paper. This nods to the app's *print* role and to editorial heritage.
- **Composition.**
  - A front-facing rectangular block in warm ink-brown sits at the bottom third, with a GNOME-style front profile.
  - Above it, a cream sheet shows the six printed rules in Press Red, slightly imperfect at the edges like a letterpress impression.
- **Colours.** Plate paper `#F2F0EB`; block `#1A1917` with front profile `#0F0E0D`; impression `#B5321F`; sheet `#FFFFFF` to `#F2F0EB`.
- **Finish.** Tactile: a slight ink-spread texture on the rules (vector-simplified for small sizes).
- **At 16 px.** A cream rectangle with red stripes over a dark bar. Distinctive, but the red stripes echo Soundslice, so use with care.

**Ranking.**

1. Riffle Fan: unique silhouette, name-literal, and the red corner is the 16 px hook.
2. Liner Sleeve: brand-literal ("Liner Notes"), very distinct.
3. Folio: safest at small sizes; use it as the basis of the 16–24 px hand-hinted variant of Riffle Fan.
4. Ribbon.
5. Page Turn.
6. Press Block.

---

## 5. Image-generation prompts

General settings: 1:1, 1024×1024 or larger, plain uniform background, a single object centred. Generate several seeds per concept. Choose by viewing at 32 px *before* viewing large.

**P1: Riffle Fan**
> A premium macOS-style app icon, square 1:1, centered on a plain flat light grey background. A rounded-square squircle tile in deep warm ink black (#1A1917) fills the frame. On it, three loose sheets of matte cream paper (#F2F0EB, #E4E0D6, #D6D1C4) fan out from a shared bottom-left corner like a riffled stack, each rotated a few degrees further to the right. The front sheet carries six crisp, evenly spaced horizontal black lines like a guitar tablature staff, with two or three small black dots on the lines. Its top-right corner is folded down as a small dog-ear in vivid heritage red (#B5321F) with a darker red underside. Front-facing view, flat layered shapes, soft specular edge highlights like Apple Liquid Glass, gentle depth between the sheets, generous margins, minimal and editorial, crisp vector-like edges, high-end product icon rendering.
> Negative: no text, no letters, no numbers, no logos, no musical notes or clefs, no guitar, no hands, no photo-realism, no busy textures, no drop shadow outside the tile, no perspective tilt, no extra objects.

**P2: Folio**
> A refined app icon, square 1:1, centered on a plain flat off-white background. A rounded-square squircle tile in heritage press red (#B5321F) fills the frame. In its centre stands a single upright portrait sheet of cream paper (#F2F0EB) with six thin, evenly spaced black horizontal lines grouped across its upper half, like guitar tablature. The bottom-right corner of the sheet is folded over as a clean triangle showing a darker red-brown underside (#8E2414). Straight-on front view, flat matte paper, very subtle glass-like specular highlight along the tile edge, minimalist Swiss editorial style, crisp geometric edges, generous padding.
> Negative: no text, no letters or numbers, no music notes, no treble clef, no instruments, no gradients except subtle edge light, no clutter, no 3D tilt, no background scenery.

**P3: Ribbon**
> A minimalist desktop app icon, square 1:1, centered on a plain flat warm grey background. A rounded-square squircle tile in warm paper cream (#F2F0EB). On it, a closed cloth-bound songbook seen straight-on: an ink-black cover (#1A1917) with six subtle tone-on-tone debossed horizontal lines pressed into it, and a thin stack of cream page edges visible along the right side. A satin ribbon bookmark in heritage red (#B5321F) with a V-notched tail hangs out below the book's bottom edge, slightly left of centre. Fine linen texture on the cover, single soft highlight on the ribbon, calm, premium, editorial, clean silhouette, soft Liquid Glass style edge highlights.
> Negative: no text, no title, no letters, no numbers, no musical notes, no guitar, no open pages, no perspective, no reflections on a table, no props, no harsh shadows.

**P4: Liner Sleeve**
> A premium app icon, square 1:1, centered on a plain flat light background. A rounded-square squircle tile in warm cream paper (#F2F0EB). Inside it, a square ink-black record sleeve (#1A1917) occupies the lower two-thirds. A sheet of cream paper with six evenly spaced thin black horizontal lines, like guitar tablature, slides up out of the top of the sleeve, tilted very slightly. A circular thumb-notch cut into the top edge of the sleeve reveals a glossy heritage-red disc (#B5321F), like a vinyl record label. Straight-on view, flat layered matte shapes, one glossy red element, refined museum-shop editorial aesthetic, crisp edges, balanced margins, subtle glass edge highlight.
> Negative: no text, no record grooves detail, no letters, no numbers, no album art, no people, no music notes, no guitar, no 3D angle, no background objects.

**P5: Page Turn**
> A clean app icon, square 1:1, centered on a plain flat neutral background. A rounded-square squircle tile in deep ink black (#1A1917). On it, a large sheet of matte cream paper (#F2F0EB) printed with six evenly spaced crisp black horizontal lines like a guitar tablature staff. Its lower-right corner curls up and back in a smooth page-turn, revealing a heritage red underside (#B5321F to #8E2414) and a sliver of a second paler sheet (#E4E0D6) beneath. The lower lines bend gracefully into the curl. Front-facing, minimal, editorial, smooth single gradient on the curl only, soft Liquid Glass edge highlight, crisp vector-like shapes, generous margins.
> Negative: no text, no letters or numbers, no notes or clefs, no hands, no book spine, no photographic paper texture, no perspective, no extra objects, no glow.

**P6: Press Block**
> A tactile app icon, square 1:1, centered on a plain flat off-white background. A rounded-square squircle tile in warm paper cream (#F2F0EB). Front-facing: a sheet of bright paper shows six evenly spaced horizontal lines freshly printed in heritage red ink (#B5321F), with slightly soft letterpress ink edges. Below the sheet sits a squat letterpress printing block in ink black (#1A1917) with a darker front face (#0F0E0D), its top edge lightly inked red. Simple geometric forms, matte materials, warm editorial print-shop mood, crisp silhouette, balanced composition with generous margins, subtle glass edge light on the tile.
> Negative: no text, no metal type letters, no numbers, no machinery, no hands, no musical notes, no guitar, no clutter, no strong perspective, no dramatic shadows.

### Flat/vector prompts (for SVG tracing, Windows/Linux small sizes, and symbolic)

**V1: Riffle Fan, flat unplated**
> Flat vector app icon, square 1:1, centered on a pure white background, no plate or tile behind it. Three cream paper sheets (#F2F0EB, #E4E0D6, #D6D1C4), each outlined with a uniform medium-weight dark ink stroke (#1A1917), fan out from a shared bottom-left corner, slightly rotated. The front sheet shows three bold, evenly spaced horizontal ink lines. Its top-right corner is a solid red triangular dog-ear (#B5321F). Solid flat fills only, no gradients, no shadows, geometric shapes on a 48-unit grid with softly rounded corners, high contrast, simple enough to read at 16 pixels, clean edges suitable for SVG tracing.
> Negative: no text, no letters, no numbers, no gradients, no textures, no shading, no 3D, no glow, no background shape, no thin hairlines, no extra decoration.

**V2: Symbolic monochrome (GNOME `-symbolic` and the Windows 16 px base)**
> Monochrome symbolic icon, square 1:1, solid black shapes on a pure white background. Two overlapping portrait paper sheets, the back one offset up and to the right and rotated slightly, drawn as solid black silhouettes separated by a white gap. The front sheet has three horizontal white cut-out lines and a white triangular folded top-right corner. Bold pixel-friendly geometry on a 16-unit grid, uniform 1-unit line weights, no curves smaller than 1 unit, centred with even padding, like a GNOME or Fluent system glyph.
> Negative: no text, no letters, no numbers, no colour, no grey tones, no gradients, no shading, no outlines thinner than one unit, no perspective, no decorative details.

---

## 6. Production notes

- **Splitting the generation into layers.** After choosing an AI image, redraw it in vector (Figma or Illustrator) on Apple's 1024 template and on the 48-grid. Don't ship traced raster art: Liquid Glass needs clean SVG layers with no feathered edges. Export per group: `background` (solid colour, set in Icon Composer), `sheets-back`, `sheet-front+rules` and `accent-red`.
- **Mono appearance.** In Mono, the system desaturates. Set the red dog-ear to "white with 100% opacity" for Mono so the 16 px hook survives as a bright corner.
- **Small-size pass.** Hand-draw 16/20/24/32 from V2 or V1, then preview with App Icon Preview (Linux), an `.ico` viewer at 100/125/150% DPI (Windows) and Icon Composer's size menu (macOS).
- **Verify on CI.**
  - Run `actool` and inspect the `Assets.car` output with `assetutil --info`.
  - Check that `iconutil` produces all 10 entries.
  - Check that the `.ico` contains each frame.
  - Run `desktop-file-validate` and `appstreamcli validate`.

## Sources

- Apple HIG, App icons (change log to 28 Oct 2026): https://developer.apple.com/design/human-interface-guidelines/app-icons
- Apple, Creating your app icon using Icon Composer: https://developer.apple.com/documentation/xcode/creating-your-app-icon-using-icon-composer
- Apple, Icon Composer: https://developer.apple.com/icon-composer/
- WWDC26 session 8012 (icons): https://developer.apple.com/videos/play/wwdc2026/8012/
- Michael Tsai, Liquid Glass 27 icons: https://mjtsai.com/blog/2026/06/09/liquid-glass-27-icons/
- MacStories, macOS 27 icon refinements: https://www.macstories.net/linked/wwdc-2026-macos-27-icon-refinements/
- Rogue Amoeba, Free the Icons (Jun 2026): https://weblog.rogueamoeba.com/2026/06/26/free-the-icons/
- 9to5Mac, macOS 26 icon changes: https://9to5mac.com/2025/08/07/macos-26-icon-changes/
- Apple Developer Forums, squircle icons on macOS 26: https://developer.apple.com/forums/thread/797971
- CodexBar icon build notes (actool, `AppIcon.icon` naming): https://tangled.org/alice.mosphere.at/CodexBar/raw/main/docs/icon.md
- electron-builder issue #9254 (`CFBundleIconName`): https://github.com/electron-userland/electron-builder/issues/9254
- tauri-bundler macOS icon.rs: https://docs.rs/crate/tauri-bundler/2.9.2/source/src/bundle/macos/icon.rs
- Apple archive, IconSet type (iconutil sizes): https://developer.apple.com/library/archive/documentation/Xcode/Reference/xcode_ref-Asset_Catalog_Format/IconSetType.html
- Microsoft, App icon design: https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-design
- Microsoft, App icon construction: https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction
- freedesktop Icon Theme Specification: https://specifications.freedesktop.org/icon-theme/latest/
- GNOME HIG, App icons: https://developer.gnome.org/hig/guidelines/app-icons.html
- GNOME HIG, UI icons (symbolic): https://developer.gnome.org/hig/guidelines/ui-icons.html
- Flathub requirements: https://docs.flathub.org/docs/for-app-authors/requirements
- Flathub quality guidelines: https://docs.flathub.org/docs/for-app-authors/metainfo-guidelines/quality-guidelines
- KDE HIG icons: https://develop.kde.org/hig/icons
- Competitor icons: App Store listings linked in §2 (artwork viewed 2026-12-18); Soundslice site assets.
