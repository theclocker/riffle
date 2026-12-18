# Riffle typefaces, round 3 (2026-12-18)

The user rejected Georgia headings with Segoe UI. This round includes no book serifs and no editorial serifs. Every candidate is a grotesk, a neo-grotesk, a geometric or humanist sans, or a characterful display sans.

## How this was checked

- **Licence:** every family below sits under `ofl/` in the `google/fonts` repo, with an `OFL.txt` beside the font files, so each is **SIL OFL 1.1**. That was checked via the GitHub API on 2026-12-18. OFL 1.1 lets you bundle the fonts in a commercial app. The conditions are: ship `OFL.txt`, don't sell the fonts on their own, and don't use a Reserved Font Name for a modified version.
- **Designers, weights and axes:** read from `https://fonts.google.com/metadata/fonts` on 2026-12-18.
- **Tabular figures:** for each family, the Regular font served by the Google Fonts API was fetched in memory and its GSUB/GPOS feature list was read. `tnum=yes` below means the feature is present in that served font. The API-served fonts are subset, so stylistic sets (`ss0x`) may be stripped from them. The full upstream and download-ZIP TTFs keep those sets.
- **Static TTFs:** for variable families, the Google Fonts "Download family" ZIP includes a `static/` folder of named instances. The upstream repos (linked below) also publish static builds.
- **CSS URLs:** each URL below returned HTTP 200 with `@font-face` rules from a Chrome user agent.

### gpui notes (Riffle is a gpui app, see `gpui-kit-api.md` §3.7)

- **Load static files.** Load fonts as bytes with `cx.text_system().add_fonts(...)`. Prefer static TTFs, one file per weight. The variable `wdth` and `opsz` axes probably can't be selected through gpui's `Font { family, weight, style }`, so a width or optical cut must arrive as its own static file. Test the name lookup for "SemiExpanded"/"Expanded" static families on each OS before committing to pairings 3, 4 and 5.
- **Tabular figures.** Turn them on with `FontFeatures(Arc::new(vec![("tnum".into(), 1)]))` wherever page numbers, counts and sizes appear.
- **Windows (DirectWrite):** most Google Fonts statics are unhinted or autohinted. At 12–13 px, use weight 400 or heavier for body text and 500 for small caps-style labels, and avoid 300.
- **macOS (CoreText):** these faces render slightly heavier than on Windows. Treat 600 as the "bold" for UI emphasis.
- **Linux (font-kit/FreeType):** no family-specific issues are known. The same weight advice as Windows applies.

---

## The 8 pairings

### 1. Figtree (single family): "modern player"
- **Family:** Figtree, by Erik Kennedy. Weights 300–900 with italics. OFL 1.1.
- **Sources:** https://fonts.google.com/specimen/Figtree · upstream https://github.com/googlefonts/figtree · licence https://github.com/google/fonts/blob/main/ofl/figtree/OFL.txt
- **Why it fits:** this is the closest free relative of Circular and early Spotify. It is a geometric sans with friendly round shapes, open apertures and a low-contrast, confident look. Weights 700/800 give strong headings ("Guitar Techniques — Issue 312"). Weights 400–600 are among the most comfortable small-UI geometrics on Google Fonts.
- **Personality:** a premium streaming app that is warm, rounded and approachable. It is the least "designed-looking" of the eight, and the safest.
- **Rendering:** very good at 12–15 px on all three OSes thanks to its generous x-height. Bold weights look heavier on macOS.
- **Numerals:** `tnum=yes` and `pnum=yes`. The figures are clear and round. Enable `tnum` for counts.
- **CSS:** `https://fonts.googleapis.com/css2?family=Figtree:wght@400;500;600;700;800&display=swap`

### 2. Space Grotesk (headings) + Geist (UI) + Geist Mono (counters): "studio gear"
- **Families:**
  - Space Grotesk, by Florian Karsten. Weights 300–700. OFL 1.1.
  - Geist and Geist Mono, by Vercel (Andrés Briganti, Mateo Zaragoza, Guillermo Rauch, Evil Rabbit et al.). Weights 100–900 each. OFL 1.1.
- **Sources:**
  - https://fonts.google.com/specimen/Space+Grotesk · https://github.com/floriankarsten/space-grotesk
  - https://fonts.google.com/specimen/Geist · https://github.com/googlefonts/geist-font
  - Licences: `ofl/spacegrotesk/OFL.txt`, `ofl/geist/OFL.txt`, `ofl/geistmono/OFL.txt` in google/fonts
- **Why it fits:** Space Grotesk grew out of Space Mono. Its slightly mechanical terminals read like the labels on a Teenage Engineering, Elektron or Strymon panel. Geist is a crisp, Swiss-leaning neo-grotesk built for interfaces. Geist Mono gives page numbers ("p. 14 / 132") a hardware-display feel.
- **Personality:** synth, pedal and drum-machine front panels. Cool and precise, with some quirk.
- **Rendering:** keep Space Grotesk at 18 px and above. Its idiosyncratic glyphs and tight spacing get busy at small sizes, and its top weight is only 700. Geist renders cleanly at 12–14 px. Light weights of Geist look thin on Windows.
- **Numerals:** Space Grotesk `tnum=yes`. Geist `tnum=yes`. Geist Mono has no `tnum` feature, but it is monospaced, so its figures are tabular by default.
- **CSS:** `https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@500;600;700&family=Geist:wght@400;500;600;700&family=Geist+Mono:wght@400;500&display=swap`

### 3. Bricolage Grotesque (headings) + Instrument Sans (UI): "record shop / indie label"
- **Families:**
  - Bricolage Grotesque, by Mathieu Triay. Weights 200–800, with `opsz` 12–96 and `wdth` 75–100 axes. OFL 1.1. Google Fonts last updated it 2026-12-08.
  - Instrument Sans, by Rodrigo Fuenzalida and Jordan Egstad for Instrument. Weights 400–700 with italics and a `wdth` 75–100 axis. OFL 1.1.
- **Sources:**
  - https://fonts.google.com/specimen/Bricolage+Grotesque · https://github.com/googlefonts/bricolage
  - https://fonts.google.com/specimen/Instrument+Sans · https://github.com/googlefonts/instrument-sans
  - Licences: `ofl/bricolagegrotesque/OFL.txt`, `ofl/instrumentsans/OFL.txt`
- **Why it fits:** Bricolage takes cues from French and British grotesques, with ink-trap-like notches and tight, punchy display cuts. It looks like a gig flyer or a record-store divider card without being loud. Instrument Sans is a calm, slightly narrow neo-grotesk that keeps the UI quiet and premium.
- **Personality:** a good independent record shop or a small label's sleeve design. Warm, crafted and a little rock'n'roll.
- **Rendering:** the optical-size axis matters. Use the large optical cut for 24 px+ headings, where the notches show. Don't use Bricolage for 12 px UI text. In gpui, bundle the static optical/width instance you want as its own file. Instrument Sans is solid at 13–15 px, but its narrowness makes 12 px labels feel slightly tight, so add +0.1–0.2 px of tracking.
- **Numerals:** both `tnum=yes`.
- **CSS:** `https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wdth,wght@12..96,75..100,400..800&family=Instrument+Sans:wdth,wght@75..100,400..700&display=swap`

### 4. Mona Sans (single superfamily, wide headings + normal-width UI), optional Hubot Sans: "pro hardware"
- **Families:**
  - Mona Sans, by GitHub with Degarism Studio (Sebastian Carewe, Tobias Bjerrome Ahlin). Weights 200–900 with italics and a `wdth` 75–125 axis. OFL 1.1.
  - Hubot Sans, its squarer, more technical sibling, has the same metadata.
- **Sources:**
  - https://fonts.google.com/specimen/Mona+Sans · https://github.com/github/mona-sans
  - https://fonts.google.com/specimen/Hubot+Sans
  - Licences: `ofl/monasans/OFL.txt`, `ofl/hubotsans/OFL.txt`
- **Why it fits:** one family covers both jobs. SemiExpanded or Expanded Bold (wdth 112–125) gives broad, confident headings like the model name on an amp or a Universal Audio and Native Instruments product page. Normal width at 400–600 is an excellent UI grotesk inspired by industrial grotesques. Hubot Sans can be swapped in for headings for a more "machined" look.
- **Personality:** premium audio hardware. Engineered, confident and calm.
- **Rendering:** the normal width is excellent at 12–15 px. Wide widths eat horizontal space, so use them only for titles and section headers. In gpui, each width must be its own static file (for example the Expanded and SemiExpanded instances from the ZIP's `static/` folder). Verify that gpui resolves those family names.
- **Numerals:** `tnum=yes` (the upstream source has `.tf` glyphs). The full upstream build also has `ss08`, a tabular zero with a straight bar.
- **CSS:** `https://fonts.googleapis.com/css2?family=Mona+Sans:wdth,wght@75..125,400..900&family=Hubot+Sans:wdth,wght@75..125,600..900&display=swap`

### 5. Archivo (single superfamily, expanded headings + normal UI): "gig poster / amp panel"
- **Family:** Archivo, by Omnibus-Type (Héctor Gatti). Weights 100–900 with italics and a `wdth` 62–125 axis. OFL 1.1. Its sibling Archivo Black is also OFL.
- **Sources:** https://fonts.google.com/specimen/Archivo · https://github.com/googlefonts/Archivo · licence `ofl/archivo/OFL.txt`
- **Why it fits:** Archivo is a grotesk with 19th-century American roots. At heading sizes, the Expanded Black and ExtraBold cuts look like a screen-printed concert poster or the logo plate on a vintage amp. Normal width at 400–500 is a sturdy, legible UI face. The very wide width range lets one family span condensed sidebar labels and wide hero titles.
- **Personality:** live music and Americana. Fender and Gibson heritage, but modern rather than retro.
- **Rendering:** good at 13–15 px. At 12 px its large x-height and sturdy shapes help, but the lightest weights are spindly. The same gpui width-instance caveat as pairing 4 applies.
- **Numerals:** `tnum=yes`. The figures are sturdy and very clear.
- **CSS:** `https://fonts.googleapis.com/css2?family=Archivo:wdth,wght@62..125,400..900&display=swap`

### 6. Syne (headings) + Manrope (UI): "record label / gallery"
- **Families:**
  - Syne, by Bonjour Monde (Lucas Descroix, George Triantafyllakos). Weights 400–800. OFL 1.1.
  - Manrope, by Mikhail Sharanda. Weights 200–800. OFL 1.1.
- **Sources:**
  - https://fonts.google.com/specimen/Syne · upstream https://gitlab.com/bonjour-monde/fonderie/syne-typeface
  - https://fonts.google.com/specimen/Manrope · https://github.com/googlefonts/manrope
  - Licences: `ofl/syne/OFL.txt`, `ofl/manrope/OFL.txt`
- **Why it fits:** Syne was made for a Paris art centre. Its letters widen dramatically as the weight increases, and its 700–800 weights have a striking, sleeve-art presence. Manrope is a semi-condensed geometric grotesk with excellent figures that stays neutral and modern under Syne.
- **Personality:** a boutique label or electronic-music imprint. The most fashionable and artsy of the eight.
- **Rendering:** use Syne only at 22 px+ and 600–800. At 400 it is narrow and odd. Because its width changes with weight, never animate weight on hover. Manrope is good at 13–15 px. At 12 px use 500.
- **Numerals:** Syne `tnum=yes` and `lnum=yes`. Manrope `tnum=yes`, and its figures are among the best of the eight.
- **CSS:** `https://fonts.googleapis.com/css2?family=Syne:wght@600;700;800&family=Manrope:wght@400;500;600;700&display=swap`

### 7. Red Hat Display (headings) + Red Hat Text (UI) + Red Hat Mono (counters): "pro audio software"
- **Families:** Red Hat Display (weights 300–900), Red Hat Text (300–700) and Red Hat Mono (300–700), all by MCKL (Jeremy Mickel) for Red Hat. All OFL 1.1.
- **Sources:** https://fonts.google.com/specimen/Red+Hat+Display · https://fonts.google.com/specimen/Red+Hat+Text · upstream https://github.com/googlefonts/RedHatFont · licences `ofl/redhatdisplay`, `ofl/redhattext`, `ofl/redhatmono` in google/fonts
- **Why it fits:** this is a true display/text system. Display has tighter spacing and crisper details for titles. Text has looser spacing, larger apertures and is tuned for small sizes, which suits a dense sidebar and info panel. The shapes are geometric with a humanist warmth, close to the calm clarity of Ableton and DAW interfaces.
- **Personality:** professional music software. Quiet, trustworthy and well-built.
- **Rendering:** Red Hat Text is one of the best performers here at 12–13 px on Windows. Use Display only at 20 px and above.
- **Numerals:** Display and Text both `tnum=yes`. Mono is monospaced.
- **CSS:** `https://fonts.googleapis.com/css2?family=Red+Hat+Display:wght@500;600;700;800&family=Red+Hat+Text:wght@400;500;600;700&family=Red+Hat+Mono:wght@400;500&display=swap`

### 8. Funnel Display (headings) + Funnel Sans (UI): "contemporary studio brand"
- **Families:** Funnel Display (weights 300–800) and Funnel Sans (300–800 with italics), by NORD ID (Kristian Møller). Both OFL 1.1. Added to Google Fonts in November 2024.
- **Sources:** https://fonts.google.com/specimen/Funnel+Display · https://fonts.google.com/specimen/Funnel+Sans · upstream https://github.com/googlefonts/Funnel · licences `ofl/funneldisplay`, `ofl/funnelsans`
- **Why it fits:** Funnel Display has distinctive tapered, "funnel" joins and a sound-wave-like tension, in the same spirit as Spotify Mix's sharp-and-smooth brief. Funnel Sans is its calmer, neutral text sibling. Because both share one skeleton, the pairing feels like a single custom brand.
- **Personality:** a 2025-era music brand: fresh, distinctive and less common than the others.
- **Rendering:** Funnel Display's details only show at 28 px and above, and below that it reads as a plain grotesk. Funnel Sans is fine at 13–15 px. It is less proven in long UI lists than Red Hat Text or Geist.
- **Numerals:** both `tnum=yes`.
- **CSS:** `https://fonts.googleapis.com/css2?family=Funnel+Display:wght@500;600;700;800&family=Funnel+Sans:wght@400;500;600;700&display=swap`

---

## Ranked top 4

1. **Mona Sans superfamily (pairing 4).** It best matches "calm, premium, confident" with music-hardware character. The wide bold headings give Riffle a distinctive identity, and the normal width is a first-class 12–15 px UI face with `tnum` and 200–900 weights. A single family means one set of metrics, fewer files, and no mismatched-pairing risk. The only real risk is getting gpui to pick up the wide static instances, and plain Mona Sans Bold is an acceptable fallback.
2. **Bricolage Grotesque + Instrument Sans (pairing 3).** This is the warmest and most "musical" option. Bricolage reads like record-shop and gig-poster type without shouting, and Instrument Sans keeps the library calm. Bricolage is a clear break from the rejected bookish look while keeping a hand-made warmth. It falls behind Mona Sans only because it needs two families and care with optical sizes.
3. **Space Grotesk + Geist + Geist Mono (pairing 2).** This is the strongest "gear" identity, and the monospaced page counters suit a tab reader. It is cooler and more technical than the brief's word "warm", so put it third.
4. **Figtree (pairing 1).** The safest choice and the most "modern player": friendly and Circular-like, and excellent at small sizes. It is the fallback if the user finds the more characterful options too much.

Runner-ups:
- Red Hat Display/Text: the best small-size rendering, but less personality.
- Archivo: great poster energy, slightly utilitarian in the UI.
- Syne + Manrope: may be too fashion-forward.
- Funnel: fresh but less proven.

## Excluded and why

- **Fontshare (Satoshi, General Sans, Switzer, Cabinet Grotesk, Clash Display):** these use the ITF Free Font License (FFL), not OFL. Secondary sources report that it restricts redistributing or hosting the font files. Bundling them in the app might be allowed, but that is unconfirmed, so read `License/FFL.txt` in the official download before considering them.
- **DM Sans, Hanken Grotesk, Albert Sans, Host Grotesk, Rethink Sans, Wix Madefor, Lexend, Big Shoulders Display:** no `tnum` in the Google Fonts-served build.
- **Inter:** excellent, but it is the default UI face everywhere and would read as generic, which is close to the Segoe UI complaint.
- **Honourable mentions with `tnum`:**
  - Plus Jakarta Sans (warm geometric)
  - Schibsted Grotesk (newsstand grotesk)
  - Familjen Grotesk
  - Onest
  - Unbounded (very wide display)
  - Gabarito
  - Radio Canada Big
  - Anybody (width axis 50–150)
