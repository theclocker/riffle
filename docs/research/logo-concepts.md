# Logo research and symbol concepts: Riffle

Research date: 2026-12-18. Scope: music and audio logo case studies, principles for a small-software logo system, 10 symbol directions with image-generation prompts, and a shortlist of 4.

These choices are fixed and are not reopened here:

| Token | Hex | Role in the logo |
|---|---|---|
| Canvas | `#EDF2F5` | light ground, icon plate (light) |
| Chrome | `#E2EAF0` | secondary plate, back pages |
| Selection wash | `#D3E5EF` | tint layer, mid-depth pages |
| Accent (deep Sonic Blue) | `#1D6A93` | primary mark colour, icon plate (bold) |
| Ink | `#142029` | wordmark, staff lines, monochrome |

- **Typeface:** Figtree (OFL 1.1). No Reserved Font Name is declared ([OFL.txt](https://raw.githubusercontent.com/erikdkennedy/figtree/master/OFL.txt)), so modified outlines can be used freely in a logo.
- **Rejected looks:** serif or editorial styling, beige or cream, and dark-first design.

**Contrast check (computed).** Accent on Canvas is about **5.3:1**, which passes WCAG AA for text and UI. Ink on Canvas is about **14.7:1**. White on Accent is about **6.0:1**. The accent is therefore safe as a solid icon plate with a white or Canvas foreground, and as a foreground on a Canvas plate.

Platform icon specs (macOS Icon Composer layers, Windows ICO sizes, Linux hicolor) are already covered in `docs/research/app-icon.md`. Only that file's spec sections still apply; its palette is the superseded "Liner Notes" one.

---

## 1. Case studies

**Evidence labels.** **[src]** means the claim was verified at the linked source. **[obs]** means it was observed from general familiarity with the mark and not re-verified today, so check it against the live asset before relying on it.

### Instrument makers

**Fender (spaghetti and transition logos).** Wordmark only, no symbol.
- **History [src].** The thin "spaghetti" script ran from the 1950s into the mid-1960s, and collectors gave it the name later. In about 1964–65, Robert Perine's thicker gold-and-black "transition" logo replaced it, partly so the name read better on screen after the CBS purchase. Fender still uses both versions, depending on the model. Sources: [Fender: spaghetti and transition logos](https://www.fender.com/articles/behind-the-scenes/what-are-fenders-spaghetti-and-transition-logos), [Sweetwater: spaghetti logo](https://www.sweetwater.com/insync/spaghetti-logo/), [Guitar World: CBS-era changes](https://www.guitarworld.com/gear/electric-guitars/fender-cbs-era-changes).
- **Why it works.** The shape it owns is the swash "F" and the long underline flourish. That gesture is recognisable even when it is blurred.
- **At 16 px it fails.** A script logo needs a separate mark at small sizes. Fender's apps use an "F" or a pick shape instead.
- **Lesson for Riffle.** Heritage comes from one distinctive gesture in the letters, not from ornament. Fender's real owned asset is the **colour name "Sonic Blue"**, which Riffle already borrows as a palette. Don't also borrow Fender's letterforms, headstock or pick shapes.

**Gibson.** Wordmark only.
- **Rules [src].** The [Gibson brand book](https://brandbook.gibson.com/style-guide) sets the wordmark at a fixed **17.9° angle**. Clear space is **¼ of the logo height** on every side, and co-branded lockups must have "scale parity". Trade Gothic Bold Condensed is reserved for logos.
- **Lesson for Riffle.** One measurable, repeatable construction rule (an angle, a ratio) makes a wordmark feel engineered and protects it from casual redraws. Riffle can do the same with a fixed fan angle or slant in the symbol.

### Hardware and audio software

**Teenage Engineering.** A custom lowercase wordmark with an orange-and-black system and monospace type.
- **[obs]** No official spec is published. Commentary sources agree it is custom lettering ([madegooddesigns write-up](https://madegooddesigns.com/teenage-engineering-brand-guidelines/), low-reliability).
- **Why it works.** Restraint: the wordmark is plain, and the brand is carried by a rigid system of colour, grid and mono labels.
- **Lesson for Riffle.** A calm product can rely on a quiet wordmark if everything around it is consistent.

**Ableton.** Both the design mark and the word mark are registered ([Ableton trademark guidelines](https://www.ableton.com/en/legal/branding-trademark-guidelines/), [src]).
- **The mark [obs].** Four vertical bars beside four horizontal bars, made only of rectangles. It is very ownable because it is pure geometry with an idea behind it (clip view and arrangement view).
- **At 16 px.** It renders crisply because every edge sits on the pixel grid.
- **Relevance.** This matters for Riffle's "parallel lines" ideas. **Evenly spaced straight bars read as Ableton**, so Riffle's lines need to fan, bend or taper.

**Elektron.** A compact symbol plus a wordmark.
- **[src, forum]** The symbol is read as a stylised lowercase "e" (users joke it looks like Pac-Man), and its designer is undocumented ([Elektronauts thread](https://www.elektronauts.com/t/elektron-graphic-industrial-design/184486)).
- **Lesson for Riffle.** A one-letter abstraction can become iconic when used consistently on hardware. Accept that people will see other things in it.

**Strymon.** A custom lettered wordmark, not a released font ([madegooddesigns: Strymon font](https://madegooddesigns.com/strymon-font/), commentary). The STRYMON word mark is registered ([Justia](https://trademark.justia.com/775/51/strymon-77551825.html)).
- **Lesson for Riffle.** Boutique pedal brands get distinctiveness from one or two modified letters inside an otherwise clean sans. That is the same tactic recommended for Riffle's "ff".

**Universal Audio.** A monogram plus a wordmark in a blue, black and silver palette ([madegooddesigns homage page](https://madegooddesigns.com/universal-audio-brand-guidelines/), unofficial).
- **[obs]** The UA monogram is what scales down to plug-in windows.
- No recent rebrand was found.

**Native Instruments (2023 identity).** A new monogram covering Native Instruments, iZotope and Brainworx.
- **Reception [src, forum].** Many users read the monogram as **"AI"**, and some objected to the modified "R" ([NI community thread](https://community.native-instruments.com/discussion/13386/native-instruments-new-brand-identity/p4)).
- **Cautionary lesson.** Customising letters can backfire if it changes how the letters are *read*. Any modified "R" or "ff" in Riffle must still read instantly as those letters.

### Streaming and distribution

**Spotify.** A symbol (three arcs in a circle), a wordmark, and a horizontal lockup.
- **Rules [src].** Clear space is **½ the icon height**. Minimum digital size is **70 px** for the full logo and **21 px** for the icon alone. The icon is to be used only "if you do not have enough room for the full logo" ([Spotify Design & Branding Guidelines](https://developer.spotify.com/documentation/design), [Spotify Connect logo PDF](https://developer.spotify.com/legal/hardware-partners/spotify-connect-logo-guidelines.pdf)).
- **Lesson for Riffle.** Publish explicit minimum sizes and a rule for when the symbol stands alone.

**Tidal.** The mark is a "T" built from four diamonds (rotated squares), unchanged since 2014 ([Fabrik: Tidal logo](https://fabrikbrands.com/branding-matters/logofile/tidal-music-logo-symbol-and-history/), [src]).
- **Lesson for Riffle.** A lettermark built from a repeated primitive. Riffle's equivalent is an R built from repeated page edges.

**SoundCloud.** The official symbol is the **"7-bar Cloudmark"**, a cloud made of vertical waveform bars ([SoundCloud developer docs](https://developers.soundcloud.com/docs/api/buttons-logos), [Media Kit](https://soundcloud.com/company/media-kit), [src]).
- **Rules.** Minimum size is **30 px**, with approved versions in black on orange, white on black, and white.
- **Warning.** Waveform-bar silhouettes are SoundCloud's territory, so avoid vertical bar clusters.

**Bandcamp.** A lowercase wordmark plus a teal emblem, consistent for over a decade.
- Official assets come in black, green, grey and aqua ([bandcamp.com/buttons](https://bandcamp.com/buttons), [src]).
- **[obs]** The emblem is a slanted teal parallelogram.
- **Lesson for Riffle.** A single flat colour shape plus a quiet lowercase wordmark is enough for a calm brand.

### Notation, tab and practice apps

**Muse Group rebrand: MuseScore and Ultimate Guitar (Collins, July 2025).**
- **What Collins did [src].** Collins produced a brand strategy plus a shared visual language of "vibrations, waves and spectrograms", with Suprematist modules that behave like "notes on a staff".
- **Typography.** The bespoke **Muse Display** typeface (cuts Harmony, Rhythm, *Riff* and Symphony) was made by Contrast Foundry.
- **Marks.** The MuseScore mark is built around the **"S" from "score" constructed from musical iconography**. Ultimate Guitar kept its black and yellow and its "rock horns".
- **Sources:** [Muse Group post](https://mu.se/post/muse-group-rebrand), [Creative Boom](https://www.creativeboom.com/news/collins-rebrands-muse-group-as-a-creative-fluency-company-for-the-next-generation-of-musicians), [Collins project](https://wearecollins.com/work/muse), [It's Nice That](https://www.itsnicethat.com/articles/collins-muse-group-graphic-design-project-220725), [PRINT](https://www.printmag.com/branding-identity-design/muse-groups-new-identity-by-collins-hits-a-high-note/).
- **Reception [src, forum].** Mixed. One user complained the new UG logo kept one element of the old logo and made the rest unreadable ([MuseScore forum](https://musescore.org/en/comment/1248008)).
- **Tantacrul.** The searches found nothing crediting Tantacrul (Martin Keary, MuseScore's head of design) with this logo. It is an agency (Collins) mark.
- **Lessons for Riffle.**
  - Building a letter from notation elements is already the **MuseScore move**. A Riffle "R" built from staff lines must look clearly different: page edges, not notation glyphs.
  - The Muse cut named "Riff" is only a typeface name, not a conflict.

**Moises.** A symbol plus a wordmark, documented in a public design hub ([design.moises.ai: logo](https://design.moises.ai/docs/brand-identity/logo/), [src]).
- **Construction.** Grid-built lockups in Primary Vertical and Secondary Horizontal forms. The unit X is the wordmark height, and the tagline sits X below.
- **Rules.** The symbol stands alone only where the context is clearly Moises (app icon, avatar). Explicit misuse rules: no outlines, effects, cropping, patterns, or "symbol as a character".
- **Lesson for Riffle.** This is the best small-company template found. Copy its structure: an X-unit grid, two lockups, and a misuse page.

**Songsterr, Soundslice, forScore, Guitar Pro.**
- **No public brand write-ups found.** Songsterr is now operated by Musicnotes ([press PDF](https://api.musicnotes.com/PressMaterials/Same_Tune_New_Note.pdf)). Soundslice's recent changes are UI-level ([Soundslice blog](https://www.soundslice.com/blog/183/introducing-our-navigation-redesign/)). forScore's identity isn't described anywhere public ([App Store](https://apps.apple.com/app/id363738376)).
- **Category observation [obs].** Tab and notation apps mostly use literal icons: a clef, a pick, a fretboard, or a letter in a coloured square. **A non-literal, page-led mark would stand out.**
- **Name and concept clash.** **Capo** (SuperMegaUltraGroovy) is an established guitar-learning app named after, and iconographically tied to, the capo ([Mac App Store](https://apps.apple.com/app/id696977615)). That is relevant to concept 8 below.

### Adjacent: reading and page metaphors

**Flipboard.** A red square whose negative space forms an "F" that reads as an open window or a page mid-flip. Redesigned in 2018 with the studio Moniker ([Flipboard brand guidelines PDF](https://cdn.flipboard.com/wp-content/uploads/2014/12/Flipboard-Basic-Brand-Guidelines-2018.pdf), [Flipboard design blog](https://medium.com/flipboard-design/finding-clarity-in-a-time-of-chaos-the-role-of-the-flipboard-brand-today-770e0759f4c9)).
- **Risk for Riffle.** This is the closest existing "page-flip lettermark". Avoid a square plate with a folded-page letter cut out of it in negative space.

### Agency patterns worth copying

- **One construction rule:** Gibson's 17.9° angle, Ableton's bars.
- **One primitive repeated:** Tidal's diamonds, SoundCloud's bars.
- **A system documented with an X-unit grid:** Moises.
- **One or two altered letters inside a clean sans:** Strymon, and Collins' Muse Display.
- **Misreadings are the main failure mode:** NI read as "AI", UG read as unreadable.

---

## 2. Principles for Riffle's logo system

### 2.1 The kit

| Asset | Contents | Use |
|---|---|---|
| **Symbol** | The mark alone, on a 24-unit grid | favicon, tray, about box, social avatar |
| **App icon** | Symbol on a plate (Accent plate with Canvas/white mark, *or* Canvas plate with Accent mark) | OS icon at 16–1024 px |
| **Wordmark** | "riffle" (lowercase recommended) in customised Figtree SemiBold or Bold, outlined | title bar, website header, README |
| **Horizontal lockup** | Symbol + wordmark, symbol height = cap height × 1.4 (tune optically), gap = 0.5X | default lockup |
| **Stacked lockup** | Symbol centred above the wordmark, gap = 0.5X | splash, about dialog, square social |
| **Monochrome** | All Ink `#142029`, or all white | print, embossing, OS mono/tinted icon modes |
| **Small-size symbol** | A separately drawn 16 px and 24 px version with fewer elements | Windows 16/24 ICO frames, Linux 16/22/24 px, favicon |

### 2.2 Rules

- **X unit.** X = the x-height of the outlined wordmark. Every spacing rule is a multiple of X (the Moises method).
- **Clear space.**
  - Around lockups: ≥ 1X on all sides (roughly Gibson's ¼ logo height).
  - Around the standalone symbol: ½ of the symbol's height (the Spotify rule).
- **Minimum sizes.**
  - Horizontal lockup: 80 px wide on screen, 20 mm in print.
  - Symbol: 16 px, using the dedicated small master.
  - Wordmark alone: 48 px wide.
  - For comparison: Spotify uses 70 px and 21 px, SoundCloud 30 px.
- **Pixel hinting.**
  - Draw the 16 px and 24 px masters on the pixel grid. Microsoft's guidance is to ship at least 16/24/32/48/256 and to simplify detail below 48 px ([Microsoft: app icon construction](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction), [Fluent 2 iconography](https://fluent2.microsoft.design/iconography)).
  - Apple asks for simple filled shapes, no thin lines or sharp corners, no text unless essential, and no baked-in shadows. Supply layers and let Icon Composer add the Liquid Glass effects ([Apple HIG: App icons](https://developer.apple.com/design/human-interface-guidelines/app-icons)).
- **Monochrome first.** Design the symbol in Ink on white before adding colour. macOS tinted and clear modes, the Linux symbolic icon and print all depend on a one-colour version that still works.
- **Two colours at most** in the symbol: Accent plus Ink, or Accent plus a Chrome/Wash tint for depth. Keep the palette clean; no gradients beyond a subtle plate gradient between Accent tones.
- **Misuse page.** No outlines, no effects, no rotating the symbol, no recolouring outside the palette, and no using the symbol as a pattern or character (the Moises list).

### 2.3 Keeping a Figtree wordmark ownable

A wordmark set straight from an open font is legally weak and visually generic: anyone can type "riffle" in Figtree. Customise two or three things, keeping each change within what still reads normally (the NI "AI" lesson).

1. **"ff" ligature (strongest move).** Join the two f's with **one continuous crossbar**. Optionally extend that crossbar slightly left and right so it reads as a single string, or a single TAB line, running through both letters. Make the two ascender hooks identical and parallel, like two strings.
   - This is the most "Riffle-specific" change possible, because the name contains a double consonant that most names don't.
2. **Cut terminals.** Trim the f hooks and the "e" terminal on a single shared angle, for example the symbol's fan angle (a Gibson-style construction rule). This ties the wordmark to the symbol.
3. **Dotless or replaced i-dot.** Replace the "i" tittle with a small Accent element taken from the symbol: a page-edge sliver, or a pick-shaped dot. Keep it tiny, or it turns into a gimmick.
4. **Capital R option.** If title case ("Riffle") is used, open the R's bowl slightly or give its leg a straight, page-edge cut so it echoes the symbol. Test that it still reads as R at 12 px (the NI warning).
5. **Spacing.** Tighten tracking by about −1 to −2 % at display sizes, and optically kern "ff" and "le".
6. **Weight.** SemiBold (600) or Bold (700). Figtree's Black (900) looks loud against a calm UI.
7. **Legal notes.**
   - Outline the final letters. A logo drawn from OFL outlines is not a font redistribution, so no licence issue arises, and Figtree declares no Reserved Font Name.
   - Distinctiveness for trademark purposes comes from the custom ligature or symbol, not the font.

---

## 3. Ten symbol concepts

**Format.** Each concept lists the idea, why it fits, risks (including collision checks), how it reads at 16 px, and an image-generation prompt.

**Using the prompts.**
- Image models are good at exploring mood and silhouettes, and poor at exact geometry. Treat outputs as sketches and **redraw the winner in vector** (Figma or Illustrator) on a 24-unit grid.
- For lettermark concepts, use a model with strong text rendering.
- Every prompt ends with the same constraint block:

> *Constraint block (append to every prompt):* flat vector logo mark, centred on a plain white background, generous margin, solid fills only, no gradients, no shadows, no 3D, no texture, no mockup, no extra text, colours limited to deep sonic blue #1D6A93, dark navy ink #142029 and pale blue-grey #D3E5EF, crisp geometric edges, minimal, timeless, works at favicon size.

### 1. Riffle R (lettermark)

- **Idea.** A stack of thin page slivers seen edge-on, riffled so the slivers fan. Their silhouette forms a capital **R**:
  - The stem is the tight, unfanned part of the stack.
  - The bowl is where the pages fan out and curve back.
  - The leg is a single page sliding out at an angle.
- **Why it fits.** It literally depicts "riffling through pages", reads as the brand initial, and is a lettermark like Tidal's T made from a repeated primitive.
- **Risks.**
  - Close to the MuseScore idea of a letter built from parts (theirs is an S from notation glyphs; this is page slivers, so it is distinct enough).
  - Too many slivers will turn to mush.
  - Not a generic "R" monogram cliché provided the slivers are visible.
- **At 16 px.** Collapses to a solid R with 2–3 notches on the bowl. Needs a hand-drawn small master, but stays recognisable as an R.
- **Prompt.** A lettermark logo of a capital letter R constructed entirely from 7–9 thin, slightly curved sheets of paper seen edge-on, like a stack of magazine pages being riffled with a thumb. The straight stem of the R is the tightly packed part of the stack. The round bowl is formed where the pages fan outward and curve back. The diagonal leg of the R is one single page sliding out of the stack. Thin even gaps between the pages. Pages in deep sonic blue, one accent page in dark navy. Elegant, precise, modern. *+ constraint block.*

### 2. Fanned Staff

- **Idea.** Six TAB lines start parallel and evenly spaced on the left (a tab staff), then fan apart toward the right like the fore-edges of riffled pages, or like a deck mid-shuffle. One shape means both "tab" and "riffle".
- **Why it fits.**
  - It is the only concept that fuses both halves of the product: TAB notation and page-flipping.
  - Calm, linear and abstract.
  - The fan angle can become the brand's construction rule, a Gibson-style fixed angle reused for the wordmark cuts.
- **Risks.**
  - Parallel bars evoke Ableton's mark, and evenly spaced lines read as a hamburger menu or "list" icon. The fan (non-parallel) breaks both readings, so the fan must be pronounced.
  - Not seen in the tab or notation category.
- **At 16 px.** Six 1 px lines with 1 px gaps fit in 11 px, but the fan disappears. Ship a **3-line** small master (top, middle and bottom strings fanning) and make the lines heavier, not thinner.
- **Prompt.** An abstract logo mark of six horizontal lines like a guitar tablature staff. On the left the six lines are parallel and evenly spaced. Moving right they spread apart in a gentle fan, like the edges of magazine pages being flipped, or a deck of cards being riffled. Lines have rounded ends and medium weight, inside an implied square. Lines in deep sonic blue, with the top line in dark navy. Calm, musical, precise. *+ constraint block.*

### 3. Pick Corner

- **Idea.** A single page (rounded rectangle, Canvas or white) with its top-right corner folded down. The folded flap is shaped like a **plectrum**, in Sonic Blue.
- **Why it fits.**
  - It keeps the DNA of the current icon (page plus coloured dog-ear) while making the dog-ear mean something.
  - Page plus guitar in one gesture, with a simple silhouette.
- **Risks.**
  - Picks are the most common guitar-logo trope. Stock marketplaces such as BrandCrowd are full of pick marks ([example](https://www.brandcrowd.com/maker/logo/guitar-pick-music-7463201/details)). Here the pick is subordinate to the page, which helps.
  - Avoid Fender's 351 pick outline proportions. A rounder, more symmetrical pick is generic.
  - A dog-eared page alone is the generic "document" icon, so the pick shape must be legible.
- **At 16 px.** Very strong: a white tile with a blue triangle-ish corner, which is the current icon's proven readability.
- **Prompt.** A logo mark of a single sheet of paper drawn as a tall rounded rectangle in pale blue-grey, with its top-right corner folded down toward the viewer. The folded-over corner flap is shaped exactly like a guitar plectrum (rounded triangle), filled in deep sonic blue. Six very faint thin navy lines across the lower half of the page suggest guitar tablature. Simple, friendly, iconic. *+ constraint block.*

### 4. Double-f strings (ligature monogram)

- **Idea.** The "ff" ligature from the wordmark used as a standalone monogram. Two identical f-stems stand like two strings, the shared crossbar reads as a fret or capo bar, and the hooks at the top curl like page corners.
- **Why it fits.**
  - It ties symbol and wordmark perfectly, since the symbol is literally cut from the logotype.
  - "ff" is also *fortissimo*, a musical marking, which is a nice hidden layer.
- **Risks.**
  - Without the word around it, "ff" can look like a font-foundry or fashion monogram.
  - It doesn't say "pages".
  - No collision found, but in the music context "ff" = fortissimo is common in notation app UIs (a dynamics button).
- **At 16 px.** Good: two vertical strokes plus a crossbar read cleanly.
- **Prompt.** A monogram logo of a lowercase double-f ligature. Two identical lowercase f letters in a geometric humanist sans-serif (like Figtree Bold) sharing one single continuous horizontal crossbar that extends slightly past both stems like a guitar string. The top hooks of both f's curl gently like the corners of turning pages. Letters in deep sonic blue, crossbar in dark navy. Clean, confident, modern. *+ constraint block.*

### 5. Riffle Shuffle

- **Idea.** Two half-stacks of pages interleaving, as in a card riffle shuffle, meeting in the middle. The interlocking teeth form a zipper-like seam and an implied forward chevron.
- **Why it fits.** "Riffle" is literally the name of this motion. It suggests flipping and browsing as a gesture.
- **Risks.**
  - Reads as playing cards, casino or poker apps, which is off-brand for a calm reader.
  - Interlocking stacks also resemble a zipper or a merge icon.
  - Medium cliché risk in gaming.
- **At 16 px.** Weak: the interleave teeth blur into a block. A small master would need just 2+2 slivers.
- **Prompt.** A logo mark showing two small stacks of thin rectangular pages leaning toward each other from left and right, their edges interleaving in the centre like a riffle shuffle, forming a neat interlocking seam. Left stack in deep sonic blue, right stack in pale blue-grey with navy outlines, interleaved area alternating. Elegant, balanced, symmetrical, not playing cards, no suits or symbols. *+ constraint block.*

### 6. Index Tab

- **Idea.** A page (or folder edge) with a **library index tab** sticking out of its side. The pun is TAB: the tab divider you file by, and TAB notation. The tab is Sonic Blue. The page carries a few staff lines, or one fanned line set (borrowing concept 2), or nothing.
- **Why it fits.**
  - It speaks to the "library" half of the product: organising and filing magazine pages.
  - The pun is instant for guitarists and needs no explanation.
  - It is a very simple, distinctive silhouette, a rectangle with a notch.
- **Risks.**
  - Folder icons are generic OS iconography. It must read as a page with a tab, not a folder (keep it portrait and thin).
  - No tab or notation app found using it.
- **At 16 px.** Excellent: a portrait rectangle plus a contrasting blue notch on the right edge.
- **Prompt.** A logo mark of a single portrait sheet of paper, a pale blue-grey rounded rectangle, with a small rounded index tab protruding from its right edge near the top, like a divider tab in a binder. The tab is solid deep sonic blue. Across the page, six thin dark navy horizontal lines like guitar tablature, slightly fanned toward the right edge. Minimal, organised, quietly musical. *+ constraint block.*

### 7. Sound-hole Page

- **Idea.** A page with a circular sound-hole cut out of its centre, with six strings running vertically over the hole. A magazine page and an acoustic guitar body at once.
- **Why it fits.** An immediate "guitar" read, a strong circle-in-rectangle figure, and a lot of negative space.
- **Risks.**
  - **High cliché:** sound-holes and strings are the default "guitar lesson" stock logo.
  - It leans acoustic, while Riffle's tabs are mostly electric rock magazines.
  - Fender's own Sonic Blue association is electric, so this is a mixed message.
- **At 16 px.** The circle survives but the strings vanish. The small master would need to drop the strings.
- **Prompt.** A logo mark of a portrait sheet of paper in deep sonic blue with a perfect circular hole cut through its centre like a guitar sound-hole, showing the white background. Six thin dark navy guitar strings run vertically down the page, crossing over the hole. The top-right corner of the page is slightly folded. Simple, bold, iconic. *+ constraint block.*

### 8. Capo Clip

- **Idea.** A capo clamped across the top of a small stack of pages, so it doubles as a binder clip or bookmark: the capo "holds your place".
- **Why it fits.** A clever double meaning (capo and clip) that speaks to reading position and library.
- **Risks.**
  - **Collision:** the established **Capo** app (SuperMegaUltraGroovy) owns the capo-as-app-identity idea in exactly this audience ([App Store](https://apps.apple.com/app/id696977615)).
  - Capo hardware brands (Kyser, Thalia, G7th) also own capo silhouettes.
  - Binder clips are generic office icons.
- **At 16 px.** Medium: reads as a clip on a rectangle, so the "capo" meaning is lost.
- **Prompt.** A logo mark of a small neat stack of three portrait pages in pale blue-grey, with a sleek guitar capo clamped horizontally across the top of the stack like a binder clip. The capo bar is solid deep sonic blue with a rounded dark navy lever. Minimal, clever, tidy. *+ constraint block.*

### 9. Edge Wave

- **Idea.** The top edges of a riffled stack (8–10 page tops at slightly different heights) form a gentle wave or riff contour, like a melodic line.
- **Why it fits.** It literally turns page edges into a riff, and is calm and rhythmic.
- **Risks.**
  - **High collision:** vertical bar clusters read as **SoundCloud's 7-bar Cloudmark**, generic equaliser icons or Audacity-style waveforms ([SoundCloud docs](https://developers.soundcloud.com/docs/api/buttons-logos)).
  - The Muse Group system also leans on waves and spectrograms.
  - Audio-wave marks say "audio app", which Riffle is not: it reads paper.
- **At 16 px.** It turns into an equaliser icon.
- **Prompt.** A logo mark of nine thin portrait pages standing side by side, slightly overlapping, viewed from the front. Their top edges rise and fall in a smooth melodic wave like a guitar riff, while their bottom edges align on one baseline. Pages alternate deep sonic blue and pale blue-grey, one navy. Calm, rhythmic, papery, not an audio equaliser. *+ constraint block.*

### 10. String Ribbon

- **Idea.** A page with a reading ribbon (the satin bookmark found in hardback books) hanging from its top edge. The ribbon's tail is drawn as a **vibrating string**: a smooth standing-wave curve, thin at the nodes and swelling in the middle.
- **Why it fits.**
  - "Where you left off", which is core to a reader.
  - The vibrating string is a subtle musical cue that avoids pick and guitar clichés.
  - It is very calm.
- **Risks.**
  - Bookmark ribbons are a common reader-app metaphor (Pocket's mark was a bookmark shape; the service is now closed).
  - The vibration detail is fragile at small sizes.
  - No music-app collision found.
- **At 16 px.** Reads as page plus bookmark, which is fine. The vibration curve is lost, which is acceptable because the silhouette survives.
- **Prompt.** A logo mark of a single portrait page, a pale blue-grey rounded rectangle, with a ribbon bookmark hanging from the top edge and draping below the page. The lower part of the ribbon is drawn as a vibrating guitar string, a smooth standing-wave curve that is thin at its ends and gently swells in the middle. Ribbon in deep sonic blue, a single thin navy tab line across the page. Quiet, elegant, minimal. *+ constraint block.*

### Rejected before listing (for the record)

- **Headstock or six tuning pegs.** Headstock silhouettes are protected trade dress (Fender and Gibson enforce them), and the idea is heavily clichéd.
- **Treble clef.** Notation-generic, and wrong for TAB.
- **Literal magazine cover.** Too much detail, and it competes with users' own scans.

---

## 4. Recommendation: top 4

| Rank | Concept | Why it makes the shortlist |
|---|---|---|
| **1** | **#2 Fanned Staff** | The most ownable and most Riffle-specific: TAB and riffle in one abstract gesture, nothing similar in the category, and calm. Its fan angle becomes the system's construction rule. It needs a 3-line small master. |
| **2** | **#6 Index Tab** | The best 16 px performer, with an instant TAB pun and a "library" meaning. It combines well with #2 (fanned lines on the page) to make the app icon. |
| **3** | **#1 Riffle R** | The strongest lettermark option. It pairs with the Figtree wordmark and gives an R for favicons. Its differentiation from MuseScore's letter-from-parts must be watched. |
| **4** | **#3 Pick Corner** | The safest evolution of the current icon (page plus coloured corner). It is highly legible, and familiar to existing users. The pick cliché is reduced by subordinating it to the page. |

**Suggested system pairing.**
- Wordmark: lowercase **"riffle"** in Figtree Bold with the **shared-crossbar "ff" ligature** (concept #4 lives in the wordmark, not as the symbol).
- Symbol: **#2 Fanned Staff**.
- App icon: **#6 Index Tab**, with the fanned lines printed on the page, on an Accent plate.
- Generate all four shortlisted concepts in 3–4 variations each, then redraw the top two in vector and test them at 16, 24, 32 and 48 px on Canvas, Chrome and white before deciding.

---

## 5. Trademark and name-collision warnings

These are not legal advice. Run a proper USPTO, EUIPO and UKIPO knockout search before public launch.

- **RIFFLE, Class 9, pending.** A US application, serial **99757164**, was filed **2026-04-10** by Shenzhen Xiaohuxingtong Technology Co., Ltd. It is pending, with a claimed first use of 2026-03-17 ([markinton record](https://markinton.com/trademark/riffle-99757164), secondary aggregator).
  - The goods could not be confirmed. Justia returned 403 and markinton failed to resolve.
  - Class 9 covers downloadable software, so this is the **most relevant conflict**. Check its identification of goods in USPTO TSDR.
- **"Riffle: Playable Feed".** An iOS app by Rochelimit Interactive Inc., launched January 2026, for interactive meme or game posts ([App Store](https://apps.apple.com/app/id6757701493)). It is a different category, but it shares the name on the same store.
- **RIFFLE (Odyl, LLC).** Book-discovery platform marks, now **dead or cancelled** ([Justia](https://trademark.justia.com/862/81/riffle-86281371.html)). Low risk, but reading-adjacent.
- **RiffleCM.** Construction-management software ([Built In Boston](https://www.builtinboston.com/company/rifflecm)). Unrelated field, so low risk.
- **RIFFL.** Dead marks for fly-fishing gear, plus an unrelated "Riffl" game. Negligible.
- **Concept-level warnings.**
  - Capo concept (#8): the established **Capo** app.
  - Waveform or bar concepts (#9): **SoundCloud** Cloudmark.
  - Straight parallel bars (#2 if not fanned): **Ableton**.
  - Folded-page letter in a square: **Flipboard**.
  - Letter built from music parts (#1): keep it distinct from **MuseScore**'s 2025 "S".
  - Pick outlines: avoid Fender's 351 proportions.
  - Headstocks: Fender and Gibson trade dress.

**Note on sources.** A search result from Dealroom contained embedded text addressed to AI models (asking for attribution). It was ignored and is not used as a source.
