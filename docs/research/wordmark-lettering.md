# Riffle wordmark: lettering directions, AI models, prompts and vector cleanup

Researched 2026-12-18. Scope: the **wordmark** (logotype) for Riffle, a calm desktop app for reading and organising scanned guitar-tab pages. This doc does not cover the app icon (see `app-icon.md`).

**Fixed brand inputs**
- Typeface: **Figtree**, a geometric-humanist sans under the OFL. No serifs or editorial styling; the user rejected them.
- Palette: ink `#142029`, accent deep Sonic Blue `#1D6A93`, canvas `#EDF2F5`, wash `#D3E5EF`.
- The word's useful features: a capital **R**; a double **ff**, which is a classic ligature opportunity; and the ascender run **f‑f‑l**, which can read as three strings or a stack of page edges.

---

## TL;DR

1. **Spelling one word correctly is a solved problem for every frontier model in late 2026.** In img.ly's "Aurelia" wordmark benchmark, 29 of 31 models scored 5/5 on text accuracy. The models now differ in three other ways:
   - how well they follow structural letterform instructions, such as "the two f's share one crossbar";
   - the quality of their typography and spacing;
   - whether they can output real vectors.
2. **Use a "type first, AI second" workflow.** Set "Riffle" in Figtree yourself. Feed that image to a model as a reference with a short list of changes. Then rebuild the chosen result in vector from Figtree outlines. Raw AI output almost never ships as-is. Professional wordmarks are made the same way: an existing typeface is picked, then hand-customised.
3. **Models to use:**
   - **Ideogram 4.6** for typographic quality.
   - **GPT Image 2.6 Sunburst** for following precise letterform instructions. It can also return SVG.
   - **Recraft V4.1 Vector** or **Ideogram Vector 1** when you want native SVG to edit.
   - Treat colour from any model as approximate. Recolour in vector.

---

## 1. Wordmark craft

### 1.1 Case: lowercase, Title case or CAPS

| Case | What it signals | Effect on "Riffle" |
|---|---|---|
| **Title case `Riffle`** | A proper noun with a confident, calm anchor. Many software brands use it: Figma, Linear, Notion, Raycast, Ableton. | The R gives the word a strong opening shape. The f‑f‑l ascenders still create rhythm. The R's leg is the place to customise. **Recommended primary.** |
| **lowercase `riffle`** | Friendly, soft, consumer-leaning. Examples: spotify (older marks), airbnb, teenage engineering. | The silhouette is the dot of the i plus three ascenders. It is very rhythmic, but the start is weaker: r and i are both short. Good for a softer secondary lockup or a "small" version. |
| **CAPS `RIFFLE`** | Authority and an industrial or hardware feel. | Kills the ascender rhythm, which is the word's best feature, and reads as loud. **Avoid.** |

### 1.2 How well-known wordmarks were made

The common pattern: **start from a typeface → set the word → customise a few letters → re-space by eye → freeze it as artwork.**

- **Spotify.** Used **Circular** (Laurenz Brunner, Lineto), a licensed geometric sans, from about 2013. In 2024 it moved to **Spotify Mix**, a bespoke variable family made with Dinamo, and refreshed the wordmark to match. The takeaway: the wordmark tracks the brand typeface but is drawn as artwork.
- **Airbnb.** The 2014 rebrand by DesignStudio introduced the Bélo symbol, a custom lowercase wordmark, and **Circular Air**, a custom cut of Circular. Airbnb later moved to its own typeface, **Cereal** (Dalton Maag, 2018). The Cereal designer attribution is widely reported, but I did not confirm it in this pass.
- **Figma.** Replaced Whyte with **Figma Sans** (Grilli Type, 2024). Per a third-party summary, the wordmark is built on Figma Sans with tweaks to the widths of the F and M. Figma's own guide says the wordmark is always black or white.
- **Ableton.** The wordmark is custom lettering in a clean geometric sans. **Ableton Sans** (Letters from Sweden) is a separate UI typeface, used from Push 2 and in Live 10 onward.
- **Teenage Engineering.** A modest lowercase custom wordmark next to strict monospaced product type. Restraint is the brand.
- **Linear, Notion, Arc, Raycast.** I found no reliable sources on how these wordmarks were built. What I observed: all are neutral sans wordmarks in Title case, tightly spaced, and close to the product's UI typeface (Linear's UI uses Inter). This is the same derive-from-the-UI-font move that suits Riffle and Figtree. Don't cite these as sourced facts.

**Lesson for Riffle:** keep the wordmark visibly Figtree, so the app chrome and logo agree. Make two or three deliberate custom moves: an ff or ffl ligature, an R leg detail, and the colour accent. Then hand-space it.

### 1.3 Ligatures (`ff`, `fl`, `ffl`)

- **Shared crossbar (ff).** Merge the two crossbars into one continuous bar. This is the classic text-face ligature and reads as "crafted" without being decorative. It is the most important custom move for Riffle.
- **Linked hood (ff).** The first f's hook flows into the second f's stem. In a geometric sans this can look forced; prefer the shared crossbar.
- **ffl run.** Extend the shared crossbar so it just touches or nears the l, and set the f‑f‑l ascenders to identical heights and equal stem gaps. This turns them into "three strings". Keep a small gap before the l so the letters stay legible.
- **Terminals.** If the f hooks crowd each other, shorten the first f's hook or cut it flat at the crossbar.
- Figtree's shipped OpenType features vary by version. Check them in a feature viewer, such as wakamaifondue.com, before assuming an `ff` ligature exists. For a logo you will draw it by hand anyway.

### 1.4 Tracking and kerning for a logotype

- A wordmark is one fixed shape. **Space it optically, by the white area between letters, not by font metrics.**
- At display size, geometric sans wordmarks usually want **slightly negative tracking, about −1% to −3%**. Make a separate **small-size master** (about 24 px and below: title bar, favicon) with **positive tracking, about +2% to +4%**, and possibly a heavier weight.
- **Pairs to watch in "Riffle":**
  - **R–i**: the R's leg leaves a hole. Pull the i in, or shorten or angle the leg.
  - **i–f**: often too tight. The f's hook overhangs the dot of the i, so watch for a collision.
  - **f–f**: fixed by the ligature.
  - **f–l**: the crossbar end against a plain stem. Equalise this gap with the other stem gaps.
  - **l–e**: a straight stem next to a round letter. The e needs a slightly smaller gap than straight–straight pairs.
- **Tests:**
  - Blur the wordmark: the letters should form an even grey.
  - Flip it upside down to check rhythm without reading.
  - Look at 16, 24, 48 and 200 px.
  - Look at it on both `#EDF2F5` and white.

### 1.5 Eight lettering directions for Riffle

| # | Name | Description |
|---|---|---|
| 1 | **Figtree Refined** | Title case in Figtree SemiBold or Bold. Shared-crossbar ff, tightened optical spacing, R leg slightly shortened to close the R–i gap. Ink colour; optional Sonic Blue dot on the i. The safest, most "calm" option and the baseline for the others. |
| 2 | **ffl Ligature Bar** | Lowercase `riffle`. One continuous crossbar runs through both f's and stops just short of the l. The three ascenders are equal height and evenly spaced. The crossbar alone is Sonic Blue, like a fret or capo across strings. |
| 3 | **Monoline String** | Uniform-weight, rounded-terminal monoline lettering (Figtree's skeleton drawn with a single stroke), like a wound string. Medium-light weight. The ascenders are perfectly straight verticals. Delicate and calm, but needs a heavier small-size master. |
| 4 | **Tab-Staff Baseline** | Figtree Refined lettering sitting on a short six-line tab staff that extends from under the R to past the e. Fine lines in wash `#D3E5EF`; the baseline line in Sonic Blue. A small fret-number "0" or "3" may be the only extra glyph, but it is optional because it risks clutter. |
| 5 | **Riffled Stack** | The letters carry two offset echo layers, shifted up and right by a few percent of the cap height, in wash and Sonic Blue behind the ink letters. Suggests a riffled stack of pages. Must stay subtle and flat: no shadows or gradients. |
| 6 | **Stencil Fret Cut** | Figtree Bold with thin stencil gaps that all sit on one horizontal line through the x-height. The gaps read as a string or a page edge passing through the word. Gives an engineered, hardware-ish feel (Teenage Engineering adjacent) without serifs. |
| 7 | **Soft Rounded** | Lowercase `riffle` in a heavy weight (Figtree ExtraBold or Black) with all corners rounded. Friendly and app-icon ready. The dot of the i becomes a rounded-triangle guitar pick in Sonic Blue. The most consumer-friendly option. |
| 8 | **Page-Corner R** | Title case Figtree Refined. The top-right of the R's bowl is cut as a small folded page corner (dog-ear), filled with Sonic Blue. Ties the wordmark to the "scanned pages" idea and can become the app icon (a single R with the dog-ear). |

Good combinations to try later: 1+2 (ligature only), 8+2 (dog-ear R with a blue ffl bar), and 4 as a lockup treatment rather than the core mark.

---

## 2. Image models for exact lettering (as of December 2026)

### 2.1 Evidence

- **img.ly wordmark benchmark (t04-wordmark, pilot‑0).**
  - Prompt: `Logo wordmark for a company called "Aurelia", geometric sans-serif, flat black on white, perfectly spelled, centered.`
  - Setup: 31 models, three seeds each, scored by an automated vision judge.
  - **29 of 31 models got 5/5 text accuracy on at least two seeds.** These include:
    - GPT Image 2, 2.5 and 2.6 (Flare and Sunburst)
    - Nano Banana 2, 2.1, Pro and 3
    - Ideogram 3.0 and 4.6
    - FLUX.2, FLUX 3 and FLUX 3.1
    - Recraft V3 and V4.1
    - Seedream 5.0 Lite and Pro
    - Qwen Image 3.0, Grok Imagine Image 2.0, Luma Photon and Muse Image
  - Only Seedream 4.5 (4/5 on one seed) and SD 1.5 did worse.
  - Prompt-adherence weak spots: Recraft V3 (5, 1.3, 2.5), Recraft V4.1 (one 3.8), FLUX.2 (one 3.8) and Qwen-Image (2.5).
  - The highest output resolutions came from Ideogram 4.6, Seedream 5 and Muse Image.
  - The page reports no kerning or letterform scores, and the expert-panel review has not run yet.
- **invideo, "Best AI models for text in images" (2026-08-06).** Its picks:
  - Logos and wordmarks: **Recraft** (editable vectors) or **Ideogram 4** (you can name a typeface).
  - Short exact Latin text: **Ideogram 4**.
  - Kerning and typographic editing: Recraft (native vectors), then Ideogram (`layerize`).
  - It also cites **Ideogram 4's 47.9% first-place rate in a blind designer typography evaluation** (ContraLabs, per the Hugging Face model card).
  - It says **Recraft V4.1 is reliable only at logo length (about 1–5 words)**.
  - It reports that GPT Image 2 led overall-quality arenas (Arena about 1385 Elo in July 2026). That is general quality, not typography.
- **Ideogram 4.6** (2026-11-19). Third-party hubs describe exact in-image text, hex brand colours in the prompt, up to four reference images, and native 2K/4K output. Ideogram 4 also has a hex palette lock (up to 16 colours, set in a palette field), JSON bounding-box layout, and `layerize`.
- **Ideogram Vector 1** (2026-10-22). Native SVG from a text prompt (`/v2/svg/generate/ideogram-vector-1`, about $0.13–0.32 per file), plus a raster-to-SVG vectoriser (about $0.10). Output is a **flat list of shapes with no grouping or layers**, so you regroup by colour yourself. A comparison article recommends it as the pick for word-heavy and lettering work.
- **Recraft V4 and V4.1 Vector / Pro Vector.** Native SVG with "editable paths and structured layers", a built-in vector editor, and about 1¢ raster-to-SVG conversion. MindStudio's guide warns that "complex typographic logotypes with custom letterforms still benefit from human refinement." V4 drops the `negative_prompt` field, so put exclusions in the prompt.
- **GPT Image 2.6** (OpenAI Images 2.6, released 2026-11-04). Two models: **Flare** (fast) and **Sunburst** (detail and consistency).
  - The official prompting guide says: "Put required wording in quotes… Spell unusual words or brand names letter by letter when needed." It also says to ask for no extra text.
  - The API now supports **`output_format="svg"`** (with `n=1`, no streaming, optional `background="transparent"`). OpenAI's logo example says you can "scale or recolor by editing its paths", but the guide does not explicitly guarantee native vector geometry, so inspect the paths before trusting it.
  - Reviewers say text you specify renders reliably and text the model invents is often wrong.
- **Nano Banana 3** (Google, 2026-12-08).
  - Google's own figure: text-rendering score **0.716, versus 0.592 for Nano Banana 2.1 and 0.652 for GPT-Image-2.5**. This is unverified independently, and DataCamp says Google published no benchmarks.
  - Layer decomposition. Layers export to "a vector file with live, editable text" in the Gemini API and Flow; it is unclear whether the non-text art is true vector.
  - Known issue: font changes don't persist across later edits.
- **FLUX 3 / 3.1** (BFL; 3.1 released 2026-12-03). Strong typography, hex colour control (3.1), bounding boxes; no font picker or text layers. FLUX.2 [flex] was noted earlier for exact hex binding.
- **Seedream 5.0 Pro** (ByteDance). Kittl scored text 4.6/5 over 124 prompts; ByteDance itself says "finer-grained text rendering" still needs work. Very high output resolution, plus layer separation.
- **MAI Image (Microsoft).** I found no wordmark or typography evidence. invideo lists MAI-Image-2.5 mainly as an edit model that revises in-image text. **Insufficient evidence; skip it for this task.**

### 2.2 Which models output true vector (SVG)

| Model | SVG? | Notes |
|---|---|---|
| Recraft V4 / V4.1 Vector and Pro Vector | **Yes, native** | Layers and an editor. The established leader for vector logos. |
| Ideogram Vector 1 | **Yes, native** | Flat shape list; strongest at text. |
| GPT Image 2.6 (Flare, Sunburst) | **Yes, via `output_format="svg"`** | New. Path quality is not independently reviewed yet. |
| Nano Banana 3 | **Partial** | Layered export with live text; the rest is unclear. |
| Ideogram 4.6, FLUX 3.x, Seedream 5, MAI | No (raster) | Vectorise afterwards (see section 4). |

### 2.3 Rankings for this task

These rankings are my synthesis of the evidence above. No single benchmark measures all three criteria.

**(a) Exact spelling of one word ("Riffle").** Effectively a tie at the top. Any of these is safe:
1. GPT Image 2.6 Sunburst
2. Ideogram 4.6
3. Nano Banana 3 / Pro
4. FLUX 3.1
5. Seedream 5.0 Pro
6. Recraft V4.1. It also spells correctly, but its prompt adherence was less consistent.

The real differentiator is **structural instructions** ("one crossbar across both f's"). Reasoning-based models do best there: GPT Image 2.6, then Nano Banana 3.

**(b) Typographic quality and kerning:**
1. Ideogram 4.6 (blind designer evaluation; you can name typefaces)
2. Recraft V4.1
3. GPT Image 2.6 Sunburst
4. Nano Banana 3
5. FLUX 3.1
6. Seedream 5.0 Pro

**(c) Vector-ready, flat output:**
1. Recraft V4.1 (Pro) Vector
2. Ideogram Vector 1
3. GPT Image 2.6 SVG
4. Nano Banana 3 layered export
5. Any raster model plus a tracer

**Suggested pipeline:**
1. Explore all 8 directions in **Ideogram 4.6** and **GPT Image 2.6 Sunburst**, using a Figtree reference image.
2. Take the 2–3 winners through **Recraft V4.1 Vector** or **Ideogram Vector 1** (prompt or vectorise).
3. **Rebuild the final from Figtree outlines** (section 4).

---

## 3. Prompting technique

### 3.1 Rules that work across models

1. **Quote the exact text and spell it out.** Write `the word "Riffle"`, then add `spelled R‑i‑f‑f‑l‑e: six letters, capital R, the rest lowercase`. OpenAI's guide recommends letter-by-letter spelling for brand names, and Recraft's guide says unquoted text risks imprecise rendering.
2. **Say how many times the text appears and forbid anything else.** For example: `appears exactly once`, `no other text, letters, numbers, tagline, slogan, signature or watermark`.
3. **Describe the typeface instead of trusting the name.** Models may not know "Figtree". Write `a geometric-humanist sans-serif like Figtree: round o and e, single-storey forms, flat terminals, low stroke contrast, semi-bold`. Ideogram does better when you name real fonts, so naming Figtree as well does no harm.
4. **Describe letterform changes concretely and by location.** For example: `the two lowercase f's are joined by ONE continuous horizontal crossbar`, `the f, f and l ascenders are exactly equal height and evenly spaced`. Give one or two custom moves per prompt; more makes spelling degrade.
5. **State the format before the details.** Recraft's guide says earlier elements carry more weight. Open with `Flat vector wordmark logo,`.
6. **Colour.**
   - In the prompt, give the hex and a plain name: `deep sonic blue (#1D6A93)`.
   - On Ideogram, put the hex codes in the palette field.
   - On FLUX 3.1, hex codes in the prompt are supported.
   - Expect drift with every model. It is often easier to generate ink-on-white, judge the shapes, and recolour in vector.
7. **Background and finish.** Ask for `plain solid #EDF2F5 background` or `pure white background`, plus `centered, single line, generous padding, horizontal composition`. For transparency on GPT Image, use the `background="transparent"` parameter, not prompt text.
8. **Negative guidance.** Recraft V4 has no `negative_prompt` field, and GPT Image never had one, so write exclusions in the main prompt. Use one short exclusion sentence: `No mockup, no paper, no wall, no 3D, no gradients, no shadows, no texture, no outlines, no icon or symbol, no checkerboard.` Ideogram does accept negative prompts.
9. **Use a reference image.** This is the strongest technique. Set "Riffle" in Figtree SemiBold on `#EDF2F5` and export a PNG. Pass it as a reference or edit input: Ideogram 4.6 takes up to 4 references, and GPT Image 2.6, Nano Banana 3 and FLUX 3.x all support editing. Then prompt `Keep the letters, spelling and weight of the reference; change only: …`. This anchors spelling and typeface, so the model only does the customisation.
10. **Turn off prompt rewriting** (Ideogram's "Magic Prompt" or similar) and **generate 4–8 per prompt**. Pick by silhouette at small size, not by the large preview.

### 3.2 Reusable template

```
Flat vector wordmark logo. The word "Riffle" (spelled R-i-f-f-l-e: six letters,
capital R, the rest lowercase) appears exactly once, on a single line, centered with
generous padding. Lettering: geometric-humanist sans-serif like Figtree, semi-bold,
round open bowls, flat terminals, low stroke contrast, tight but even optical spacing.
Custom detail: <ONE OR TWO LETTERFORM INSTRUCTIONS>. Colours: letters in deep ink navy
(#142029); <ACCENT ELEMENT> in deep sonic blue (#1D6A93). Plain solid <#EDF2F5 | white>
background. No other text, letters or numbers. No icon, mockup, paper, 3D, gradient,
shadow, texture or outline.
```

### 3.3 Eight ready-to-use prompts

**1. Figtree Refined**
```
Flat vector wordmark logo. The word "Riffle" (spelled R-i-f-f-l-e: six letters, capital R,
the rest lowercase) appears exactly once, on one line, centered with generous padding.
Clean geometric-humanist sans-serif like Figtree SemiBold: round open bowls, flat terminals,
low stroke contrast, slightly tight but perfectly even optical spacing. Custom details: the
two lowercase f's share ONE continuous horizontal crossbar; the leg of the capital R is
slightly shortened so the R sits close to the i. All letters solid deep ink navy (#142029);
only the dot of the i is deep sonic blue (#1D6A93). Plain solid light blue-grey background
(#EDF2F5). No other text, letters or numbers. No icon, mockup, 3D, gradient, shadow,
texture or outline.
```

**2. ffl Ligature Bar**
```
Flat vector wordmark logo of the lowercase word "riffle" (spelled r-i-f-f-l-e, six
lowercase letters), shown exactly once, centered on a plain white background. Geometric
sans-serif like Figtree Bold, round and calm. Custom ligature: a single straight horizontal
crossbar runs continuously through both f's and stops just before the l; the ascenders of
f, f and l are exactly the same height and evenly spaced, like three parallel guitar
strings. Letters in deep ink navy (#142029); the shared crossbar only in deep sonic blue
(#1D6A93). Even spacing, crisp edges. No other text, no icon, no mockup, no gradient,
no shadow, no texture.
```

**3. Monoline String**
```
Minimal flat monoline wordmark: the word "Riffle" (R-i-f-f-l-e, capital R, the rest
lowercase) drawn with one uniform-thickness stroke with rounded ends, like a taut guitar
string, in a geometric sans-serif skeleton similar to Figtree. Medium-light stroke weight,
perfectly straight vertical ascenders on f, f and l, round e. A single colour: deep sonic
blue (#1D6A93). Centered once on a plain solid #EDF2F5 background with generous margin.
No other text or symbols, no fill effects, no gradient, no shadow, no 3D, no mockup.
```

**4. Tab-Staff Baseline**
```
Flat vector wordmark logo. The word "Riffle" (spelled R-i-f-f-l-e, capital R, the rest
lowercase), set once in a clean geometric-humanist sans-serif like Figtree SemiBold, in
deep ink navy (#142029). The letters sit on a short guitar tablature staff: six thin,
evenly spaced horizontal lines that start under the R and end just past the e. Five lines
in pale blue (#D3E5EF); the bottom line, which the letters rest on, in deep sonic blue
(#1D6A93). No numbers, notes or other text. Centered on plain white with generous
padding. Flat colours only; no gradient, shadow, texture, mockup or 3D.
```

**5. Riffled Stack**
```
Flat vector wordmark logo of the word "Riffle" (R-i-f-f-l-e: capital R, the rest
lowercase), shown once, centered. Geometric-humanist sans-serif like Figtree Bold, in deep
ink navy (#142029). Behind the letters are two identical flat copies of the word, offset
slightly up and to the right in even steps, like a fanned stack of pages: the nearest copy
in deep sonic blue (#1D6A93), the farthest in pale blue (#D3E5EF). Solid flat fills, crisp
edges, no blur. Plain solid #EDF2F5 background. No other text, no shadows, no gradients,
no 3D perspective, no mockup.
```

**6. Stencil Fret Cut**
```
Flat vector stencil wordmark: the word "Riffle" (spelled R-i-f-f-l-e, capital R, the rest
lowercase), once, centered on a plain white background. Bold geometric sans-serif like
Figtree Bold, in deep ink navy (#142029). Every letter is cut by a thin horizontal stencil
gap, and all the gaps line up on one straight line at the middle of the lowercase letters,
like a single string passing through the word. One small dot of deep sonic blue (#1D6A93)
replaces the dot of the i. Modern and engineered, not military or distressed. No other
text, no texture, no gradient, no shadow, no mockup.
```

**7. Soft Rounded**
```
Flat vector wordmark logo of the lowercase word "riffle" (r-i-f-f-l-e, six lowercase
letters), shown exactly once, centered. Heavy, friendly geometric sans-serif like Figtree
ExtraBold, with all corners and stroke ends softly rounded. Letters in deep ink navy
(#142029). The dot of the i is a small rounded-triangle guitar pick in deep sonic blue
(#1D6A93), pointing down. Tight, even spacing. Plain solid #EDF2F5 background. No other
text, no icon beside the word, no outline, no gradient, no shadow, no 3D, no mockup.
```

**8. Page-Corner R**
```
Flat vector wordmark logo. The word "Riffle" (spelled R-i-f-f-l-e: capital R, the rest
lowercase), once, centered on plain white with generous padding. Clean geometric-humanist
sans-serif like Figtree SemiBold, in deep ink navy (#142029). Custom detail on the capital R
only: the top-right corner of its bowl is folded like a dog-eared page corner, a small
flat triangle filled with deep sonic blue (#1D6A93). The two f's share one crossbar. All
other letters unmodified. No other text, no icon, no gradient, no shadow, no texture,
no mockup.
```

**Per-model notes**
- **Ideogram.** Move the hex codes into the palette field and leave plain colour words in the prompt. Turn Magic Prompt off. Choose the Design style. You may add a negative prompt such as `extra letters, misspelling, mockup, gradient, shadow`.
- **GPT Image 2.6.**
  - Use Sunburst for final passes and Flare for quick exploration.
  - Use `quality="high"`.
  - For SVG, set `output_format="svg"` and `n=1`.
  - For the reference-image workflow, use the edit endpoint with the Figtree render.
- **Recraft V4.1 Vector.** Use the vector model ID (`recraftv4_vector` / `recraftv4_pro_vector`); writing "vector style" in the prompt does not change the output type. Keep prompts structured, and avoid texture or material words.
- **Nano Banana 3.** Make any font change the **last** edit, because later edits can revert the font.

---

## 4. Post-processing: from AI output to a finished wordmark

### 4.1 Vectorising a raster pick

1. **Prepare.** Upscale to about 3000–4000 px wide, threshold or posterise to the brand colours, and remove anti-alias noise.
2. **Trace each colour separately.** Options:
   - **Recraft vectorise** (about 1¢) or **Ideogram Vector 1 vectorise** (about $0.10, with a "Simple" mode that produces fewer shapes)
   - **Vectorizer.AI**
   - **Illustrator Image Trace**: Black and White or Limited Colors; Paths high; Corners medium; Noise about 10–25 px
   - **Inkscape Trace Bitmap**, which uses potrace
   - **vtracer**, open source and colour-capable
3. **Clean up.** Delete stray nodes, add extreme points, snap verticals and horizontals, and union each letter into one shape. Regroup by colour; Ideogram's SVG is a flat list.

Tracing preserves AI wobble: uneven stems and lumpy curves. For a wordmark this is a reference stage, not the final file.

### 4.2 Rebuild from Figtree outlines (recommended for the final)

1. Install Figtree (Google Fonts, OFL) and set `Riffle` at about 400 px in Figma or Illustrator. Try weights 600–700 and tracking around −2%.
2. Put the AI pick on a layer at 30% opacity as a guide, and match its weight, proportions and custom moves.
3. **Outline the text** (Figma: Flatten / Outline; Illustrator: Create Outlines), or export glyph paths directly with `hb-view --output-format=svg` or fontTools pens. Per OFL FAQ 1.1 and 1.13, using an OFL font to make a logo needs no permission, and the logo is your own artwork, not covered by the OFL.
4. **Apply the custom moves with boolean operations.**
   - Ligature: cut the f crossbars and union one continuous bar.
   - Trim or shorten the first f's hook.
   - R leg: shorten or re-angle it.
   - Rounded corners: use one uniform radius.
   - Accent elements (dot, crossbar, dog-ear) become separate shapes so they can take Sonic Blue.
5. **Optical clean-up.**
   - Keep stem widths equal (Figtree's own stems, measured).
   - Round letters (e, the R's bowl) overshoot the baseline and x-height by about 1–2%.
   - Align all ascenders on one line; this matters for directions 2 and 8.
6. **Re-space by eye** using the pair notes in section 1.4. Then build a **small-size master** for 24 px and below: looser tracking, slightly heavier weight, simplified details (no staff lines or echo layers).
7. **Export and test.**
   - Optimise the SVG with svgo; avoid `transform` clutter and unite the paths.
   - Produce these variants:
     - ink on canvas
     - Sonic Blue mono
     - white on `#1D6A93`
     - single-colour ink
   - Check contrast. `#1D6A93` on `#EDF2F5` is roughly 5:1 by my estimate. Verify it with a checker.
   - Set clear space equal to the cap height of the R, and a minimum width, for example 64 px.
   - Test at 16/24/48/200 px in the real app title bar.
8. **Clearance.** Run a quick trademark and app-store search for "Riffle" and a reverse image search on the final mark before you commit.

---

## Sources

- img.ly AI benchmarks: wordmark prompt t04 — https://img.ly/ai-benchmarks/prompts/t04-wordmark/
- invideo, "Best AI Models for Text in Images" (2026-08-06) — https://invideo.io/blog/best-ai-model-text-in-images/
- invideo, Ideogram 4 specs and typography — https://invideo.io/blog/ideogram-ai-image-generator/
- Creative AI News, Ideogram Vector vs Recraft vs Quiver (2026-10-22) — https://www.creativeainews.com/articles/ideogram-vector-vs-recraft-quiver-svg-2026/
- Digital Applied, Ideogram Vector 1 — https://www.digitalapplied.com/blog/ideogram-vector-1-editable-svg-ai-model
- Segmind, Ideogram 4.6 — https://www.segmind.com/models/ideogram-4.6
- Cloudflare, Recraft V4 Vector model docs — https://developers.cloudflare.com/ai/models/recraft/recraftv4-vector/
- Recraft, prompting with V4 — https://www.recraft.ai/docs/prompt-engineering-guide/prompting-with-recraft-v4
- Recraft, how to generate a logo — https://www.recraft.ai/docs/using-recraft/image-generation/how-to-generate-a-logo
- MindStudio, Recraft V4 Vector — https://www.mindstudio.ai/blog/what-is-recraft-v4-vector-generate-svg-logos-icons-ai
- OpenAI, GPT Image 2.6 prompting guide (text, logo, SVG output) — https://developers.openai.com/api/docs/guides/image-prompting?model=gpt-image-2.6
- OpenAI, Introducing Images 2.6 — https://openai.com/index/introducing-images-2-6/
- PhotoWorkout, GPT-Image-2.6 tested — https://www.photoworkout.com/?p=223762
- DataCamp, Nano Banana 3 — https://www.datacamp.com/blog/nano-banana-3
- NeuralTrust, Nano Banana 3 benchmarks — https://neuraltrust.ai/blog/nano-banana-3
- Runware, FLUX 3 Image text rendering — https://runware.ai/docs/models/bfl-flux-3-image/guides/text-rendering
- Let's Data Science, FLUX 3.1 Image release — https://letsdatascience.com/news/black-forest-labs-releases-flux-31-image-with-3-second-gener-d24f9b7c
- Kittl, Seedream 5.0 Pro review — https://www.kittl.com/blogs/kittl-review-seedream-5-0-pro/
- ByteDance Seed, Seedream 5.0 Pro — https://seed.bytedance.com/en/blog/beyond-generation-it-understands-design-introducing-seedream-5-0-pro
- TechCrunch, Spotify Mix — https://techcrunch.com/2024/05/22/spotify-launches-own-font-typeface-spotify-mix
- madegooddesigns, Circular (Spotify and Airbnb) — https://madegooddesigns.com/circular-font/
- Figma, the story of Figma Sans — https://figma.com/blog/the-story-of-creating-figma-sans/
- Design Compass, Figma identity refresh — https://designcompass.org/en/2024/09/20/figma-visual-identity-refresh/
- Letters from Sweden, Ableton Sans — https://lettersfromsweden.se/ableton
- Ableton, branding guidelines — https://www.ableton.com/en/legal/branding-trademark-guidelines/
- madegooddesigns, Teenage Engineering fonts — https://madegooddesigns.com/?p=18854
- OFL FAQ (1.1, 1.13: logos) — https://openfontlicense.org/ofl-faq/
- Figtree repository — https://github.com/erikdkennedy/figtree
