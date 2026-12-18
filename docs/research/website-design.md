# Website and README design research: the Riffle download page

Research date: 2026-12-18. Scope: UI/UX and visual design for Riffle's one-page download site (`site/index.html`, GitHub Pages) and its GitHub README. Riffle is a free Windows app that opens, organises, reads and prints scanned guitar tabs, including the 1990s Ulead iPhoto Plus fax files (`.001`/`.dcx`/`.sci`/`.fax`) that modern software can't open. The audience is guitarists with folders of old scanned tab magazines. Many are older and not technical, and they use a mouse.

Brand constraints come from `docs/design/DESIGN.md` §5: Figtree, Sonic Blue `#1D6A93` on cool light greys (`#EDF2F5` canvas, `#142029` text), and a light theme only. There are no serif headings, no beige and no dark themes. Music-magazine and music-brand visual research is already in `docs/research/visual-language.md` and is not repeated here.

**Evidence labels.**
- **[research]**: a usability study, for example from NN/g.
- **[standard]**: W3C/WCAG, or platform documentation from Microsoft or GitHub.
- **[observed]**: what a well-regarded product page actually does (fetched 2026-12-18).
- **[convention]**: common industry practice or a vendor/blog claim, which is weaker evidence.

All contrast ratios were computed with the WCAG 2.x relative-luminance formula.

---

## Part A: Recommendations

### A0. The ten decisions that matter most

1. **Name the problem in the H1 and subhead.** The current H1, "Your guitar tabs, finally in one calm place", could describe any PDF app. Riffle's unique hook is old scanned tabs, and especially fax files that nothing else opens. Today the fax formats appear only in a chip halfway down the page. Users spend about 57% of viewing time above the fold [research], so the hook has to be there.
2. **Make the hero image a real product screenshot showing a real-looking scanned tab page.** Do not use an illustration there. NN/g found that users scrutinise product images and ignore decorative ones [research]. Use AI-generated art only around the product: social cards, the problem section, and backdrops.
3. **Use one primary CTA: "Download for Windows".** Put a factual meta line under it: version, size, Windows 10/11, free, no administrator password. VLC (version, OS and MB next to the button) and IrfanView (version and "just 8 MB") do this [observed]. Change the secondary CTA from "All releases" (a developer path) to "See how it works ↓".
4. **Add a short problem section straight after the hero.** It should hold three recognisable pains in the reader's own words. Evil Martians' study of 100+ dev-tool pages found that problem-oriented feature storytelling works best for early-stage products [convention, large sample].
5. **Treat SmartScreen as part of the install flow, not a footnote.** Show an annotated screenshot of the real dialog with **More info** and then **Run anyway**. Explain why in one plain sentence and offer the SHA-256. Add an FAQ entry for Windows 11 Smart App Control, which blocks unsigned files outright [standard]. In the long run, sign the installer or ship through the Microsoft Store; see A2.8.
6. **Size for older eyes.** Body text 18 px, small text no smaller than 15 px, buttons at least 48 px tall (56 px for the primary CTA), and a visible focus ring. NN/g's research on users 65+ calls for larger text and larger click targets [research]. WCAG 2.2 sets 24×24 px as the floor [standard].
7. **Keep screenshots flat and legible.** Don't tilt them, don't put them in laptop mockups and don't fade their edges. Crop to the part that matters and add 2× detail crops. Use a 10 px radius, a 1 px hairline and a soft cool shadow (see A2.3).
8. **Add no motion by default.** Guard the existing `scroll-behavior: smooth` with `prefers-reduced-motion`. If you add a demo clip, it must not autoplay, or it must have a visible pause control.
9. **Don't offer a Windows download to phones.** Most forum and Facebook-group traffic arrives on a phone. Show "Riffle is a Windows app. Send yourself the link" with **Copy link** and **Email me the link** (a `mailto:` link, so no backend is needed).
10. **Fix the README for both audiences.** At the top, guitarists get the logo, a problem tagline, a big download button image, one screenshot, and features. Below a clear "For developers" heading, developers get the build and workspace details. Provide a dark-mode variant of the logo with `<picture>`, because many GitHub visitors use GitHub's dark theme [standard].

### A1. Page structure, section by section

**Global copy rules**
- Write plain English at about a US grade 6–8 reading level. Use short sentences (20 words or fewer), "you" and "your", and verbs first.
- Use the words guitarists use: "tabs", "tab books", "magazine pages", "scans", "that old scanner software". Name the fax formats only after saying what they are in human terms, for example: "the `.001` files your 1990s scanner software made".
- Front-load headings and bullets with the information-carrying word, because readers scan the left edge and the headings (F-pattern and layer-cake scanning) [research].
- Bold a lead-in phrase on each bullet, as VLC does with "**Plays everything** …" [observed].
- Don't fake social proof. There are no download counts or testimonials yet, so use factual trust signals instead: free, open source (Apache-2.0), no account, no ads, no admin password, uninstalls from Settings. Fake reviews are illegal under the FTC rule in force since October 2024 [convention, source cites the FTC].
- Spelling: the site already uses British spelling ("favourites", "Licences"), so stay consistent.
- Mixing feature promises with mechanics erodes trust. Say only what the app does today.

| # | Section | What it must achieve | Content and copy guidance | Length |
|---|---|---|---|---|
| 1 | **Top bar** | Orientation, plus a route to download from anywhere | Logo (links to top). Links: How it works, Install, FAQ, GitHub. Keep 2–3 links visible on mobile; don't hide the whole nav, as the current CSS does under 860 px. | 1 line |
| 2 | **Hero** | In 5 seconds, show what it is, who it's for and that it's free for Windows, and give the download | **H1 options:** (a) "Open and read your old scanned guitar tabs." (b) "Your old tab scans, readable again." (c) "The tab scans nothing else will open." **Subhead (≤ 35 words):** "Riffle is a free Windows app for folders of scanned guitar tabs. It opens PDFs, pictures and the 1990s fax files (.001, .dcx, .sci, .fax) from Ulead iPhoto Plus, and lets you browse, read and print them." **Primary CTA:** "Download for Windows". **Meta line (15–16 px):** "Free · Version 1.2 · 14 MB · Windows 10 and 11 · no administrator password". **Secondary:** text link "See how it works ↓". **Trust row (optional, small):** "Open source · No account · No ads". **Visual:** screenshot of the reader showing a two-page spread of a demo tab (see A2.3). | H1 ≤ 8 words; subhead ≤ 35 words |
| 3 | **Problem: "Sound familiar?"** | Recognition, so the visitor thinks "that's me" | Three short cards, each with a Lucide icon and one sentence: (1) "Double-click an old `.001` file and Windows just asks what to open it with." (2) "Hundreds of scanned pages, in folders named `SCAN0042`." (3) "Pages scanned upside down, with thick black borders." End with one sentence: "Riffle fixes all three." Optionally use AI illustration B here (A3). | 3 × 1 sentence |
| 4 | **How it works (3 steps)** | Shows the effort is tiny | 1. **Install** (one minute, no admin password). 2. **Point it at your tab folder** (it finds every page, and nothing is moved or changed). 3. **Read or print** (one page, two pages, or scrolling). Use numbered circles in accent. Each step gets a heading of 1–3 words and a sentence of 12 words or fewer. | ~40 words |
| 5 | **Features** (alternating rows, screenshot plus copy) | Proof, through product images users actually look at | Keep the current four rows: Browse / Four ways to read / Old scans cleaned up / Print or save. Each row has an H3 of 6 words or fewer that starts with the benefit noun, 1–2 sentences, and up to 3 bullets with bold lead-ins. Put **before/after** for scan cleanup as two static images side by side with "Before" and "After" labels. Avoid a drag slider, which is hard for older mouse users. Fold the "screenshots" section in here; a separate gallery isn't needed. | ≤ 60 words per row |
| 6 | **File formats ("Will it open my files?")** | Answers the #1 question for the core niche | A short table with columns *What you have / File endings / Opens in Riffle?* Rows: PDF; pictures (PNG, JPEG, TIFF, GIF, BMP, WebP); Ulead iPhoto Plus fax pages (.001, .002 …, which form one document); SciFAX (.sci); Intel DCX (.dcx); G3 fax (.fax). Add one line: "Not sure? Try it. Riffle never changes your files." Keep the chips for compact display on mobile. | Table of 6 rows |
| 7 | **Install, including SmartScreen** | Gets a nervous, non-technical user through an unsigned installer | Three steps (as now), then a **"If Windows warns you"** panel with **two annotated screenshots** of the real dialogs: (1) the blue "Windows protected your PC" box with the **More info** link circled, and (2) the expanded box with **Run anyway** circled. Copy: "Riffle is new and made by one person, so it doesn't yet have the paid certificate Windows looks for. Windows shows this warning for every new app like this. Click **More info**, then **Run anyway**." Then a small, collapsible "Check the download" line with the SHA-256 (already published with each release) and a link to the release page. Don't call the warning "a false positive" or "nothing to worry about", which sounds evasive. Explain the reason and let the user decide. Microsoft itself advises telling early users to expect the prompt and to verify the source [standard]. | ~80 words + 2 images |
| 8 | **FAQ** (accordion) | Removes the last objections | 6–8 real questions, each heading the literal question: Is it really free? / Is it safe? Why does Windows warn me? / My PC says "Smart App Control blocked" — what now? / Will it change or move my files? / Does it work on Mac or my phone? / Which tab files does it open? / Can I print a song as one PDF? / How do I uninstall it? / Who makes it? Answers ≤ 3 sentences. Make the whole question row clickable, show a +/– or chevron, allow several open at once, and keep nothing critical only inside a collapsed panel (the SmartScreen steps stay visible in section 7) [research]. Use native `<details>/<summary>`, so it works without JS and with the keyboard. | ≤ 300 words |
| 9 | **Final CTA band** | A second chance to convert after the scroll | A full-width band in accent `#1D6A93` with white text (5.94:1). One sentence ("Give your old tabs a second life.") and the same download button inverted (white button, accent text). This is the pattern most dev-tool pages end on [convention]. | 1 line + button |
| 10 | **Footer** | Trust and housekeeping | "Free and open source (Apache-2.0)" · Source · Releases · Report a problem · Privacy ("Riffle doesn't collect anything. It only checks GitHub for updates.", but only if that's accurate) · the credit "Figtree font by Erik Kennedy". The legal/security links in Obsidian's and VLC's footers are the model [observed]. | 2 lines |

Optional, later: a 20–30 s screen recording of "double-click a `.001`, and it opens". Show it as a poster image with a play button: no autoplay, captions not needed because there's no speech, and an `aria-label` on the control.

### A2. Visual guidance

#### A2.1 Hero composition
- **Layout:** keep text left, image right (the current 5fr/7fr grid) on desktop. It suits a left-to-right F-scan, and the H1 is read before the image. Evil Martians found most dev-tool heroes are centred, but those audiences differ [convention]. For an older, reading-first audience, left-aligned text blocks are easier to read than centred multi-line text.
- **Image:** use a real **reader** screenshot (two-page spread) rather than the library grid. A guitarist recognises a tab page instantly, while a grid of thumbnails reads as "file manager". Use pages from `demo/` (original tabs) or public-domain material only. **Don't put scans of real copyrighted magazine pages on the public website or in the README.**
- **Hint at the niche in the image:** a small file-name chip overlapping the screenshot's corner, such as "`BLACKBRD.001` — fax page, 1997", in Figtree 14–15 px on `#F8FAFC` with a hairline. This is built in HTML, not baked into the image.
- **Stage:** place the screenshot on a soft panel (`#E2EAF0` or the wash `#D3E5EF`, radius 16 px), offset so it overhangs the panel's edge by 24–32 px. This gives depth without device frames. Optional AI backdrop A (fanned paper) at 8–12% visual weight behind it.

#### A2.2 Typography (Figtree; self-hosted woff2 for weights 400, 600 and 800 only)

| Role | Desktop | Mobile | Weight / line-height / notes |
|---|---|---|---|
| H1 (display) | 60 px (`clamp(38px, 5.2vw, 60px)`) | 38 px | 800 / 1.08, −0.01em tracking, max ~16ch |
| H2 | 38 px | 30 px | 800 / 1.15 |
| H3 | 24 px | 21 px | 700 / 1.25 |
| Lede / subhead | 21 px | 19 px | 400 / 1.5, colour text-2 `#465663` (6.72:1) |
| Body | 18 px | 18 px | 400 / 1.6, measure ≤ 65–70ch |
| Meta / small | 16 px | 15 px | 400–600; **never below 15 px** (the current site uses 14 px) |
| Button label | 18 px | 18 px | 700 |
| Code / file names | 0.92em Consolas/Menlo | same | On `#E2EAF0` with a 4 px radius |

The scale ratio is about 1.25–1.33 (major third to perfect fourth). Use tabular figures in version and size strings (`font-variant-numeric: tabular-nums`), matching the app. No serif anywhere, including pull-quotes.

#### A2.3 Image treatment
- **Screenshots:** capture at 2× (HiDPI) and display at 50%. Don't stretch them. Crop to the meaningful region; the whole window isn't needed for every feature row. Use the app's own title bar as the "frame", with **no laptop or monitor mockups**. MuseScore puts its app in a laptop [observed], but frames shrink the UI and add pixels without adding information.
- **No perspective tilt, 3D rotation or masked fade-outs.** These reduce legibility of fine tab lines, which are this product's whole point. `visual-language.md` §2 also notes that tab pages are dense, fine-lined content that the chrome must never compete with.
- **Treatment tokens:** `border-radius: 10px` (the app's card radius) · `border: 1px solid #CCD7E0` · `box-shadow: 0 1px 2px rgba(20,32,41,.06), 0 12px 32px rgba(20,32,41,.12)`. The current hero shadow `0 24px 60px rgba(20,32,41,.18)` is fine for the hero only; use the lighter one for feature rows.
- **Detail crops:** for "Old scans cleaned up", show a 2× crop of a fax page next to its cleaned version. Fine detail sells this feature better than a full window.
- **Annotations:** circles and arrows in accent `#1D6A93`, 3 px stroke, drawn in SVG or CSS over the image so they stay crisp and editable. Label them with Figtree 15 px.
- **AI art** (see A3) is only for: social cards, the problem-section illustration, and optional soft backdrops. **Never** use AI to fake the app UI or tab notation, because models produce nonsense fret numbers that guitarists will spot immediately.

#### A2.4 Spacing and layout
- Use an 8 px scale on the web: 8 / 16 / 24 / 32 / 48 / 64 / 96 / 128. The app's 4 px base still nests inside it.
- Section padding is 96 px on desktop and 64 px on mobile. The container stays at 1160 px with 24 px gutters, and text columns are 680 px or narrower.
- Alternate section backgrounds between canvas `#EDF2F5` and raised `#F8FAFC` bands with hairline edges, as the current site does. This gives layer-cake scanners clear "stripes" [research].
- Avoid "false floors": the bottom of the hero should show the top of the next section, such as a peek of the problem cards, so users know there's more. NN/g warns that minimalist designs can create an "illusion of completeness" [research].

#### A2.5 Colour use
- **Proportions:** canvas and raised greys do about 90% of the work, text about 8%, and accent about 2%. In practice, accent is only for the primary button, links, step numbers, icons and the final CTA band. Show one solid blue button per viewport.
- **Computed contrast** (WCAG 2.x):

| Pair | Ratio | Use |
|---|---|---|
| Text `#142029` on canvas `#EDF2F5` | 14.68:1 | All body text |
| Text-2 `#465663` on canvas | 6.72:1 | Lede, secondary copy (AA) |
| Accent `#1D6A93` on canvas | 5.27:1 | Links and accent text (AA) |
| Accent on raised `#F8FAFC` | 5.68:1 | Links in bands |
| White on accent | 5.94:1 | Primary button and CTA band (AA) |
| White on hover `#185A7D` | 7.51:1 | Button hover |
| Accent on wash `#D3E5EF` | 4.59:1 | Chips and notes: AA, barely; keep ≥ 15 px semibold |
| Text-3 `#6E7D89` on canvas | 3.76:1 | **Fails AA for body text.** Use only at ≥ 24 px or for decoration |
| Control border `#6F8190` on canvas | 3.57:1 | Secondary button border and inputs (meets 1.4.11 at 3:1) |
| Hairline `#CCD7E0` on canvas | 1.30:1 | Decorative dividers only. **The current secondary button uses it as its only edge; switch to `#6F8190`.** |

- No gradients beyond a very subtle canvas-to-raised fade. No beige, cream or sepia, even for "old paper" scenes. Old pages are rendered as cool grey-white paper (`#F8FAFC` to `#E2EAF0`). No dark sections, except the accent CTA band, which is mid-blue, not dark.

#### A2.6 Iconography
- Use **Lucide**, which the app already uses (ISC licence), at 24 px with a 2 px stroke, in accent, centred on 48 px wash `#D3E5EF` circles for problem cards and steps.
- Suggested icons: `folder-open`, `file-question` (unopenable file), `scan-line` or `crop` (borders), `rotate-cw` (upside down), `book-open` (reader), `printer`, `download`, `shield-check` (safety), `mouse-pointer-click` (mouse-only).
- No emoji, 3D icons or brand guitar imagery (Fender or Gibson shapes are trademarks).

#### A2.7 Motion
- Use none by default. Hover and focus transitions are 120–150 ms colour or shadow changes only.
- Wrap smooth scrolling: `@media (prefers-reduced-motion: no-preference) { html { scroll-behavior: smooth; } }`. It is currently unconditional.
- No parallax, scroll-jacking, auto-advancing carousels or typing effects.
- WCAG 2.2.2 requires a pause control for anything that moves automatically for more than 5 s [standard].

#### A2.8 Accessibility checklist
- **Contrast:** use the table above. Text needs ≥ 4.5:1 (1.4.3) and UI boundaries and focus rings need ≥ 3:1 (1.4.11).
- **Focus:** `:focus-visible { outline: 3px solid #1D6A93; outline-offset: 3px; border-radius: inherit; }`. On the accent-filled button, use a white inner ring plus an accent outer ring. Make sure sticky elements don't cover focused items (2.4.11).
- **Skip link:** "Skip to download" as the first focusable element.
- **Targets:** WCAG 2.5.8 requires at least 24×24 px [standard]. Aim for 48 px for all buttons and nav links, and 56 px for the primary CTA, given the 65+ audience [research].
- **Alt text** must say what the screenshot shows and why it matters, for example: "Riffle reading two pages of a scanned 1990s fax tab side by side." Decorative AI backdrops get `alt=""`. Annotated SmartScreen screenshots need their instruction in text, not only in the image.
- **Structure:** one H1, H2 per section, `lang="en"`, landmark elements (`header`, `main`, `footer`, `nav`), and FAQ with `<details>`.
- **Zoom and reflow:** the page must work at 200% text zoom (1.4.4) and at 320 px width without horizontal scrolling (1.4.10).
- **Colour:** never rely on colour alone. The "Before/After" labels are words, and links in body text are underlined.

#### A2.9 Mobile layout
- Single column. The H1 comes first, then the subhead, then a **platform notice instead of the download button**: "Riffle is a Windows app for your PC." Under it, **Copy link** and **Email me the link** (a `mailto:` with the subject and URL prefilled). Then the screenshot.
- Detect the platform with `navigator.userAgentData?.platform` and fall back to the UA string. **Mac and Linux desktop visitors** get the same honest notice: "Windows only for now". Always keep a "Download anyway" link.
- Show feature screenshots full width with 16 px side padding, so they stay readable rather than tiny. The tables collapse to stacked cards.
- Use a compact visible nav with 2–3 links, or a single "Menu" button with a 48 px target.

#### A2.10 Performance
- **Budget:** the first view should be under 400 KB in total. HTML and inline CSS under 30 KB. Fonts: three woff2 subsets (Latin) at about 20 KB each, preloaded. Hero image AVIF/WebP under 150 KB, with a PNG fallback through `<picture>`.
- **Self-host Figtree** instead of Google Fonts. That saves two third-party connections and avoids sending visitor IPs to Google, a GDPR concern in the EU. Use `font-display: swap` and load only 400, 600 and 800 instead of the current five weights.
- **Images:**
  - Give every `<img>` a `width`/`height` to prevent layout shift.
  - Put `fetchpriority="high"` on the hero image and never lazy-load it.
  - Use `loading="lazy"` for everything below the fold.
  - Chrome's guidance treats these as mandatory for the LCP image [standard].
- **JavaScript:** keep it to the version/size fetch from the GitHub API as progressive enhancement. The static fallback text is already there, which is good, because the unauthenticated API allows 60 requests per hour per IP. No framework is needed.
- **Head tags:** add `<meta name="theme-color" content="#EDF2F5">`, Open Graph and `twitter:card=summary_large_image` tags, and a canonical URL. Coordinate with the SEO/AEO research.

#### A2.11 Audit of the current `site/index.html` against the above

| Current | Change |
|---|---|
| H1 "Your guitar tabs, finally in one calm place." | Name the scanned/fax problem (A1 §2) |
| Secondary CTA "All releases" | "See how it works ↓". Move Releases to the footer |
| Hero image = library grid | Reader spread with a file-name chip |
| No problem section, FAQ or final CTA | Add §3, §8 and §9 |
| SmartScreen as a text note only | Two annotated dialog screenshots, a SHA-256 line, and a Smart App Control FAQ |
| Google Fonts, 5 weights | Self-host 3 weights |
| No `width`/`height`, lazy loading, `fetchpriority` or AVIF/WebP | Add them |
| `scroll-behavior: smooth` unconditional | Guard with reduced-motion |
| No `:focus-visible` style, no skip link | Add both |
| Meta text 14 px | 15–16 px |
| Secondary button edge `#CCD7E0` (1.3:1) | `#6F8190` |
| Nav hidden under 860 px; download offered on phones | Compact nav; platform notice with copy/email link |
| No OG/Twitter meta | Add, using images C and D (A3) |

### A3. Images to generate (for example with Magnific)

**Rules for all AI images**
1. **Generate art only.** Add the logo SVG and Figtree text afterwards in HTML/SVG and export from there. Image models garble lettering and would redraw the logo.
2. **Palette, to put in every prompt:**
   - Background: cool light grey `#EDF2F5`.
   - Paper: cool white `#F8FAFC` and `#E2EAF0`.
   - Line and ink: `#142029`.
   - Single accent: Sonic Blue `#1D6A93`, with tints `#D3E5EF`.
3. **Negative prompt, to put in every prompt:** "beige, cream, sepia, parchment, warm tones, vintage filter, dark background, night, neon, serif text, readable text, letters, numbers, musical notation, guitar tablature numbers, logos, brand names, guitar brand headstock, people, hands, faces, photorealistic skin, clutter, heavy grain, lens flare, glossy 3D plastic".
4. **No real tab or notation.** Pages show only soft grey horizontal line groups (six-line "staff-like" bands, abstract, no numbers).
5. **Style lock**, so the set looks like one family: "clean flat editorial illustration with soft paper shading, subtle 1–2 px ink outlines, gentle cool shadows, generous negative space, calm and friendly, modern Scandinavian print-design feel".

**A. Hero backdrop: "Riffled pages" (optional, decorative, `alt=""`)**
- **Size:** 2400×1400 (displays about 1200×700). Keep the left 45% empty for text.
- **Prompt:** "A loose fan of eight blank sheets of paper riffling open from the lower right, like a flipbook mid-flick, seen slightly from above, cool white and pale blue-grey paper (#F8FAFC, #E2EAF0) on a cool light grey background (#EDF2F5). On each page, faint abstract groups of six thin grey horizontal lines suggest guitar tab without any numbers. One page's top-right corner is folded over, and the fold is a small Sonic Blue (#1D6A93) guitar pick shape. Clean flat editorial illustration, soft paper shading, subtle thin ink outlines (#142029 at low opacity), gentle cool shadows, lots of empty space on the left half, calm, airy, modern."

**B. Problem-section illustration: "The forgotten tab archive"**
- **Size:** 1600×1200 (4:3), shown at about 560 px wide.
- **Prompt:** "An open archive box seen from a three-quarter top view, holding stacks of slightly curled printed music pages with abstract six-line staff bands (no numbers, no notes). Leaning against the box: a 3.5-inch floppy disk with a blank label and a recordable CD in a clear case. A loose fax-paper page with a thick black scanner border lies upside down on top. A single Sonic Blue (#1D6A93) guitar pick rests on the pages. Cool palette only: paper #F8FAFC and #E2EAF0, background #EDF2F5, ink #142029, accent #1D6A93 and #D3E5EF. Clean flat editorial illustration, soft shading, thin ink outlines, generous negative space, gentle and slightly nostalgic but cool-toned, no warm colours."
- **Alt:** "Old scanned tab pages, a floppy disk and a CD in a box — the kind of collection Riffle opens."

**C. Open Graph card (website link previews), 1200×630**
- Generate the art at 2400×1260, then compose and export a 1200×630 PNG/JPEG under 1 MB. Keep all text and the logo inside a 60 px safe margin, roughly 1080×510 [convention].
- **Art prompt:** "Wide 1.91:1 composition on a cool light grey background (#EDF2F5). The right 45% holds a neat stack of cool-white paper pages fanning upward, the top page clean and bright, with abstract six-line staff bands and no numbers. The top page's corner is folded into a Sonic Blue (#1D6A93) guitar pick. Below it, older pages look slightly crooked with faint dark scanner-border edges, suggesting 'old scans made tidy'. The left 55% is plain empty background for text. Clean flat editorial illustration, soft cool shadows, thin ink outlines, calm, modern, uncluttered."
- **Overlay** (in SVG/HTML, Figtree):
  - Logo at about 64 px tall, top left.
  - Headline, 800 weight, 64–72 px, `#142029`: "Open and read your old scanned guitar tabs".
  - Line, 600 weight, 30 px, `#1D6A93`: "Free for Windows · PDFs, images and 1990s fax files".

**D. GitHub social preview, 1280×640** (Settings → Social preview)
- Requirements: PNG/JPG/GIF under 1 MB; GitHub recommends 1280×640 for best display [standard].
- Use the same art as C, recomposed to 2:1. Keep the logo and a **shorter** headline ("Your old guitar tab scans, readable again") inside the central 1100×520 area, because unfurls in Slack, Discord and X crop and shrink it. Use a solid `#EDF2F5` background (not transparent), so it reads on dark-mode clients too.

**E. "How it works" spot illustrations (optional; Lucide icons are an acceptable substitute)**
- Three images at 800×600, sharing the style lock:
  - (1) "A single cool-white folder with a few page edges peeking out and a small Sonic Blue download arrow badge".
  - (2) "An open folder fanning out page thumbnails into a neat grid".
  - (3) "A desktop printer printing one clean page with abstract staff bands, with a Sonic Blue pick-shaped corner on the page".
- Same palette and negative prompt as above.

**Don't generate:** the SmartScreen screenshots (use real captures), app UI, or the logo.

### A4. README design (GitHub)

**Who reads it:** guitarists who follow a link from a forum and land on GitHub, and developers. GitHub shows the README as the repo's front page. It says a README should cover what the project does, why it's useful and how to get started, and it builds an automatic outline from headings [standard]. **Users first, developers below.**

**Recommended layout**

```markdown
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="site/img/logo-on-dark.svg">
    <img src="site/img/logo.svg" alt="Riffle" height="80">
  </picture>
</p>

<h3 align="center">Open, read and print your old scanned guitar tabs.</h3>
<p align="center">A free Windows app for folders of tab scans: PDFs, pictures and the 1990s
Ulead iPhoto Plus fax files (.001, .dcx, .sci, .fax) nothing else opens.</p>

<p align="center">
  <a href="…/releases/latest/download/Riffle-Setup.exe">
    <img src="site/img/readme-download.svg" alt="Download Riffle for Windows" height="56"></a><br>
  <sub>Free · Windows 10 and 11 · <a href="https://…github.io/riffle/">Website</a> · <a href="…/releases">All releases</a></sub>
</p>

<p align="center"><img src="site/img/reader.png" alt="Riffle reading two pages of a scanned tab side by side" width="860"></p>
```

Then the sections, in this order:
1. **Why Riffle**: three bullets, the same problems as site §3.
2. **What it does**: the current bullets, with bold lead-ins.
3. **Will it open my files?**: the formats table.
4. **Install**: three steps, plus a `> [!NOTE]` alert with the SmartScreen steps and the SHA-256 pointer.
5. **FAQ**: 4–6 questions in `<details>`.
6. `---` then **For developers**: Build, Releases, Workspace (the current table), Docs.
7. **Licences**.

**Specific practices**
- **Centred header:** `<p align="center">` or `<div align="center">` is the established pattern. Flameshot, DevToys and Best-README-Template use it [observed]. GitHub strips CSS, so alignment attributes and image sizes are all you have.
- **Logo dark-mode variant:** the dark `#142029` lettering vanishes on GitHub's dark theme (`#0d1117`). Use `<picture>` with `prefers-color-scheme`, which is GitHub's documented method [standard], with a light-lettered variant. GitHub's mobile app always reports light, so the default must be the light-theme logo.
- **Download "button":** GitHub can't style links, so use a custom SVG button image in `#1D6A93` with white text **converted to outlines**, because the SVG is proxied and web fonts won't load. Add descriptive alt text. Sourcerer's README uses a "customized call to action badge" in the same way [observed via awesome-readme].
- **Badges:** use few or none. Build-status and coverage shields are noise to guitarists. If you want any: latest release, downloads and licence, in one row, *below* the download button, flat style, coloured `1D6A93`. LocalSend uses only two badges; DevToys uses two [observed].
- **Screenshot placement:** put one wide hero screenshot directly under the header, the way NAPS2 opens with screenshots [observed]. A short GIF works too: Flameshot puts an animated GIF before the TOC [observed]. If you use a GIF, keep it under 10 s and about 5 MB, showing "open a `.001`, read, print". An uploaded MP4 (GitHub user-attachments) gives a click-to-play player and doesn't loop forever, which is kinder to readers with motion sensitivity.
- **Collapsible sections:** `<details>` suits FAQ answers and long reference lists, such as the `RIFFLE_OPEN` screen list and Linux build packages. Flameshot hides its distro list this way [observed]. Never collapse install steps.
- **Alerts:** `> [!NOTE]`, `> [!TIP]` and `> [!WARNING]` render as coloured callouts on GitHub. Use exactly one, for SmartScreen.
- **Tables:** formats, and the crate table. LocalSend uses tables for downloads, compatibility and troubleshooting [observed].
- **Length:** the user-facing part should fit in about two screens (about 60–80 rendered lines). The whole README should stay under about 200 lines. NAPS2 and DevToys show that short READMEs work for end-user apps, while Flameshot's roughly 400 lines with a 40-entry TOC is the upper bound and is developer-heavy [observed]. GitHub truncates after 500 KiB [standard].
- **Links and images:** use relative paths for repo images, since GitHub rewrites them per branch [standard]. Put alt text on every image.
- **Repo sidebar:** add a one-sentence "About" description that matches the tagline, the website URL, topics, and the social preview image D.

**Exemplary READMEs to emulate**
1. **NAPS2** (`cyanfish/naps2`): the closest analogue, an end-user document-scanning app. It's short, opens with three platform screenshots, then a one-line purpose ("document scanning application with a focus on simplicity and ease of use"), then requirements and links. Emulate its brevity and its screenshots-first approach.
2. **Flameshot** (`flameshot-org/flameshot`): a centred `<div>` header with logo, H1 and one-line tagline, then a "Preview" GIF before everything else, and `<details>` for long lists. Emulate the header and the preview, but skip its wall of badges.
3. **DevToys** (`DevToys-app/DevToys`): a centred 128 px logo, a one-line tagline ("A Swiss Army knife for developers"), two badges, and a hero screenshot after a short intro. It's about 60–70 lines, with long material moved to separate files.
4. **LocalSend** (`localsend/localsend`): a plain-language one-sentence description ("free, open-source app that allows you to securely share files…"), a download table by platform and store, and tables for setup and troubleshooting. Emulate its tables and its plain wording.
5. **Best-README-Template** (`othneildrew/Best-README-Template`): a template rather than a product, useful for its centred-logo markup and a "Built With / Getting Started / Usage" skeleton for the developer half.

---

## Part B: Evidence and examples

### B1. Usability research
- **Attention and the fold (NN/g, 2018 eyetracking):**
  - Users spent about 57% of page-viewing time above the fold, 74% in the first two screenfuls and 81% in the first three.
  - More than 42% of viewing time went to the top 20% of the page.
  - Recommendations: reserve the top for "high-priority content", keep major CTAs above the fold, use distinct headings, and avoid "false floors".
  - Implication: the H1, the subhead naming fax files, and the download button must all fit in the first viewport at 1366×768. That's still a common Windows laptop resolution, so test there.
- **Scanning patterns (NN/g):** four patterns, from least to most effective: F-pattern, spotted, layer-cake, commitment. Layer-cake (scanning headings) is "by far the most effective". Recommendations: meaningful subheadings, short sections and bullets, bold keywords, well-named links. Implication: section headings must carry the message on their own, for example "Will it open my files?", not "Formats".
- **Images (NN/g, *Photos as Web Content*):** users ignore "big feel-good images that are purely decorative" and generic stock people, but scrutinise product photos and real people. NN/g's AI-image study found that swapping an AI hero for a real stock hero changed only perceived authenticity, and only slightly. Implication: the product screenshot is the hero, and AI art is supporting decoration.
- **Older users (NN/g, *Usability for Seniors*; *Why Design for Older Adults*):** larger text, especially for links, and larger click targets. Buttons, dropdowns and links are often too small for older users. People in their 40s already need larger fonts than designers in their 20s. W3C WAI-AGE likewise lists dark text on a light background, sans-serif type and larger link targets.
- **Plain language (NN/g, *The Myth of Plain Language*):** even highly educated experts "crave succinct information that is easy to scan". Public-sector guides target a grade 6–8 reading level.
- **Accordions (NN/g):** they're good for FAQs and independent sections. Make the whole heading clickable, use a clear expand icon, allow several open, and keep crucial information out of collapsed panels.
- **FAQs (NN/g):** valuable when they answer questions users really ask. Nielsen listed company-centric FAQs among the "biggest usability mistakes of 2002".

### B2. Landing-page patterns (Evil Martians, 100+ dev-tool pages, July 2025)
- **Section order:** Hero → Trust block → Features → Social proof → Supporting blocks (FAQ most common, accordion style) → Final CTA, which is a full-width block with a distinct background, a short message and one button.
- **Hero:**
  - Usually 2 CTAs, the primary bold and specific ("Download now", not "Get started") and the secondary visually lighter.
  - The visual is usually product UI.
  - The guiding rules: "No salesy BS" and "Clever and simple wins".
- **Trust block:** for tools aimed at individuals, big numbers (stars, usage) or awards rather than logo strips.
- **Features:** "Highlight real user problems and the way the product solves them instead of talking about features." Problem-oriented storytelling is the strongest approach for early-stage products.

### B3. What well-regarded product pages actually do (fetched 2026-12-18)

| Page | Hero / headline | Download presentation | Trust signals | Take-away for Riffle |
|---|---|---|---|---|
| **VLC** (videolan.org/vlc) | "VLC media player" plus a one-sentence "free, open source, cross-platform" description; hero screenshot of the Windows UI | "Download VLC" with "Version 3.0.24 • Windows • 43 MB" beside it; a list of other platforms | Non-profit; "no spyware, no ads and no user tracking"; Legal and Security links | Copy the meta line and the "no ads, no tracking" style of factual trust; feature bullets with bold lead-ins |
| **IrfanView** | "IrfanView graphic viewer" | Big DOWNLOAD buttons labelled with the version; "Which version should I download?" helper | Freeware statement, "just 8 MB", Windows XP–11, a personal note from the author, © 1996–2026 | Older-audience Windows utility: plain, honest, personal. A short "Who makes it?" note builds trust |
| **Obsidian** download | No marketing headline; a large "Download for Windows" button and a changelog link | All platforms listed with formats | Footer: licence, terms, privacy, security, status | A minimal download page works when the brand is known. Riffle isn't known yet, so it needs the story too |
| **MuseScore** | "The world's most popular notation app"; app in a laptop image | "Free Download" plus a version button, an alternative download and older versions | "Completely free, no limitations", "Open source", community stats, one testimonial | Music-software precedent for "free" and "open source" as features; one real testimonial later |
| **forScore** | "turbocharge your sheet music" / "Go paperless. Get organized." | App Store badge, repeated | Press quotes, App Store #1 rankings | Sheet-music reader precedent: short, benefit-first feature titles and a playful but clear tone |
| **Raycast** | "Your shortcut to everything." plus a one-line subhead | "Download for Mac"; "Install via Homebrew" as a lighter text link; requirements only at the bottom | Testimonials mid-page | Primary button plus a lighter secondary text link; final CTA section ("Take the short way.") |
| **Zed** download | Version number as the heading | Per-OS rows with requirements ("Requires version 12.0 or later") | Terms note | Put OS requirements next to the button |
| **Linear** | "Where your teams plan, build, and review software"; "Get started" / "Request a demo" | n/a | "Powering more than 50,000 companies" next to the hero | One-line quantified proof near the hero, once Riffle has a number to state |
| **Moises** (music) | "The Creative Suite for Musicians" plus a subhead | Three CTAs | "Trusted by +80 million artists"; artist testimonials; FAQ | Music-tool page structure ends with an FAQ. Its inconsistent numbers on one page (79.2M vs 70M vs 80M) are a warning: state only verified figures |
| **Songsterr** | No marketing hero; the product (search plus tabs) *is* the page | n/a | n/a | Guitarists recognise tab content instantly, so show a page |

**Not verified:** MobileSheets' site failed to resolve. Arc, Ultimate Guitar and the hero image treatments of Linear and Raycast weren't readable from page text, so no claims are made about their visuals. Music-magazine visual conventions are in `visual-language.md` §2.

### B4. SmartScreen and installer trust (Microsoft documentation)
- **Unsigned files:** "Windows protected your PC" appears, and the user must choose "Run anyway". Enterprise policy can block continuation entirely. Unsigned files start at zero reputation **on every new version**. Reputation builds over "several weeks and hundreds of clean installs".
- **Signed files:** an OV certificate still warns at first but shows a verified publisher name. **EV no longer bypasses SmartScreen.**
- **Smart App Control (Windows 11)** "will block execution of unsigned files unless the file has a positive reputation". There's no "Run anyway" there, which is why the FAQ needs an entry for it.
- **Microsoft's advice:** "let beta users know they may see a SmartScreen prompt … and that they should only proceed after verifying the publisher and confirming they trust the download source".
- **Options to remove the warning**, for the owner to weigh:
  - **Microsoft Store:** no SmartScreen warning ever. Individual developer registration is now free (Sept 2025). EXE/MSI submissions must be Authenticode-signed by you and support silent install.
  - **Artifact Signing** (formerly Trusted Signing): from $9.99/month, works in CI/GitHub Actions, and requires identity validation.
  - **SignPath Foundation:** free for qualifying OSS projects. Builds must be fully automated from the repo. The certificate is issued to SignPath Foundation, which appears as the publisher, and releases must carry its credit line.
- **Other projects' reassurance pages** pair the SmartScreen steps with a SHA-256 and VirusTotal check. Markdown Monster suggests listing package managers (for example winget) as a quieter install path.

### B5. Standards and platform specs
- **WCAG 2.2:**
  - 2.5.8 Target Size (Minimum): 24×24 CSS px or enough spacing; 2.5.5 (AAA): 44 px.
  - 1.4.3 contrast: 4.5:1 for text.
  - 1.4.11 non-text contrast: 3:1.
  - 2.4.7 and 2.4.11 for focus visibility.
  - 2.2.2 Pause, Stop, Hide.
  - 1.4.4 resize to 200%; 1.4.10 reflow at 320 px.
- **Open Graph:** 1200×630 (1.91:1) is the common default. LinkedIn's 1200×627 is effectively the same. Images below about 600×315 drop to a small thumbnail. There is no official safe zone, and guides suggest a margin of about 60 px.
- **GitHub social preview:** at least 640×320, 1280×640 for best display, PNG/JPG/GIF under 1 MB.
- **GitHub README:**
  - Shown from `.github`, the root or `docs`, and truncated after 500 KiB.
  - Automatic outline from headings.
  - Relative links are rewritten per branch.
  - `<picture>` with `prefers-color-scheme` swaps images by theme. GitHub mobile always reports light.
- **Performance (Chrome docs):** `fetchpriority="high"` on the LCP image, never `loading="lazy"` on it, and explicit `width`/`height` to avoid CLS. Only 17% of pages set fetchpriority on their LCP image (2025 Web Almanac, as cited).

---

## Part C: Sources

**Usability research**
- NN/g, Scrolling and Attention (2018 eyetracking): https://www.nngroup.com/articles/scrolling-and-attention/
- NN/g, Text Scanning Patterns: https://www.nngroup.com/articles/text-scanning-patterns-eyetracking/
- NN/g, F-Shaped Pattern: https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/
- NN/g, Photos as Web Content: https://www.nngroup.com/articles/photos-as-web-content/
- NN/g, AI-generated images: https://www.nngroup.com/articles/ai-generated-images/
- NN/g, Decorative Images (video): https://www.nngroup.com/videos/decorative-images/
- NN/g, Usability for Seniors: https://www.nngroup.com/articles/usability-seniors-improvements/
- NN/g, Why Design for Older Adults: https://www.nngroup.com/alertbox/seniors.html
- NN/g, UX Design for Seniors report: https://www.nngroup.com/reports/senior-citizens-on-the-web/
- NN/g, The Myth of Plain Language: https://www.nngroup.com/articles/plain-language-experts/
- NN/g, Accordions on Desktop: https://www.nngroup.com/articles/accordions-on-desktop/
- NN/g, FAQs Deliver Value: https://www.nngroup.com/articles/faqs-deliver-value/
- NN/g, Strategic Design for FAQs: https://www.nngroup.com/reports/strategic-design-faqs/
- W3C WAI-AGE, older users: https://www.w3.org/WAI/WAI-AGE/targeted.html and https://www.w3.org/WAI/older-users/

**Landing-page studies and examples**
- Evil Martians, We studied 100 dev tool landing pages (2025): https://evilmartians.com/chronicles/we-studied-100-devtool-landing-pages-here-is-what-actually-works-in-2025
- VLC: https://www.videolan.org/vlc/
- IrfanView: https://www.irfanview.com/
- Obsidian download: https://obsidian.md/download
- MuseScore: https://musescore.org/en
- forScore: https://www.forscore.co/
- Raycast: https://www.raycast.com/
- Zed download: https://zed.dev/download
- Linear: https://linear.app/
- Moises: https://moises.ai/
- Songsterr: https://www.songsterr.com/
- Social proof and FTC fake-review rule (secondary): https://blog.logrocket.com/ux-design/19-social-proof-examples/ and https://cxl.com/good-testimonials-examples/

**SmartScreen, signing and distribution**
- Microsoft, SmartScreen reputation for Windows app developers: https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation
- Microsoft, Free developer registration for individuals (Sept 2025): https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/
- Microsoft Store, EXE/MSI submission: https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/create-app-submission
- Artifact Signing (formerly Trusted Signing): https://learn.microsoft.com/en-us/azure/trusted-signing/
- SignPath Foundation (free OSS signing): https://signpath.org/ and https://signpath.org/terms
- 2BrightSparks, SmartScreen steps: https://www.2brightsparks.com/resources/articles/windows-smartscreen-and-syncback.html
- Markdown Monster, dealing with SmartScreen (2026): https://markdownmonster.west-wind.com/blog/posts/2026/Jun/01/Windows-Protected-your-PC-Dealing-with-Windows-SmartScreen-on-Installation
- BleachBit, SmartScreen page: https://www.bleachbit.org/microsoft-defender-smartscreen

**Standards, specs and performance**
- WCAG 2.2 Target Size (Minimum): https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
- What's new in WCAG 2.2: https://www.w3.org/WAI/standards-guidelines/wcag/new-in-22/
- Smashing, minimum conformant target size: https://smashingmagazine.com/2024/07/getting-bottom-minimum-wcag-conformant-interactive-element-size/
- Chrome, Optimize image priority: https://developer.chrome.com/docs/modern-web-guidance/guides/performance/optimize-image-priority
- Chrome, LCP request discovery: https://developer.chrome.com/docs/performance/insights/lcp-discovery
- OG image sizes (secondary): https://www.krumzi.com/blog/open-graph-image-sizes-for-social-media-the-complete-2026-guide and https://blog.hubspot.com/marketing/open-graph-tags-facebook-twitter-linkedin

**GitHub and README**
- GitHub, About READMEs: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes
- GitHub, Social media preview: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview
- GitHub blog, light/dark images in Markdown: https://github.blog/developer-skills/github/how-to-make-your-images-in-markdown-on-github-adjust-for-dark-mode-and-light-mode/
- GitHub changelog, theme context for images: https://github.blog/changelog/2022-05-19-specify-theme-context-for-images-in-markdown-beta/
- GitHub, Quickstart for writing (picture, alerts): https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/quickstart-for-writing-on-github
- awesome-readme: https://github.com/matiassingers/awesome-readme
- Best-README-Template: https://github.com/othneildrew/Best-README-Template
- NAPS2 README: https://github.com/cyanfish/naps2
- Flameshot README: https://github.com/flameshot-org/flameshot
- DevToys README: https://github.com/DevToys-app/DevToys
- LocalSend README: https://github.com/localsend/localsend

**Internal**
- `docs/design/DESIGN.md` §5 (tokens), `docs/research/visual-language.md` §2 (music-magazine conventions), `site/index.html` (audited in A2.11), `README.md`.
