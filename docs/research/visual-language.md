# Visual language research: a library for scanned guitar tabs

Research date: 2026-12-18. Scope: the look and feel of a cross-platform desktop app (Rust + gpui) for browsing and reading scanned black-and-white guitar magazine tab pages.

**How reliable the sources are.** Few music brands publish their design tokens. Where a value comes from an official source (a newsroom, an agency's own case study, a vendor's CSS), it is marked **[official]**. Values from community reconstructions (shadcn.io / awesome-design-md "DESIGN.md" files, Made Good Designs "brand guidelines", Mobbin) are marked **[reconstructed]**. Treat those as close approximations, not brand specs. Made Good Designs says outright that its colours and type are its own unofficial reading, so none of its values are used here.

All contrast ratios below were computed with the WCAG 2.x relative-luminance formula, using a script in the session scratchpad.

---

## 1. Music players

### Spotify (Encore design system, Spotify Mix typeface)
- **Structure [official]:** Encore is a shared foundation (tokens for colour and type styles) plus local systems: Encore Web and Encore Consumer Mobile. A cross-platform layer was added around 2022 as a "first line of defense" for parity. Buttons follow one hierarchy: primary, secondary, tertiary. Focus states are specific to each platform. https://www.designsystems.com/how-spotifys-design-system-goes-beyond-platforms/
- **Type [official]:** Spotify Mix replaced Circular in May 2024. It is a variable sans by Dinamo, and its sharp angles and smooth curves are meant to echo sound waves. It is proprietary. https://newsroom.spotify.com/2024-05-22/introducing-spotify-mix-our-new-and-exclusive-font/
- **Palette [reconstructed]:** base `#121212`, surface `#181818`, mid `#1F1F1F`, elevated `#252525`. Text is `#FFFFFF`, muted `#B3B3B3`, borders `#4D4D4D` / `#7C7C7C`. The only accent is green `#1ED760`, used for play, active state and primary CTA. Semantic colours: red `#F3727F`, orange `#FFA42B`, blue `#539DF5`. https://raw.githubusercontent.com/VoltAgent/awesome-design-md/664b3e78fd1a298ba11973822da988483256d4b4/design-md/spotify/DESIGN.md
  - Contrast: `#B3B3B3` on `#121212` = 8.93:1, `#1ED760` on `#121212` = 9.76:1.
- **Type scale [reconstructed]:** 24/700 section, 18/600 feature, 16 body, 14 nav and buttons, 12 small, 10.5 badge. Weights are almost binary (700 and 400).
- **Spacing and radius [reconstructed]:** 8 px base. Radii are 4 (inputs), 6 (album art and cards), 8 (sections and dialogs), and pill/full for primary buttons and play.
- **Elevation [reconstructed]:** tone steps first. Shadows appear only on menus and dialogs: `0 8px 8px rgba(0,0,0,.3)` and `0 8px 24px rgba(0,0,0,.5)`.
- **Shell [official, 2023 desktop]:** Your Library sits on the left and Now Playing on the right. Both are resizable and collapse to a rail. https://www.macrumors.com/2023/06/21/spotify-desktop-app-redesigned
- **Reusable decisions:**
  - Three-pane shell with resizable side panes.
  - Near-black that is not pure black.
  - One saturated accent, used only for action and state.
  - Dense content, with the dark background providing visual rest.
  - Weight contrast instead of many sizes.

### Tidal
- **Palette [reconstructed]:** pure black `#000000` canvas, `#141414` surface, `#2A2A2A` hairline, `#FFFFFF` ink, `#A0A0A0` muted (8.03:1 on black). There is no chromatic brand accent: all colour comes from the artwork. https://www.shadcn.io/design/tidal/raw
- **Type [reconstructed]:** Tidal Sans (proprietary). The suggested open substitute is Inter.
  - Scale: 56/60, 32/36, 20/24, 16/24, 14/20.
  - Uppercase kickers at 12/16 with 1.75 px tracking.
  - Weight 500 is used heavily.
- **Shape and depth [reconstructed]:** 0 px radius on buttons and cover tiles, 2 px on inputs, no 8 to 16 px tier. No drop shadows: depth comes from a tone lift plus hairlines. Tiles have no hover lift.
- **Reusable decisions:**
  - Let the content supply the colour.
  - Square-cornered "object" tiles.
  - Hairline borders instead of shadows.
  - Tracked uppercase kickers for section labels.
  - **Caution:** pure black next to white paper gives maximum glare (21:1). See section 5.

### Apple Music / macOS HIG
- **Shell [official HIG]:**
  - A sidebar lists top-level areas and collections. Keep it to at most about two levels, and use disclosure for long lists.
  - Keep the current selection highlighted in every pane that leads to the detail view.
  - Split views default to about 1/3 + 2/3.
  - On Mac, a deep hierarchy may need a back button, so flatten it using the extra screen space.
  - https://developer.apple.com/design/human-interface-guidelines/sidebars , https://developer.apple.com/design/human-interface-guidelines/split-views
- **Accent [official CSS, now historic]:** Apple Music web buttons used `#FA243C`. It fails AA for small text on white (3.9:1), so it was only usable as a fill or for large text. https://www.apple.com/v/apple-music/o/built/styles/overview.built.css
- **Recent change [official, Oct 2026]:** Apple Music rebranded to a **black-and-white logo and app icon**, dropped the red scheme, and introduced a new typeface. Colour now arrives only through sound-reactive animation. It ships with macOS/iOS 27.2. https://macrumors.com/2026/10/21/apple-music-website-rebranded/
  - **Takeaway:** the newest move in the category is a monochrome brand with colour carried by the content. This supports a restrained chrome for a monochrome-content app.

### Qobuz
- **[official press]** The redesigned player adapts its appearance to the current artwork. A single credits view gathers credits, reviews, bios, **digital booklets** (full-screen on iPad) and file specs. Qobuz Magazine features are reachable from the player. https://community.qobuz.com/press-en/qobuz-unveils-a-new-player-and-real-time-lyrics
- **Reusable:** a contextual "liner notes / booklet" panel beside the item, and editorial content one click from the object. This maps directly to "page + its metadata + magazine issue context".

### Deezer (Koto, 2023)
- **[official / award entries]** The system derives from a "beating heart" logo whose rhythm drives patterns, container shapes, UI and **iconography**. The vertical oval is used as a UI element and in icons. Deezer Sans is a variable family by NaN (Luke Prowse), with condensed cuts for long-form text and extended cuts for short messages. The palette is lead purple on night black.
  - https://www.designweek.co.uk/issues/06-november-10-november-2023/koto-deezer-identity/
  - https://www.creativeboom.com/news/kotos-refreshed-identity-for-music-platform-deezer-is-built-on-a-beating-heart/
  - https://www.dandad.org/work/d-ad-awards-archive/deezer
- **Reusable:**
  - Derive icon geometry from one brand motif. For us that could be the tab staff's six lines or a fret position marker.
  - Use width variants of a single family for long-form versus short labels.

### SoundCloud and Bandcamp
- **SoundCloud [reconstructed]:** International Orange `#FF5500` on light grey `#F2F2F2`. The orange is only 3.21:1 on white, so it is limited to fills and icons. Primary CTAs are reported as black-on-white, with orange kept as a small signal. https://www.shadcn.io/design/soundcloud/raw
- **Bandcamp [reconstructed]:** Helvetica Neue / Arial with no display face. Light, dense, structured, with a single link blue. https://www.shadcn.io/design/bandcamp/raw
- **Reusable:**
  - A strong accent is fine if it is rationed to small signals.
  - A no-nonsense neo-grotesk UI ages well.

### Roon and Plexamp
- **Roon [reviews]:** a metadata-first, magazine-like presentation (album reviews, bios, credits, high-res art). "Focus" provides faceted filtering over a large library. Reviewers praise the clean 1.8 design. Some users find the design language inconsistent.
  - https://stereonet.com/reviews/roon-1.8-review
  - https://www.techhive.com/article/3608268/roon-review.html
- **Plexamp [Plex forums]:** users repeatedly complain that desktop art is too small, because the mobile layout was reused on desktop. Plex developers note that blurred-art backgrounds are hard to get right, since covers contain text and borders.
  - https://forums.plex.tv/t/plexamp-desktop-user-interface/784087
  - https://forums.plex.tv/t/album-art-cover/852573
- **Reusable:**
  - Faceted filtering ("Focus") over artist, magazine, issue, year, tuning and difficulty.
  - **Do not** port a mobile layout to desktop.
  - **Do not** blur scanned pages into backgrounds: they are text-heavy and the blur reads as mud.

---

## 2. Music magazine editorial design

**Coverage gap.** None of the Future plc guitar titles (Guitar Techniques, Guitarist, Total Guitar, Guitar World, Bass Player) or Premier Guitar has publicly documented type or grid specs. Trade press confirms redesigns ("cleaner layout", larger format), but no typefaces are documented. Total Guitar printed its last issue in November 2024, and Future moved the online presence of its guitar titles to guitarworld.com.
- https://inpublishing.co.uk/articles/total-guitar-redesign-brings-new-look-and-content-3854
- https://guitarworld.com/news/guitar-world-is-the-new-home-of-total-guitar-guitarist-guitar-techniques-and-bass-player

### Tab presentation convention (Total Guitar tab guide)
- Tab sits **under** standard notation, which carries the key and time signatures.
- Six lines represent the strings, with the low string at the bottom. Numbers are frets, and `0` is an open string.
- Each example carries a **timestamp** in the original track and a **tempo in BPM**.
- https://pocketmags.com/total-guitar-magazine/september-2023/articles/tab-guide
- **Implication:** our content is dense, fine-lined and high-frequency. The chrome must never compete with it: no textures, no accent tints over pages, and no rounded crops that clip staff ends. Metadata worth surfacing: song, artist, magazine, issue, page, tempo, and timestamp references.

### Rolling Stone (2024 print redesign)
- **[official, Print Mag]** Headlines use Rolling Stone Slab (Tim Ripper, Commercial Type), a condensed 19th-century English slab with subtly rounded serifs. Body and deck type is by Julien Priez, based on Feature Flat/Deck, with swashes on artist names. The team chose a grittier paper stock and explicitly avoided nostalgia.
- Team: Joe Hutchinson (CD) with Food (Richard Turley), c-ll-ct-v-ly and Commercial Type. Won an SPD gold medal (Entertainment/Sports, SPD 58).
- https://www.printmag.com/type-tuesday/commercial-type-samples-custom-and-off-the-shelf-for-the-best-rolling-stone-redesign-yet/
- https://www.spd.org/s/SPD-58-Winners-Press-Release.pdf
- **Open alternatives:** Zilla Slab (OFL), or Roboto Slab Condensed-style slabs, for a "headline slab" voice.
- **Reusable:** evoke the heritage without pastiche. A condensed display face plus a humane text face.

### The Wire (2023 redesign, Guillaume Chuard / Studio Ard)
- **[official coverage]** Set in a customised **Unica77** (Lineto). The format returned to A4.
- The grid is **two columns, switching to three for reviews and four for recommendations**. Pictures are large, and the masthead is just the name.
- https://stackmagazines.com/music/music-magazines-redesign/
- The earlier Non-Format era used a neutral modernist grid with expressive, per-feature headline treatments, sized on the grid first and decorated second. https://eyeondesign.aiga.org/the-first-thing-i-ever-designed-jon-forass-of-non-formats-modernist-grid-for-the-wire/
- **Reusable:**
  - A neutral Swiss grotesk grid.
  - Column count changes with content type, which maps to responsive thumbnail grids versus list views.
  - Expression is reserved for headers only.
- **Open alternatives to Unica77:** Inter, Instrument Sans, or Hanken Grotesk.

### Mojo, Uncut, Kerrang!, Classic Rock
- No documented typefaces were found in primary sources.
  - Mojo's masthead is described as heavy all-caps serif capitals.
  - A Fonts In Use commenter suggests Uncut uses a condensed sans ("Heroic"), but this is unverified.
  - Kerrang! fully redesigned in 2018, and in 2022 moved to stand-alone print issues with illustration-led covers (Daniella Batsheva).
- https://fontsinuse.com/uses/4821/uncut-magazine-october-2013-issue
- https://www.creativeboom.com/news/daniella-batsheva-kerrang/
- **Common thread across rock monthlies:** condensed capitals for headlines, black/white plus one hot spot colour (red or yellow), and photography doing the emotional work. For us, the "photography" is the scanned page itself.

### Other relevant editorial benchmarks
- Pentagram / Commercial Type, MIT Technology Review (2018): a reference for a restrained, type-led editorial system. https://pentagram.com/work/mit-technology-review/story

---

## 3. Music museums and exhibit design

### Rock & Roll Hall of Fame (Base Design, 2022)
- **[official, Base]** A custom typeface whose letterforms **react to audio cues**. Visuals blend an "Acid House" palette with archival imagery. The brief was to reach younger audiences and cover all genres, with a tone that stays cool without chasing trends. The work won ADC 2024 (display typeface) and TDC 2024 (motion).
  - https://www.basedesign.com/work/rock-and-roll-hall-of-fame
  - https://www.oneclub.org/awards/tdcawards/-award/53631/rock-roll-hall-of-fame-rebrand-viz-id-motion/
- brand.rockhall.com timed out when fetched, so no hex values were retrieved.
- **Reusable:** motion is the place for "music energy". Static chrome stays neutral, and expressive motion is reserved for a few moments (an empty state, the app icon, a splash).

### Country Music Hall of Fame (Ralph Appelbaum Associates)
- **[official, RAA]** Organised around "home, hearth, family, and storytelling". Costumes, instruments and **musical scores** are shown in tableaus, layered with photos, recordings, archival video and touchscreen interactives. These give visitors several entry points into one object. https://raai.com/project/country-music-hall-of-fame-and-museum/
- **Reusable:** "several entry points into one object". A tab page can be reached by artist, song, magazine issue, technique or tuning.

### Studio Bell / National Music Centre (Modulex wayfinding)
- **[official, Modulex]** Branding, donor recognition and wayfinding were delivered as a single design-build package. Bold signage guides visitors to the nine towers. Interior signs are deliberately plain, a "counterpoint" to the expressive curved architecture. https://modulex.com/project/studio-bell/
- **Reusable:** when the content or space is expressive, keep wayfinding quiet, consistent and modular. Our "architecture" is the dense scanned page, so the chrome is the signage.

### Abbey Road Studios (Form, 2015; later That Thing)
- **[official coverage]** A chevron mark pointing north-west (the studio's location). Patrick Thomas made zebra-crossing stripe graphics in a new red sub-brand colour. The parent/sub-brand hierarchy was clarified.
  - https://www.designweek.co.uk/issues/16-22-march-2015/new-abbey-road-identity-takes-inspiration-from-beatles-record-sleeve/
  - https://www.creativeboom.com/graphic-design/a-new-identity-for-abbey-road-studios-heralds-a-new-era-for-the-world-famous-icon/
- **Reusable:**
  - One iconic, place-derived motif. For us that could be the six-line staff.
  - A heritage red used sparingly.

### Museum object labels (the "tombstone" convention)
- Minimum fields: creator, title, date, materials/medium, often location. Then dimensions and a credit line last (Getty CDWA). Order varies by institution.
  - https://en.wikipedia.org/wiki/Museum_label
  - https://www.getty.edu/research/institute/standards/cdwa/26current.html
  - https://akronartmuseum.org/media/whats-in-a-label/
- **Direct mapping for our details panel and grid captions:**
  - **Song title** (title, primary weight)
  - **Artist** (creator)
  - **Magazine, issue, date, page** (provenance and date)
  - **Tuning · key · tempo · difficulty** (medium/technique line, small caps or mono)
  - **File path / source archive** (credit or accession line, muted, last)

### Philharmonie de Paris, Musée de la musique, MIM Phoenix, MoPOP, Grammy Museum, Ryman, Fender Museum
- No primary-source graphic or wayfinding specs were found. Findings that are known:
  - The Philharmonie has a sonic identity by Sixième Son. https://www.sixiemeson.com/?p=1020
  - At MIM, each exhibit pairs the object with a monitor showing it played in cultural context.
  - The EMP to MoPOP rename (2016) was made for clarity: say what you are.
  - These are flagged for round 2.

---

## 4. Agencies' music work (concrete decisions)

| Agency | Client | Concrete decisions | Source |
|---|---|---|---|
| Pentagram | Warner Music Group | Custom faces with Displaay: WMG Dazzed trims tails at 67°, Dazzed 67 (all-caps, promo only) cuts letter sides at 67°. The 67° angle of the Saul Bass W becomes a layout-slicing device across web, social and comms. The blue was darkened, with bright music hues added. Text and image are split by the diagonal, with rhythmic animation. | https://pentagram.com/work/warner-music-group/story |
| Pentagram | Cleveland Orchestra | Restrained, elegant typography (GT Ultra) nodding to the repertoire and hall architecture. | https://pentagram.com/work/the-cleveland-orchestra |
| Pentagram | St. Louis Symphony | A ribbon form that ranges from monogram to instrument illustrations. Custom wordmark face (Frequency Serif). | https://www.pentagram.com/work/st-louis-symphony-orchestra |
| Koto | Deezer | Beat-derived icons and containers. Variable family with width cuts. Purple on night black. | (see section 1) |
| Base Design | Rock Hall | Audio-reactive type. Motion carries the energy. | (see section 3) |
| Form | Abbey Road | Place-derived chevron. Stripe graphics in a heritage red. | (see section 3) |
| Instrument (agency) | Own brand | Released **Instrument Sans** (variable, OFL 1.1, on Google Fonts). The companion Instrument Serif is also OFL. Both are directly bundleable. | https://github.com/Instrument/instrument-sans |
| Tantacrul (Martin Keary) | MuseScore 4 | Music-software critique: icons need one grid and consistent fill. Don't overload one hue (blue) with several meanings. Pressed buttons must keep contrast (blue-on-dark-grey failed). Always show relevant properties instead of hiding them behind selection type. Closing panes must never risk data loss. | https://musescore.org/en/handbook/developers-handbook/ux-design/design-reviews-and-responses/tantacrul-music-software |

Collins, ustwo, Work & Co, Ueno, Metalab and Fantasy: no published music-brand case studies with concrete decisions surfaced in this round. Flagged for round 2.

---

## 5. Constraint that drives everything: framing white, monochrome paper

- **Pure black surround plus white page gives 21:1** simultaneous contrast. That causes glare and halation on fine tab lines.
  - Material's dark-theme rationale (`#121212` rather than black) applies here: https://m2.material.io/design/color/dark-theme
- **A light surround plus white page gives only about 1.3–1.5:1.** The page edge disappears, so the page needs a 1 px edge and a soft cast shadow to read as a physical sheet.
- **Neutral mid-grey surround (photo-editor practice).** Around `#777777`, the 18% grey that photo editors use, gives 4.5:1: the page is clearly an object without glare. Offer it as a reader preset ("Studio grey").
- **The surround must be strictly neutral** (chroma near 0) in the reader. Tinted surrounds shift how the paper white is perceived through simultaneous contrast. Warmth, if any, belongs only to the library chrome.
- **The accent never overlaps page pixels.** Selection on thumbnails is a 2 px outline offset 2 px outside the paper, not a tint.
- **Paper shape:** keep the real aspect ratio (A4 ≈ 1:1.414, US magazine ≈ 1:1.29). Use a 0–2 px radius and never crop to squares. Magazine covers or first pages can act as "album art" for issues.
- **Optional reader modes:**
  - "Dim paper": multiply the page to about `#EDEAE3` at night.
  - "Invert": white ink on `#121212`, for night practice.
  - Both are user toggles. Never the default.

---

## 6. Three candidate directions

Shared across all three:
- **Shell:** Apple HIG / Spotify-style three panes.
  - Sidebar (240–280 px, resizable, collapses to a 64–72 px rail; max two levels).
  - Content area (grid/list).
  - Contextual details/preview panel (320–360 px, toggleable).
  - A top bar with Back/Forward and a breadcrumb.
- **Grid:** 4 px base, 8 px rhythm. Row height 32 (compact) or 40 (comfortable). Thumbnail grid uses a 160–220 px minimum column with 16/24 px gutters. Columns change by view type, as at The Wire.
- **Motion:** 120–200 ms ease-out (`cubic-bezier(0.2,0,0,1)`), with no bounce.
  - Thumbnail to reader uses a shared-element zoom of about 240 ms.
  - Page turns use a 160 ms slide/crossfade.
  - Respect reduced-motion (instant swaps).
  - At most one expressive motion moment, for example a "strummed" six-line staff in the empty or loading state (Rock Hall lesson).
- **Icons:** one family on one grid, single stroke weight (1.5 px at 20 px). Inactive is outline and active is filled (Spotify pattern), which requires a set with paired regular/fill weights. Colour is never the only state signal (Tantacrul lesson).
- **Non-text contrast:** focus rings and control borders need at least 3:1 (WCAG 1.4.11). Hairline dividers (about 1.4:1) are decorative only and never the sole boundary of an interactive control.

### Direction A: "Liner Notes" (editorial / museum label)
- **Mood:** a well-kept archive or a magazine back issue. Warm paper chrome, ink-black type, one heritage red. Calm, literate, tactile. Draws on Rolling Stone 2024, The Wire, Abbey Road and museum tombstone labels.
- **Light palette:**
  - canvas `#F2F0EB`, sidebar `#E9E6DF`, reader surround `#D9D5CC`
  - text `#1A1917` (15.4:1), text-2 `#5C5851` (6.2:1)
  - hairline `#CFC9BE` (decorative), control border `#8A857B` (3.22:1 ✓)
  - accent "Press Red" `#B5321F`: 5.36:1 on canvas, 4.90 on sidebar, so it is AA as text. White on accent is 6.10:1.
- **Dark palette:**
  - canvas `#161514`, sidebar `#1D1C1A`, reader surround `#0F0E0D`
  - text `#F2EFE8` (15.9:1), text-2 `#A8A298` (7.2:1)
  - control border `#6E6961` (3.35:1 ✓)
  - accent `#FF7B5E` (7.16:1), on-accent `#1A0B07` (7.53:1)
  - Note: white page vs `#0F0E0D` is 19.3:1, so default the dark reader to "Studio grey" instead.
- **Type (all OFL):**
  - Display/titles: **Newsreader** (Production Type; optical sizes) or **Instrument Serif** (single weight plus italic, condensed display).
  - UI/body: **Instrument Sans**.
  - Numbers/metadata (page, BPM, tuning): **IBM Plex Mono** or tabular figures.
  - Kickers: uppercase 11–12 px, +0.12em tracking (Tidal-style).
- **Surfaces:** flat tone steps with hairlines (Tidal). Shadows only on menus and popovers and under the paper page. Radii are 2 px for paper, 6 px for controls, 10 px for floating panels.
- **Accent usage:** selection indicator bar, primary button, focus ring, "favourite" mark. Under 5% of pixels.
- **Risk:** warm chrome next to cool-white scans can make the scans look blue. Mitigate with a neutral reader surround.

### Direction B: "Backline" (music-player dark-first)
- **Mood:** a stage at soundcheck. Near-black chrome, white type, one amber "pilot light" accent like the jewel lamp on a tube amp. Familiar to Spotify and Tidal users. Dense and fast.
- **Dark palette (default):**
  - canvas `#0F1011`, sidebar `#16181A`, raised `#1F2225`, hairline `#2A2E33`
  - text `#F4F4F2` (17.3:1), text-2 `#9DA2A8` (7.4:1)
  - control border `#6B7076` (3.81:1 ✓)
  - accent "Pilot Amber" `#F2A93B` (9.54:1), on-accent `#1A1206` (9.28:1)
- **Light palette:**
  - canvas `#FAFAF9`, sidebar `#F0F0EE`, hairline `#DADAD6`
  - text `#111213` (18.0:1), text-2 `#5A5E65` (6.2:1)
  - control border `#8C9096` (3.07:1 ✓)
  - accent for text/icons `#8F5300` (5.90:1). The `#F2A93B` fill may only carry dark text: white on it is 2.0:1 ✗.
- **Type (OFL):**
  - **Inter** throughout: tabular figures, large x-height, Spotify-like 700/400 weight contrast. Sizes 24/18/14/12.
  - Optional **Archivo** (width axis) Semi-Condensed for section headers, giving the "concert bill" and condensed rock-monthly flavour.
- **Surfaces:** tone-step elevation. Shadows only on overlays: `0 8px 24px rgba(0,0,0,.5)`.
- **Risk:** it is generic and "yet another Spotify clone", and the reader surround must be lifted off black (see section 5).

### Direction C: "Vitrine" (gallery / archive)
- **Mood:** a museum print room. Cool neutral grey walls that let paper be the exhibit, with Swiss grotesk labels and an archival blue. Precise, quiet, scholarly. Draws on The Wire's Unica77 grid, Studio Bell's quiet wayfinding, and photo-editor neutral grey.
- **Dark palette:**
  - canvas `#232426`, sidebar `#2A2B2E`, reader surround `#3A3B3E` (white page 11.2:1)
  - text `#EDEEF0` (13.4:1), text-2 `#B2B6BD` (7.6:1)
  - control border `#80848B` (4.14:1 ✓)
  - accent "Archive Blue" `#93AAFF` (7.0:1), on-accent `#0B1330` (8.2:1)
- **Light palette:**
  - canvas `#E6E7E9`, sidebar `#DCDDE0`, reader surround `#C4C6CA` (white page 1.71:1, so it needs an edge and shadow)
  - text `#121314` (15.0:1), text-2 `#494D54` (6.9:1)
  - control border `#7D8188` (3.16:1 ✓)
  - accent `#2A4FD6` (5.32:1), white on accent 6.59:1
- **Type (OFL):**
  - **Archivo** for UI and display (grotesk, width axis 62–125 for condensed headers).
  - **Source Serif 4** for long notes and descriptions.
  - **IBM Plex Mono** for accession-style IDs (issue/page codes).
- **Surfaces:** completely flat. 1 px borders, 0 px radius on paper, 4 px on controls. The only shadow is under the paper.
- **Risk:** it can feel cold or clinical, and blue is a weak "music" signal.

### Recommendation
Adopt **A, "Liner Notes", as the brand and typographic voice**, built on **B's shell mechanics** and with **C's reader surround logic**:

1. **Library chrome uses the Liner Notes palette** in both themes and follows the OS theme. Warmth and the Press Red accent give the app an identity that is neither Spotify-green nor generic grey. The editorial serif for titles plus Instrument Sans for UI echoes guitar magazines without pastiche, which is the Rolling Stone 2024 lesson.
2. **The reader uses strictly neutral surrounds with three presets:**
   - Ink `#141414`
   - Studio grey `#3A3B3E` (dark default)
   - Paper `#D6D6D6` (light default)
   - Paper gets a 1 px `rgba(0,0,0,.18)` edge and a `0 2px 12px rgba(0,0,0,.25)` shadow.
3. **Metadata follows the museum tombstone order** in the details panel and in grid captions.
4. **Restraint and motion:** one accent, outline/fill icons, tone-step elevation, and one expressive motion motif (the six-line staff), the Rock Hall lesson.

This is distinctive (nobody in the player space owns "editorial warm"), it serves monochrome content, and it passes AA as specified.

---

## 7. Open questions for round 2

1. **Fonts in gpui:** does gpui load **variable** fonts and named axes reliably on all three OSes? Zed ships static families. If not, bundle static instances (Regular/Medium/Semibold plus Italic) of Instrument Sans, Newsreader and Plex Mono, and check the total binary size.
2. **Tabular figures:** do Instrument Sans and Newsreader expose `tnum`, and can gpui enable OpenType features? If not, use Plex Mono for numbers.
3. **Platform chrome:** should the title bar follow each OS (macOS traffic lights inset into the sidebar, Windows caption buttons, Linux CSD/SSD) or stay unified? Check what Zed does with gpui.
4. **Scan whiteness:** sample the user's attachments for paper-white and yellowing. Do they need auto-levels or "paper normalisation" before display?
5. **Icon set:** pick a library with paired outline/fill weights, a 24 px grid and a permissive licence (Phosphor MIT; Tabler MIT has partial filled variants; Lucide ISC has no fills). Confirm SVG rendering in gpui.
6. **Accent colours:** user-test Press Red versus Pilot Amber, and check both for red/green colour-blind confusion with any "favourite" or "error" semantics.
7. **Fill the remaining gaps from primary sources:**
   - Guitar-magazine primary specs: interview or masthead credits for the Guitar Techniques / Guitarist art editors, Premier Guitar's 2020s redesign, and the Classic Rock / Metal Hammer grids.
   - Museum graphics with real specs: Musée de la musique (Philharmonie) labels, MIM Phoenix labels, Fender Museum, MoPOP exhibits, Grammy Museum LA (Gensler?).
   - Agency case studies not yet found: Collins (Spotify Wrapped?), Work & Co, ustwo, Instrument, Metalab, Fantasy, Ueno.
8. **The 2026 Apple Music monochrome rebrand:** once macOS 27.2 ships, check whether the in-app chrome changed (accent removed?). That would be strong current evidence for a near-monochrome chrome.
9. **Density:** is the default thumbnail size per page or per issue? Should issues stack pages like an album (cover first)?
10. **Print preview:** should it reuse the reader surround, or show a sheet with margins like the magazine page?
