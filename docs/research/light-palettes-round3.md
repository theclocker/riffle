# Riffle — light palette directions, round 3

Date: 2026-12-18. Status: proposal (research). Supersedes the rejected "Liner Notes" palette (warm beige chrome `#F2F0EB` / `#E9E6DF`, ink `#1A1917`, heritage red `#B5321F`).

## Brief and constraints

- Light themes only. No dark themes. No beige or cream as chrome (the user rejected it).
- The content is pure black-and-white scans: white pages with thin black notation. The chrome must make white pages stand out, so the canvas is never pure white. It is a light tinted or neutral grey, and every page gets a 1px paper edge plus a soft shadow.
- The accent never sits on page pixels. Selection on a thumbnail is a ring drawn outside the paper edge (2px, offset 3px), never a tint over the page. The reader surround is a neutral grey with lower chroma than the chrome, so it adds no colour cast to the scan.
- Contrast targets (WCAG 2.x): text ≥7:1 (AAA), secondary text ≥4.5:1 (AA), control borders ≥3:1 (SC 1.4.11 non-text contrast), accent ≥4.5:1 so it also works as link or selected-label text, on-accent text ≥4.5:1. Tertiary text is held to ≥3:1 and reserved for non-essential metadata (counts, timestamps), never for something the user must read to act.
- Every ratio below was computed with a stdlib-only Python script run with `python -I`. The script is in Appendix B; its full output is in Appendix A. All six palettes pass every target (0 failures).

## What the sources say (and do not say)

- **Fender finishes have no official hex values.** Fender's own [Instrument Finish Color Chart](https://support.fender.com/hc/en-us/articles/42507330670363-Instrument-Finish-Color-Chart) lists names (Lake Placid Blue, Daphne Blue and others) but no hex. An editorial brand reference, [madegooddesigns: Fender brand guidelines](https://madegooddesigns.com/fender-brand-guidelines/), gives unofficial interpretations: Fiesta Red `#D8342A`, Lake Placid Blue `#3A7AAE`, Butterscotch `#D8A845`, and says Fender publishes no brand hex. History: [Vintage Guitar, Fender custom colors in the 1960s](https://vintageguitar.com/24640/misty-lakes-foamy-shores) (1960 chart with Sonic Blue, Daphne Blue, Shoreline Gold, Lake Placid Blue; DuPont paint codes) and [Guitar Player, the story of Fender custom colors](https://www.guitarplayer.com/guitars/electric-guitars/the-story-of-fender-custom-colors). StewMac's [ColorTone Sonic Blue lacquer](https://www.stewmac.com/item/5886) lists a "color code" of `#007B9A`, but that is a saturated teal and does not match the pale blue finish, so I treat it as unreliable. [Stringjoy](https://stringjoy.com/classic-fender-colors/) describes Surf Green as a pastel mint and Fiesta Red as a slightly orange red.
- I found no documented hex for Sonic Blue, Surf Green, Seafoam Green, Shoreline Gold or Burgundy Mist. The values below are **my own visual approximations**, for orientation only: Sonic Blue ≈ `#A9C8D6`, Daphne Blue ≈ `#8DBCD2`, Surf Green ≈ `#9CCDB9`, Seafoam Green ≈ `#A8D5C2`, Shoreline Gold ≈ `#C8A55E`, Burgundy Mist ≈ `#6C4656`, Inca Silver ≈ `#B9BBBE`. Apart from Burgundy Mist (6.77:1 on `#EDEDED`), none of them works as UI text or as an accent on a light background: they measure 1.38–1.99:1 on `#EDEDED`. Linear's `#5E6AD2` measures 4.01:1 on the same grey. So every direction uses a pastel finish only as a *wash* and a darkened relative as the *accent*.
- **Teenage Engineering** publishes no brand hex either. [madegooddesigns: TE brand guidelines](https://madegooddesigns.com/teenage-engineering-brand-guidelines/) gives approximations: TE Orange `#FF6A00`, Deep Orange `#B34700`, Aluminum `#C8C8CC`. TE's [OP-1 page](https://teenage.engineering/products/op-1/original/modules) describes a light grey painted aluminium body.
- **Braun / Dieter Rams**: the [Rams Foundation](https://rams-foundation.org/?p=7213) says Rams' Braun designs are mostly achromatic (grey, white, black) with subtle colour; [Beranek](https://beranek.no/rams_en.html) notes Rams never defined a palette. The [V&A record for the ET66 calculator](https://collections.vam.ac.uk/item/O1360553) describes the colour coding: one yellow equals key that draws the eye. That is the model for a single signal accent on grey.
- **G. Henle Verlag**: the Urtext covers are a subdued "pigeon blue" ([Henle blog, 2024](https://blog.henle.de/en/2024/06/10/once-again-a-tight-squeeze-the-joy-and-sorrow-of-the-urtext-cover/)). The [Henle FAQ](https://www.henle.de/FAQ/) says one shade is specified for every cover. The [Henle news page](https://www.henle.de/News/) on the September 2026 layout revision says the traditional blue is unchanged. No hex is published.
- **Linear**: its March 2026 refresh ([Behind the latest design refresh](https://linear.app/now/behind-the-latest-design-refresh)) aims for a "calmer interface". [How we redesigned the Linear UI](https://linear.app/blog/how-we-redesigned-the-linear-ui) describes the LCH-based theme generator, which builds a theme from base colour, accent and contrast. Third-party extractions ([Mobbin](https://mobbin.com/colors/brand/linear)) give accent `#5E6AD2` and a light page background near `#F7F8F8`. These are not official.
- **Things 3**: third-party extraction ([shadcn.io: Things](https://www.shadcn.io/design/things)) describes an off-white canvas with one cobalt accent (`#2576EB`). Not official.
- **Apple HIG** ([Color](https://developer.apple.com/design/human-interface-guidelines/color), updated Dec 2025): official light-mode values, for example systemGray6 `rgb(242,242,247)`, systemGray5 `rgb(229,229,234)`, systemGray4 `rgb(209,209,214)`, and increased-contrast orange `rgb(197,83,0)` and teal `rgb(0,129,152)`. These anchor the cool-neutral steps and show how far a bright hue must be darkened to work as text on light grey.
- **Ableton Live 12** ([all new features](https://ableton.com/en/live/all-new-features)) lets the user tune themes toward cool, neutral or warm tones. That supports offering a tone choice rather than one fixed palette.

## The six directions

Contrast figures are against the canvas unless stated. "min" is the worst case across canvas, sidebar, raised, hover wash and accent wash.

### 1. Sonic Blue — airy, guitar-culture cool
- **Mood:** a bright studio with daylight; relaxed and modern. The chrome carries the faintest blue cast from a faded Sonic Blue Strat.
- **Inspiration:** Fender Sonic Blue and Daphne Blue (pastel wash), deepened toward Lake Placid Blue for the accent ([Vintage Guitar](https://vintageguitar.com/24640/misty-lakes-foamy-shores), [madegooddesigns Fender](https://madegooddesigns.com/fender-brand-guidelines/)); Apple's cool systemGray steps ([HIG](https://developer.apple.com/design/human-interface-guidelines/color)).
- **Key tokens:** canvas `#EDF2F5`, sidebar `#E2EAF0`, raised `#F8FAFC`, text `#142029`, secondary `#465663`, accent `#1D6A93` (cerulean), wash `#D3E5EF` (Sonic Blue tint), surround `#D5DDE3`, paper edge `#B3C0CA`.
- **Contrast:** text 14.68:1; secondary 6.72:1 (min 5.85); tertiary 3.76:1; control border 3.57:1 (min 3.31); accent 5.27:1 (min 4.88); white on accent 5.94:1; white page vs surround 1.37:1.
- **Risk:** blue chrome is common (Finder, Outlook). The cerulean accent and the Sonic Blue story are what set it apart.

### 2. Signal — aluminium grey with one orange key
- **Mood:** instrument-grade and precise; a hardware faceplate. Pure neutral grey adds no colour cast to B&W scans.
- **Inspiration:** Teenage Engineering OP-1 aluminium plus TE orange ([madegooddesigns TE](https://madegooddesigns.com/teenage-engineering-brand-guidelines/), [OP-1](https://teenage.engineering/products/op-1/original/modules)); Braun's achromatic greys with a single colour-coded key ([Rams Foundation](https://rams-foundation.org/?p=7213), [V&A ET66](https://collections.vam.ac.uk/item/O1360553)). The accent sits between TE Deep Orange `#B34700` and Apple's increased-contrast orange `rgb(197,83,0)`.
- **Key tokens:** canvas `#EDEDED`, sidebar `#E3E3E2`, raised `#F8F8F8`, text `#1A1A1A`, secondary `#4D4D4D`, accent `#B03F0B` (burnt signal orange), wash `#F8E1D5`, surround `#D6D6D6`, paper edge `#B5B5B5`.
- **Contrast:** text 14.87:1; secondary 7.22:1 (min 6.28); tertiary 4.05:1; control border 3.47:1 (min 3.16); accent 5.04:1 (min 4.59); white on accent 5.90:1; white page vs surround 1.45:1 (the strongest page pop of the six).
- **Risk:** bright TE orange `#FF6A00` fails as text (2.45:1 on this canvas), so the accent has to be the burnt version, which is less playful. The peach selection wash is the only warm surface; keep it to selected rows so it does not read as the rejected beige.

### 3. Surf Green — calm mint, vintage-guitar warmth without beige
- **Mood:** soft, restful and slightly retro; it lowers eye strain over long sessions.
- **Inspiration:** Fender Surf Green and Seafoam Green, the 1950s automotive pastels ([Stringjoy](https://stringjoy.com/classic-fender-colors/), [Guitar Player](https://www.guitarplayer.com/guitars/electric-guitars/the-story-of-fender-custom-colors)); the accent is near Apple's increased-contrast mint `rgb(0,133,117)` ([HIG](https://developer.apple.com/design/human-interface-guidelines/color)).
- **Key tokens:** canvas `#ECF2EF`, sidebar `#E0EAE5`, raised `#F8FBF9`, text `#14211B`, secondary `#45574F`, accent `#1C6B57` (deep surf green), wash `#D2E8DF` (Seafoam tint), surround `#D4DDD8`, paper edge `#B2C0B9`.
- **Contrast:** text 14.66:1; secondary 6.78:1 (min 5.96); tertiary 3.83:1; control border 3.61:1 (min 3.33); accent 5.63:1 (min 5.19); white on accent 6.38:1; white page vs surround 1.39:1.
- **Risk:** green tints can look clinical or "finance app" if the saturation creeps up. Keep the chroma this low.

### 4. Urtext — Henle pigeon-blue sidebar, indigo ink
- **Mood:** scholarly, quiet and premium; a music library rather than a gadget. It nods to sheet-music publishing without imitating a cover.
- **Inspiration:** Henle's pigeon-blue Urtext covers ([Henle blog](https://blog.henle.de/en/2024/06/10/once-again-a-tight-squeeze-the-joy-and-sorrow-of-the-urtext-cover/), [Henle news 2026](https://www.henle.de/News/)). The pale pigeon blue becomes the sidebar. The indigo accent and the near-neutral, slightly blue canvas follow Linear's calmer 2026 light theme ([Linear refresh](https://linear.app/now/behind-the-latest-design-refresh), accent reference `#5E6AD2` via [Mobbin](https://mobbin.com/colors/brand/linear)), deepened for AAA-grade contrast.
- **Key tokens:** canvas `#F1F3F6`, sidebar `#D9E0E8` (pigeon blue, deliberately a step darker than the canvas), raised `#FAFBFC`, text `#171B26`, secondary `#485263`, accent `#3B4A8F` (ink indigo), wash `#DDE2F3`, surround `#D6DAE1`, paper edge `#B5BCC7`.
- **Contrast:** text 15.47:1; secondary 7.09:1 (min 5.93); tertiary 4.00:1; control border 4.13:1 (min 3.45); accent 7.37:1 (min 6.16, so it passes AAA as text); white on accent 8.20:1; white page vs surround 1.40:1.
- **Risk:** the darker sidebar is a visible block, which is good for structure but must stay pale. Do not go deeper than `#D9E0E8`, or the sidebar starts competing with the page grid.

### 5. Burgundy Mist — silver chrome, plum accent
- **Mood:** mature and boutique; vintage metal hardware. It is the most "luxury" of the six while staying cool.
- **Inspiration:** Fender Burgundy Mist Metallic on an Inca Silver body ([Vintage Guitar](https://vintageguitar.com/24640/misty-lakes-foamy-shores), [Fender chart](https://support.fender.com/hc/en-us/articles/42507330670363-Instrument-Finish-Color-Chart)). The chrome is a silver with a faint violet cast, so it is not warm.
- **Key tokens:** canvas `#EFEEF1`, sidebar `#E5E3E8`, raised `#F9F8FA`, text `#1E1A21`, secondary `#514A56`, accent `#7A3450` (burgundy mist), wash `#EEDDE5`, surround `#D9D6DC`, paper edge `#B9B4BE`.
- **Contrast:** text 14.83:1; secondary 7.37:1 (min 6.34); tertiary 4.18:1; control border 3.59:1 (min 3.25); accent 7.46:1 (min 6.77); white on accent 8.63:1; white page vs surround 1.44:1.
- **Risk:** the burgundy is a red relative, so it may remind the user of the rejected heritage red. It is darker and bluer, but show it beside Liner Notes before committing.

### 6. Gallery Graphite — monochrome, the page is the only "colour"
- **Mood:** an art-gallery wall; maximum deference to the scans. Like the Apple Music light chrome or Craft, but without a brand hue.
- **Inspiration:** Swiss/International poster restraint and Apple's neutral systemGray ramp ([HIG](https://developer.apple.com/design/human-interface-guidelines/color)); Braun's achromatic default ([Rams Foundation](https://rams-foundation.org/?p=7213)).
- **Key tokens:** canvas `#F2F2F3`, sidebar `#E8E8EA`, raised `#FBFBFC`, text `#18181B`, secondary `#4A4A50`, accent `#232326` (graphite, used as a filled pill or 2px selection bar), wash `#DCDCE0`, surround `#D8D8DB`, paper edge `#B8B8BD`.
- **Contrast:** text 15.84:1; secondary 7.87:1 (min 6.43); tertiary 4.40:1; control border 3.56:1 (min 3.25); accent 14.01:1; white on accent 15.67:1; white page vs surround 1.42:1.
- **Risk:** with no hue, the selection state relies on value alone. The wash `#DCDCE0` is only one step below the hover `#E2E2E5`, so a selected row needs the 2px graphite leading bar as well. It may read as "unfinished" to someone who wanted personality.

## Shared rules for every direction

- **Page treatment:** the white page sits directly on the canvas (grid) or the surround (reader), with a 1px paper edge in the listed colour and a two-layer shadow tinted by the text hue, for example `0 1px 2px <text>/8%, 0 4px 14px <text>/6%`. White page vs canvas is only 1.11–1.17:1, so in the grid the edge and shadow do the separating work. In the reader, the surround (1.37–1.45:1 against white) carries it.
- **Accent placement:** focus ring, selected-thumbnail ring (outside the edge), the primary button, the active sidebar item marker, progress. Never as a page tint, overlay or annotation colour drawn on the scan.
- **Hover vs selected:** hover uses the hover wash; selected uses the accent wash plus an accent marker (leading bar or ring), so selection never depends on the wash colour alone.
- **Tone option:** following Ableton Live 12's cool/neutral/warm idea, directions 1, 2 and 4 can ship as one setting ("Sonic", "Aluminium", "Urtext"), because they share the same token structure.

## Ranking (top 3)

1. **Urtext (4).** It fits Riffle's purpose best: a calm, premium *music library*. It has the highest accent contrast of the coloured options (7.37:1, AAA as text). The pigeon-blue sidebar gives the layout structure without a heavy frame, the cool near-neutral canvas makes white pages crisp, and indigo is as far as possible from the rejected beige and red.
2. **Sonic Blue (1).** It tells the guitar story directly, it is airy and friendly, and every target passes with margin. Pick it if the user wants more "guitar" and less "library".
3. **Signal (2).** It is the most faithful for B&W scans (zero chroma) and gives the strongest page pop (1.45:1 against the surround). One orange key adds instrument character. Pick it if the user wants a hardware feel. Keep Gallery Graphite (6) as the fallback if the user rejects every hue.

Not ranked: Surf Green is pleasant but riskier (it can look clinical). Burgundy Mist is a red relative, which is risky right after the red was rejected.


## Appendix A — full tokens and verified contrast tables

### Sonic Blue — tokens

| Token | Hex |
|---|---|
| Canvas (main bg) | `#EDF2F5` |
| Sidebar / chrome | `#E2EAF0` |
| Raised / card | `#F8FAFC` |
| Hover wash | `#DCE5EC` |
| Hairline | `#CCD7E0` |
| Control border | `#6F8190` |
| Text | `#142029` |
| Secondary text | `#465663` |
| Tertiary text | `#6E7D89` |
| Accent | `#1D6A93` |
| On-accent text | `#FFFFFF` |
| Accent wash (selected row) | `#D3E5EF` |
| Reader surround | `#D5DDE3` |
| Paper edge (1px) | `#B3C0CA` |

**Verified contrast (WCAG 2.x relative luminance):**

| Pair | Ratio | Target |
|---|---|---|
| Text `#142029` on Canvas (main bg) `#EDF2F5` | 14.68:1 | ≥7 — pass |
| Text `#142029` on Sidebar / chrome `#E2EAF0` | 13.61:1 | ≥7 — pass |
| Text `#142029` on Raised / card `#F8FAFC` | 15.82:1 | ≥7 — pass |
| Text `#142029` on Accent wash (selected row) `#D3E5EF` | 12.79:1 | ≥7 — pass |
| Text `#142029` on Hover wash `#DCE5EC` | 12.98:1 | ≥7 — pass |
| Secondary text `#465663` on Canvas (main bg) `#EDF2F5` | 6.72:1 | ≥4.5 — pass |
| Secondary text `#465663` on Sidebar / chrome `#E2EAF0` | 6.23:1 | ≥4.5 — pass |
| Secondary text `#465663` on Raised / card `#F8FAFC` | 7.24:1 | ≥4.5 — pass |
| Secondary text `#465663` on Accent wash (selected row) `#D3E5EF` | 5.85:1 | ≥4.5 — pass |
| Secondary text `#465663` on Hover wash `#DCE5EC` | 5.94:1 | ≥4.5 — pass |
| Tertiary text `#6E7D89` on Canvas (main bg) `#EDF2F5` | 3.76:1 | ≥3 — pass |
| Tertiary text `#6E7D89` on Sidebar / chrome `#E2EAF0` | 3.48:1 | ≥3 — pass |
| Control border `#6F8190` on Canvas (main bg) `#EDF2F5` | 3.57:1 | ≥3 — pass |
| Control border `#6F8190` on Raised / card `#F8FAFC` | 3.85:1 | ≥3 — pass |
| Control border `#6F8190` on Sidebar / chrome `#E2EAF0` | 3.31:1 | ≥3 — pass |
| Accent `#1D6A93` on Canvas (main bg) `#EDF2F5` | 5.27:1 | ≥4.5 — pass |
| Accent `#1D6A93` on Sidebar / chrome `#E2EAF0` | 4.88:1 | ≥4.5 — pass |
| Accent `#1D6A93` on Raised / card `#F8FAFC` | 5.68:1 | ≥4.5 — pass |
| On-accent text `#FFFFFF` on Accent `#1D6A93` | 5.94:1 | ≥4.5 — pass |
| Hairline `#CCD7E0` on Canvas (main bg) `#EDF2F5` | 1.30:1 | info |
| Paper edge (1px) `#B3C0CA` on Reader surround `#D5DDE3` | 1.35:1 | info |
| White page `#FFFFFF` on Reader surround `#D5DDE3` | 1.37:1 | info |
| White page `#FFFFFF` on Canvas (main bg) `#EDF2F5` | 1.13:1 | info |
| Paper edge (1px) `#B3C0CA` on White page `#FFFFFF` | 1.86:1 | info |
| Accent `#1D6A93` on Accent wash (selected row) `#D3E5EF` | 4.59:1 | info |

### Signal — tokens

| Token | Hex |
|---|---|
| Canvas (main bg) | `#EDEDED` |
| Sidebar / chrome | `#E3E3E2` |
| Raised / card | `#F8F8F8` |
| Hover wash | `#DEDEDD` |
| Hairline | `#D0D0CF` |
| Control border | `#7E7E7E` |
| Text | `#1A1A1A` |
| Secondary text | `#4D4D4D` |
| Tertiary text | `#737373` |
| Accent | `#B03F0B` |
| On-accent text | `#FFFFFF` |
| Accent wash (selected row) | `#F8E1D5` |
| Reader surround | `#D6D6D6` |
| Paper edge (1px) | `#B5B5B5` |

**Verified contrast (WCAG 2.x relative luminance):**

| Pair | Ratio | Target |
|---|---|---|
| Text `#1A1A1A` on Canvas (main bg) `#EDEDED` | 14.87:1 | ≥7 — pass |
| Text `#1A1A1A` on Sidebar / chrome `#E3E3E2` | 13.55:1 | ≥7 — pass |
| Text `#1A1A1A` on Raised / card `#F8F8F8` | 16.39:1 | ≥7 — pass |
| Text `#1A1A1A` on Accent wash (selected row) `#F8E1D5` | 13.86:1 | ≥7 — pass |
| Text `#1A1A1A` on Hover wash `#DEDEDD` | 12.93:1 | ≥7 — pass |
| Secondary text `#4D4D4D` on Canvas (main bg) `#EDEDED` | 7.22:1 | ≥4.5 — pass |
| Secondary text `#4D4D4D` on Sidebar / chrome `#E3E3E2` | 6.58:1 | ≥4.5 — pass |
| Secondary text `#4D4D4D` on Raised / card `#F8F8F8` | 7.96:1 | ≥4.5 — pass |
| Secondary text `#4D4D4D` on Accent wash (selected row) `#F8E1D5` | 6.73:1 | ≥4.5 — pass |
| Secondary text `#4D4D4D` on Hover wash `#DEDEDD` | 6.28:1 | ≥4.5 — pass |
| Tertiary text `#737373` on Canvas (main bg) `#EDEDED` | 4.05:1 | ≥3 — pass |
| Tertiary text `#737373` on Sidebar / chrome `#E3E3E2` | 3.69:1 | ≥3 — pass |
| Control border `#7E7E7E` on Canvas (main bg) `#EDEDED` | 3.47:1 | ≥3 — pass |
| Control border `#7E7E7E` on Raised / card `#F8F8F8` | 3.82:1 | ≥3 — pass |
| Control border `#7E7E7E` on Sidebar / chrome `#E3E3E2` | 3.16:1 | ≥3 — pass |
| Accent `#B03F0B` on Canvas (main bg) `#EDEDED` | 5.04:1 | ≥4.5 — pass |
| Accent `#B03F0B` on Sidebar / chrome `#E3E3E2` | 4.59:1 | ≥4.5 — pass |
| Accent `#B03F0B` on Raised / card `#F8F8F8` | 5.55:1 | ≥4.5 — pass |
| On-accent text `#FFFFFF` on Accent `#B03F0B` | 5.90:1 | ≥4.5 — pass |
| Hairline `#D0D0CF` on Canvas (main bg) `#EDEDED` | 1.32:1 | info |
| Paper edge (1px) `#B5B5B5` on Reader surround `#D6D6D6` | 1.41:1 | info |
| White page `#FFFFFF` on Reader surround `#D6D6D6` | 1.45:1 | info |
| White page `#FFFFFF` on Canvas (main bg) `#EDEDED` | 1.17:1 | info |
| Paper edge (1px) `#B5B5B5` on White page `#FFFFFF` | 2.05:1 | info |
| Accent `#B03F0B` on Accent wash (selected row) `#F8E1D5` | 4.69:1 | info |

### Surf Green — tokens

| Token | Hex |
|---|---|
| Canvas (main bg) | `#ECF2EF` |
| Sidebar / chrome | `#E0EAE5` |
| Raised / card | `#F8FBF9` |
| Hover wash | `#DAE5E0` |
| Hairline | `#CAD8D1` |
| Control border | `#6E8279` |
| Text | `#14211B` |
| Secondary text | `#45574F` |
| Tertiary text | `#6C7D75` |
| Accent | `#1C6B57` |
| On-accent text | `#FFFFFF` |
| Accent wash (selected row) | `#D2E8DF` |
| Reader surround | `#D4DDD8` |
| Paper edge (1px) | `#B2C0B9` |

**Verified contrast (WCAG 2.x relative luminance):**

| Pair | Ratio | Target |
|---|---|---|
| Text `#14211B` on Canvas (main bg) `#ECF2EF` | 14.66:1 | ≥7 — pass |
| Text `#14211B` on Sidebar / chrome `#E0EAE5` | 13.51:1 | ≥7 — pass |
| Text `#14211B` on Raised / card `#F8FBF9` | 15.96:1 | ≥7 — pass |
| Text `#14211B` on Accent wash (selected row) `#D2E8DF` | 12.94:1 | ≥7 — pass |
| Text `#14211B` on Hover wash `#DAE5E0` | 12.88:1 | ≥7 — pass |
| Secondary text `#45574F` on Canvas (main bg) `#ECF2EF` | 6.78:1 | ≥4.5 — pass |
| Secondary text `#45574F` on Sidebar / chrome `#E0EAE5` | 6.25:1 | ≥4.5 — pass |
| Secondary text `#45574F` on Raised / card `#F8FBF9` | 7.39:1 | ≥4.5 — pass |
| Secondary text `#45574F` on Accent wash (selected row) `#D2E8DF` | 5.99:1 | ≥4.5 — pass |
| Secondary text `#45574F` on Hover wash `#DAE5E0` | 5.96:1 | ≥4.5 — pass |
| Tertiary text `#6C7D75` on Canvas (main bg) `#ECF2EF` | 3.83:1 | ≥3 — pass |
| Tertiary text `#6C7D75` on Sidebar / chrome `#E0EAE5` | 3.54:1 | ≥3 — pass |
| Control border `#6E8279` on Canvas (main bg) `#ECF2EF` | 3.61:1 | ≥3 — pass |
| Control border `#6E8279` on Raised / card `#F8FBF9` | 3.93:1 | ≥3 — pass |
| Control border `#6E8279` on Sidebar / chrome `#E0EAE5` | 3.33:1 | ≥3 — pass |
| Accent `#1C6B57` on Canvas (main bg) `#ECF2EF` | 5.63:1 | ≥4.5 — pass |
| Accent `#1C6B57` on Sidebar / chrome `#E0EAE5` | 5.19:1 | ≥4.5 — pass |
| Accent `#1C6B57` on Raised / card `#F8FBF9` | 6.13:1 | ≥4.5 — pass |
| On-accent text `#FFFFFF` on Accent `#1C6B57` | 6.38:1 | ≥4.5 — pass |
| Hairline `#CAD8D1` on Canvas (main bg) `#ECF2EF` | 1.30:1 | info |
| Paper edge (1px) `#B2C0B9` on Reader surround `#D4DDD8` | 1.36:1 | info |
| White page `#FFFFFF` on Reader surround `#D4DDD8` | 1.39:1 | info |
| White page `#FFFFFF` on Canvas (main bg) `#ECF2EF` | 1.13:1 | info |
| Paper edge (1px) `#B2C0B9` on White page `#FFFFFF` | 1.89:1 | info |
| Accent `#1C6B57` on Accent wash (selected row) `#D2E8DF` | 4.97:1 | info |

### Urtext — tokens

| Token | Hex |
|---|---|
| Canvas (main bg) | `#F1F3F6` |
| Sidebar / chrome | `#D9E0E8` |
| Raised / card | `#FAFBFC` |
| Hover wash | `#E3E8EE` |
| Hairline | `#CDD4DD` |
| Control border | `#6C7687` |
| Text | `#171B26` |
| Secondary text | `#485263` |
| Tertiary text | `#6F7888` |
| Accent | `#3B4A8F` |
| On-accent text | `#FFFFFF` |
| Accent wash (selected row) | `#DDE2F3` |
| Reader surround | `#D6DAE1` |
| Paper edge (1px) | `#B5BCC7` |

**Verified contrast (WCAG 2.x relative luminance):**

| Pair | Ratio | Target |
|---|---|---|
| Text `#171B26` on Canvas (main bg) `#F1F3F6` | 15.47:1 | ≥7 — pass |
| Text `#171B26` on Sidebar / chrome `#D9E0E8` | 12.92:1 | ≥7 — pass |
| Text `#171B26` on Raised / card `#FAFBFC` | 16.60:1 | ≥7 — pass |
| Text `#171B26` on Accent wash (selected row) `#DDE2F3` | 13.30:1 | ≥7 — pass |
| Text `#171B26` on Hover wash `#E3E8EE` | 13.96:1 | ≥7 — pass |
| Secondary text `#485263` on Canvas (main bg) `#F1F3F6` | 7.09:1 | ≥4.5 — pass |
| Secondary text `#485263` on Sidebar / chrome `#D9E0E8` | 5.93:1 | ≥4.5 — pass |
| Secondary text `#485263` on Raised / card `#FAFBFC` | 7.61:1 | ≥4.5 — pass |
| Secondary text `#485263` on Accent wash (selected row) `#DDE2F3` | 6.10:1 | ≥4.5 — pass |
| Secondary text `#485263` on Hover wash `#E3E8EE` | 6.40:1 | ≥4.5 — pass |
| Tertiary text `#6F7888` on Canvas (main bg) `#F1F3F6` | 4.00:1 | ≥3 — pass |
| Tertiary text `#6F7888` on Sidebar / chrome `#D9E0E8` | 3.34:1 | ≥3 — pass |
| Control border `#6C7687` on Canvas (main bg) `#F1F3F6` | 4.13:1 | ≥3 — pass |
| Control border `#6C7687` on Raised / card `#FAFBFC` | 4.43:1 | ≥3 — pass |
| Control border `#6C7687` on Sidebar / chrome `#D9E0E8` | 3.45:1 | ≥3 — pass |
| Accent `#3B4A8F` on Canvas (main bg) `#F1F3F6` | 7.37:1 | ≥4.5 — pass |
| Accent `#3B4A8F` on Sidebar / chrome `#D9E0E8` | 6.16:1 | ≥4.5 — pass |
| Accent `#3B4A8F` on Raised / card `#FAFBFC` | 7.91:1 | ≥4.5 — pass |
| On-accent text `#FFFFFF` on Accent `#3B4A8F` | 8.20:1 | ≥4.5 — pass |
| Hairline `#CDD4DD` on Canvas (main bg) `#F1F3F6` | 1.34:1 | info |
| Paper edge (1px) `#B5BCC7` on Reader surround `#D6DAE1` | 1.36:1 | info |
| White page `#FFFFFF` on Reader surround `#D6DAE1` | 1.40:1 | info |
| White page `#FFFFFF` on Canvas (main bg) `#F1F3F6` | 1.11:1 | info |
| Paper edge (1px) `#B5BCC7` on White page `#FFFFFF` | 1.91:1 | info |
| Accent `#3B4A8F` on Accent wash (selected row) `#DDE2F3` | 6.34:1 | info |

### Burgundy Mist — tokens

| Token | Hex |
|---|---|
| Canvas (main bg) | `#EFEEF1` |
| Sidebar / chrome | `#E5E3E8` |
| Raised / card | `#F9F8FA` |
| Hover wash | `#E0DDE3` |
| Hairline | `#D2CED6` |
| Control border | `#817A87` |
| Text | `#1E1A21` |
| Secondary text | `#514A56` |
| Tertiary text | `#776F7C` |
| Accent | `#7A3450` |
| On-accent text | `#FFFFFF` |
| Accent wash (selected row) | `#EEDDE5` |
| Reader surround | `#D9D6DC` |
| Paper edge (1px) | `#B9B4BE` |

**Verified contrast (WCAG 2.x relative luminance):**

| Pair | Ratio | Target |
|---|---|---|
| Text `#1E1A21` on Canvas (main bg) `#EFEEF1` | 14.83:1 | ≥7 — pass |
| Text `#1E1A21` on Sidebar / chrome `#E5E3E8` | 13.46:1 | ≥7 — pass |
| Text `#1E1A21` on Raised / card `#F9F8FA` | 16.19:1 | ≥7 — pass |
| Text `#1E1A21` on Accent wash (selected row) `#EEDDE5` | 13.15:1 | ≥7 — pass |
| Text `#1E1A21` on Hover wash `#E0DDE3` | 12.75:1 | ≥7 — pass |
| Secondary text `#514A56` on Canvas (main bg) `#EFEEF1` | 7.37:1 | ≥4.5 — pass |
| Secondary text `#514A56` on Sidebar / chrome `#E5E3E8` | 6.69:1 | ≥4.5 — pass |
| Secondary text `#514A56` on Raised / card `#F9F8FA` | 8.05:1 | ≥4.5 — pass |
| Secondary text `#514A56` on Accent wash (selected row) `#EEDDE5` | 6.54:1 | ≥4.5 — pass |
| Secondary text `#514A56` on Hover wash `#E0DDE3` | 6.34:1 | ≥4.5 — pass |
| Tertiary text `#776F7C` on Canvas (main bg) `#EFEEF1` | 4.18:1 | ≥3 — pass |
| Tertiary text `#776F7C` on Sidebar / chrome `#E5E3E8` | 3.79:1 | ≥3 — pass |
| Control border `#817A87` on Canvas (main bg) `#EFEEF1` | 3.59:1 | ≥3 — pass |
| Control border `#817A87` on Raised / card `#F9F8FA` | 3.91:1 | ≥3 — pass |
| Control border `#817A87` on Sidebar / chrome `#E5E3E8` | 3.25:1 | ≥3 — pass |
| Accent `#7A3450` on Canvas (main bg) `#EFEEF1` | 7.46:1 | ≥4.5 — pass |
| Accent `#7A3450` on Sidebar / chrome `#E5E3E8` | 6.77:1 | ≥4.5 — pass |
| Accent `#7A3450` on Raised / card `#F9F8FA` | 8.15:1 | ≥4.5 — pass |
| On-accent text `#FFFFFF` on Accent `#7A3450` | 8.63:1 | ≥4.5 — pass |
| Hairline `#D2CED6` on Canvas (main bg) `#EFEEF1` | 1.34:1 | info |
| Paper edge (1px) `#B9B4BE` on Reader surround `#D9D6DC` | 1.41:1 | info |
| White page `#FFFFFF` on Reader surround `#D9D6DC` | 1.44:1 | info |
| White page `#FFFFFF` on Canvas (main bg) `#EFEEF1` | 1.16:1 | info |
| Paper edge (1px) `#B9B4BE` on White page `#FFFFFF` | 2.03:1 | info |
| Accent `#7A3450` on Accent wash (selected row) `#EEDDE5` | 6.62:1 | info |

### Gallery Graphite — tokens

| Token | Hex |
|---|---|
| Canvas (main bg) | `#F2F2F3` |
| Sidebar / chrome | `#E8E8EA` |
| Raised / card | `#FBFBFC` |
| Hover wash | `#E2E2E5` |
| Hairline | `#D4D4D8` |
| Control border | `#7F7F85` |
| Text | `#18181B` |
| Secondary text | `#4A4A50` |
| Tertiary text | `#707076` |
| Accent | `#232326` |
| On-accent text | `#FFFFFF` |
| Accent wash (selected row) | `#DCDCE0` |
| Reader surround | `#D8D8DB` |
| Paper edge (1px) | `#B8B8BD` |

**Verified contrast (WCAG 2.x relative luminance):**

| Pair | Ratio | Target |
|---|---|---|
| Text `#18181B` on Canvas (main bg) `#F2F2F3` | 15.84:1 | ≥7 — pass |
| Text `#18181B` on Sidebar / chrome `#E8E8EA` | 14.48:1 | ≥7 — pass |
| Text `#18181B` on Raised / card `#FBFBFC` | 17.13:1 | ≥7 — pass |
| Text `#18181B` on Accent wash (selected row) `#DCDCE0` | 12.96:1 | ≥7 — pass |
| Text `#18181B` on Hover wash `#E2E2E5` | 13.70:1 | ≥7 — pass |
| Secondary text `#4A4A50` on Canvas (main bg) `#F2F2F3` | 7.87:1 | ≥4.5 — pass |
| Secondary text `#4A4A50` on Sidebar / chrome `#E8E8EA` | 7.19:1 | ≥4.5 — pass |
| Secondary text `#4A4A50` on Raised / card `#FBFBFC` | 8.51:1 | ≥4.5 — pass |
| Secondary text `#4A4A50` on Accent wash (selected row) `#DCDCE0` | 6.43:1 | ≥4.5 — pass |
| Secondary text `#4A4A50` on Hover wash `#E2E2E5` | 6.81:1 | ≥4.5 — pass |
| Tertiary text `#707076` on Canvas (main bg) `#F2F2F3` | 4.40:1 | ≥3 — pass |
| Tertiary text `#707076` on Sidebar / chrome `#E8E8EA` | 4.02:1 | ≥3 — pass |
| Control border `#7F7F85` on Canvas (main bg) `#F2F2F3` | 3.56:1 | ≥3 — pass |
| Control border `#7F7F85` on Raised / card `#FBFBFC` | 3.85:1 | ≥3 — pass |
| Control border `#7F7F85` on Sidebar / chrome `#E8E8EA` | 3.25:1 | ≥3 — pass |
| Accent `#232326` on Canvas (main bg) `#F2F2F3` | 14.01:1 | ≥4.5 — pass |
| Accent `#232326` on Sidebar / chrome `#E8E8EA` | 12.81:1 | ≥4.5 — pass |
| Accent `#232326` on Raised / card `#FBFBFC` | 15.16:1 | ≥4.5 — pass |
| On-accent text `#FFFFFF` on Accent `#232326` | 15.67:1 | ≥4.5 — pass |
| Hairline `#D4D4D8` on Canvas (main bg) `#F2F2F3` | 1.32:1 | info |
| Paper edge (1px) `#B8B8BD` on Reader surround `#D8D8DB` | 1.39:1 | info |
| White page `#FFFFFF` on Reader surround `#D8D8DB` | 1.42:1 | info |
| White page `#FFFFFF` on Canvas (main bg) `#F2F2F3` | 1.12:1 | info |
| Paper edge (1px) `#B8B8BD` on White page `#FFFFFF` | 1.98:1 | info |
| Accent `#232326` on Accent wash (selected row) `#DCDCE0` | 11.46:1 | info |

## Appendix B — verification script (run: `python -I -X utf8 contrast.py`)

```python
import sys
def lum(h):
    h=h.lstrip('#'); r,g,b=[int(h[i:i+2],16)/255 for i in (0,2,4)]
    f=lambda c: c/12.92 if c<=0.04045 else ((c+0.055)/1.055)**2.4
    return 0.2126*f(r)+0.7152*f(g)+0.0722*f(b)
def cr(a,b):
    la,lb=lum(a),lum(b); hi,lo=max(la,lb),min(la,lb); return (hi+0.05)/(lo+0.05)
P={
"Sonic Blue":dict(canvas="#EDF2F5",sidebar="#E2EAF0",raised="#F8FAFC",hover="#DCE5EC",hairline="#CCD7E0",control="#6F8190",text="#142029",text2="#465663",text3="#6E7D89",accent="#1D6A93",onaccent="#FFFFFF",wash="#D3E5EF",surround="#D5DDE3",edge="#B3C0CA"),
"Signal":dict(canvas="#EDEDED",sidebar="#E3E3E2",raised="#F8F8F8",hover="#DEDEDD",hairline="#D0D0CF",control="#7E7E7E",text="#1A1A1A",text2="#4D4D4D",text3="#737373",accent="#B03F0B",onaccent="#FFFFFF",wash="#F8E1D5",surround="#D6D6D6",edge="#B5B5B5"),
"Surf Green":dict(canvas="#ECF2EF",sidebar="#E0EAE5",raised="#F8FBF9",hover="#DAE5E0",hairline="#CAD8D1",control="#6E8279",text="#14211B",text2="#45574F",text3="#6C7D75",accent="#1C6B57",onaccent="#FFFFFF",wash="#D2E8DF",surround="#D4DDD8",edge="#B2C0B9"),
"Urtext":dict(canvas="#F1F3F6",sidebar="#D9E0E8",raised="#FAFBFC",hover="#E3E8EE",hairline="#CDD4DD",control="#6C7687",text="#171B26",text2="#485263",text3="#6F7888",accent="#3B4A8F",onaccent="#FFFFFF",wash="#DDE2F3",surround="#D6DAE1",edge="#B5BCC7"),
"Burgundy Mist":dict(canvas="#EFEEF1",sidebar="#E5E3E8",raised="#F9F8FA",hover="#E0DDE3",hairline="#D2CED6",control="#817A87",text="#1E1A21",text2="#514A56",text3="#776F7C",accent="#7A3450",onaccent="#FFFFFF",wash="#EEDDE5",surround="#D9D6DC",edge="#B9B4BE"),
"Gallery Graphite":dict(canvas="#F2F2F3",sidebar="#E8E8EA",raised="#FBFBFC",hover="#E2E2E5",hairline="#D4D4D8",control="#7F7F85",text="#18181B",text2="#4A4A50",text3="#707076",accent="#232326",onaccent="#FFFFFF",wash="#DCDCE0",surround="#D8D8DB",edge="#B8B8BD"),
}
checks=[ # (fg, bg, min)
("text","canvas",7),("text","sidebar",7),("text","raised",7),("text","wash",7),("text","hover",7),
("text2","canvas",4.5),("text2","sidebar",4.5),("text2","raised",4.5),("text2","wash",4.5),("text2","hover",4.5),
("text3","canvas",3),("text3","sidebar",3),
("control","canvas",3),("control","raised",3),("control","sidebar",3),
("accent","canvas",4.5),("accent","sidebar",4.5),("accent","raised",4.5),
("onaccent","accent",4.5),
("hairline","canvas",0),("edge","surround",0),("#FFFFFF","surround",0),("#FFFFFF","canvas",0),("edge","#FFFFFF",0),("accent","wash",0),
]
fails=0
out=[]
for name,p in P.items():
    out.append(f"\n## {name}")
    for fg,bg,m in checks:
        a=p.get(fg,fg); b=p.get(bg,bg); r=cr(a,b)
        ok = "" if m==0 else ("PASS" if r>=m else "FAIL")
        if ok=="FAIL": fails+=1
        out.append(f"{fg:9s} {a} on {bg:8s} {b}: {r:5.2f}:1 {('(min %g) '%m) if m else '(info) '}{ok}")
print("\n".join(out)); print("\nFAILS:",fails)
```
