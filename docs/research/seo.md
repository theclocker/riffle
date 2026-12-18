# SEO research: Riffle (GitHub repo and GitHub Pages site)

Researched 2026-12-18. Sources are listed at the end. Primary sources were Google Search Central, GitHub Docs and the GitHub GraphQL schema, ogp.me and web.dev, plus live checks of github.com and the GitHub API. Claims I could not verify are marked **[unverified]**.

What is live today (checked 2026-12-18):

| Item | Current value | Problem |
|---|---|---|
| Repo description | "A calm library and reader for your guitar tabs: PDF, images and 1990s fax scans. Rust + gpui." | No searchable fax terms (".001", "Hayes JT FAX", "DCX", "Ulead iPhoto Plus"). "Rust + gpui" uses up space in the Google title. |
| Repo topics | none (empty) | Repo is missing from every GitHub topic page. |
| Repo homepage field | `https://theclocker.github.io/riffle/` | OK |
| README | Logo image, then a bold tagline. No text H1. | Fax keywords only appear in the third section. |
| Releases | tag `v0.1.1`, name "Riffle 0.1.1", asset `Riffle-Setup.exe` | OK. Release notes could carry keywords. |
| Site `<title>` | "Riffle — a calm library and reader for your guitar tabs" | No "Windows", "free", "fax" or ".001". |
| Site meta description | Present (~150 chars) | No fax angle. |
| Canonical, Open Graph, Twitter, JSON-LD | none | All missing. |
| `theclocker.github.io/robots.txt` | 404 | Fine: a missing robots.txt means everything may be crawled. See section 2.5. |

---

## 1. Prioritised checklist

### P0: do first (minutes each, biggest effect)

1. **Rewrite the repo description so it carries the keywords.** It becomes the Google title and snippet of the repo page (section 1.1). Proposed text:
   `Free Windows app to open, organize, read and print scanned guitar tabs: PDF, images and old 1990s PC fax files (Hayes JT FAX .001, SciFAX .sci, Intel DCX, G3 .fax) from Ulead iPhoto Plus.`
2. **Add 12 to 20 repo topics** (the limit is 20). Suggested set, with repo counts for each topic:
   `guitar-tabs` (289), `guitar` (2,095), `tablature` (199), `sheet-music` (753), `songbook` (118), `pdf-viewer` (2,143), `image-viewer` (1,905), `document-viewer` (304), `file-viewer` (210), `fax` (149), `dcx` (3), `tiff` (538), `digital-preservation` (667), `retrocomputing` (3,191), `windows` / `windows-desktop`, `desktop-app`, `rust`, `gpui` (2,238).
   Set them with one command: `gh repo edit theclocker/riffle --add-topic guitar-tabs,tablature,...` (or the REST endpoint `PUT /repos/{owner}/{repo}/topics`).
3. **Give the README a real text H1 and a keyword-rich first paragraph** (section 1.3). Name ".001 fax files", "Hayes JT FAX", "Ulead iPhoto Plus 4.0", "DCX" and "guitar tabs" in the first ~2 sentences, as plain text rather than only inside images.
4. **Fix the site `<head>`:** a new `<title>` and meta description (2.1), a self-referencing absolute canonical, Open Graph and Twitter tags with a 1200×630 image (2.2), and `SoftwareApplication` JSON-LD (2.3).
5. **Verify the site in Google Search Console** as a **URL-prefix property** `https://theclocker.github.io/riffle/` using the **HTML meta tag**. A Domain property cannot be used because it needs DNS access to github.io. Then request indexing.
6. **Upload a custom social preview image for the repo**: 1280×640 PNG or JPG, under 1 MB. This can only be done **by hand in Settings → Social preview**. There is no REST or GraphQL write API (section 1.4).

### P1: next (hours)

7. **Add 2 to 4 focused pages to the site** instead of a single page. One page can rank well for one search intent, and Riffle has two unrelated audiences: people trying to rescue old fax files, and guitarists organizing tabs. Suggested pages:
   - `/riffle/` is the home page: the guitar tab library and reader, which is the main pitch.
   - `/riffle/open-001-fax-files/`: "Open old .001 fax files on Windows 10 and 11 (Hayes JT FAX / Ulead iPhoto Plus)".
   - `/riffle/dcx-sci-fax-viewer/`, or fold this into the page above: DCX, SciFAX `.sci` and G3 `.fax`.
   - `/riffle/hayes-jt-fax-format/`: a readable version of `docs/re/fax-formats.md`. **Original, first-hand reverse-engineering notes are exactly the "non-commodity" content Google says it rewards** (section 4), and nobody else on the web documents this format.
8. **Add a `sitemap.xml`** at `/riffle/sitemap.xml` once there is more than one page, and submit it in Search Console. A robots.txt under `/riffle/` is ignored (section 2.5).
9. **Optimise the screenshots on the page**: WebP or AVIF with a PNG fallback, explicit `width`/`height`, `loading="lazy"` only below the fold, and `fetchpriority="high"` on the hero image (section 2.6).
10. **Write keyword-bearing release notes**. Titles like "Riffle 0.1.2: opens Intel DCX faxes, two-page view" are fine. Release pages are public and get indexed.

### P2: off-site discoverability (ongoing)

11. **List Riffle where people already land for these queries**: the file-extension directories (fileinfo.com, filext.com, file-extensions.org) for `.001`, `.dcx`, `.sci` and `.fax`, plus AlternativeTo (as an alternative to MobileSheets, enScore and IrfanView). File-extension directories dominate the fax queries (section 3). **[unverified]** whether each directory accepts submissions, or how.
12. **Answer existing forum threads** where people ask how to open old `.001` or iPhoto Plus fax files (Microsoft Q&A, Reddit r/techsupport and r/DataHoarder, VOGONS), linking to the dedicated page.
13. Publish a **winget manifest** (microsoft/winget-pkgs) so `winget search riffle` and package indexes find it. **[unverified]** effect on search ranking. It is mainly a distribution and trust signal.
14. Consider **Bing Webmaster Tools** (it can import a verified Search Console property). Bing also feeds several AI search products. **[unverified]** in this research pass.

### Do NOT do

- **Do not add `aggregateRating` or `review` that you made up.** Google requires one of them for the software-app rich result, and using fake ones breaks its review guidelines. Riffle has no genuine user ratings, so **it is not eligible for the star rich result today**. Add the JSON-LD anyway for entity understanding (section 2.3).
- **Do not add `FAQPage` markup expecting a rich result.** Google retired FAQ rich results for all sites on **7 May 2026** and removed the documentation on 15 June 2026 (section 2.4). A visible FAQ section is still fine as on-page content.
- **Do not create `llms.txt` or "AI schema" for Google.** Google states that Search does not use them (section 4).
- Do not lazy-load the hero screenshot.

---

## 2. Details: GitHub repository discoverability

### 1.1 How Google sees a repo page

A live fetch of a repo page (`github.com/BurntSushi/ripgrep`) shows that GitHub server-renders:

- `<title>`: `GitHub - {owner}/{repo}: {description} · GitHub`
- `<meta name="description">`: `{description} - {owner}/{repo}`
- `og:title`, `og:description` and `twitter:*` built from the same description, with `og:image` pointing to the social preview at **1200×600**.

**So the repo description is both the Google title and the snippet of the repo page.** Front-load it: the problem solved, then the platform, then the formats. Google truncates title links to fit the device width. There is no fixed character limit (Google, *Title links*). Keep the most important words in the first ~60 characters, because "GitHub - theclocker/riffle: " already takes ~27.

The README is part of the server-rendered HTML of the repo page, so its text counts as page content. GitHub's robots.txt allows normal search crawlers on repo pages. It sets `Crawl-delay: 1` for AI crawlers (GPTBot, ClaudeBot, PerplexityBot and others) but does not block them. **[unverified]**: how much weight Google gives a brand-new, zero-star repo. In practice, links to the repo (from the Pages site, forums and directories) are what get it crawled and ranked.

### 1.2 Topics

- Limits (GitHub Docs): lowercase letters, numbers and hyphens; 50 characters or fewer; **no more than 20 topics**.
- Each topic links the repo from `github.com/topics/{topic}`, and those pages are crawlable.
- Use a mix of kinds:
  - **Problem/domain:** `guitar-tabs`, `tablature`, `sheet-music`, `songbook`, `guitar`
  - **What it is:** `pdf-viewer`, `image-viewer`, `document-viewer`, `file-viewer`
  - **Unique formats:** `fax`, `dcx`, `tiff`
  - **Audience/cause:** `digital-preservation`, `retrocomputing`
  - **Platform/tech:** `windows`, `desktop-app`, `rust`, `gpui`
- Small topics such as `dcx` (3 repos), `fax` (149) and `guitar-tabs` (289) are where Riffle can actually appear near the top of the topic page. Huge topics such as `rust` (189k) and `windows` (141k) only help classification.
- Repo counts came from the GitHub search API (`topic:X`) on 2026-12-18. `fax-viewer` has 0 repos. Creating it is allowed but brings no traffic from the topic page.

### 1.3 README structure

GitHub facts (GitHub Docs, *About READMEs*): GitHub shows `.github/README.md`, then the root README, then `docs/README.md`. It builds an outline (table of contents) from the headings. Anything beyond **500 KiB is truncated**. Use relative links.

Recommendations. These are SEO best practice, not a GitHub rule.

- **H1 = name + what it is.** Example: `# Riffle: open, organize and read scanned guitar tabs on Windows`. Keep the logo, but put it inside or above a real text heading. An `<img>` alone gives crawlers only its `alt` text.
- **First paragraph (≤ 2 sentences)** names the two hooks in plain words: "Free Windows app for your guitar tab library: PDFs, images, **and the old 1990s PC fax files (Hayes JT FAX `.001`, SciFAX `.sci`, Intel DCX, G3 `.fax`) saved by Ulead iPhoto Plus 4.0, which modern viewers can't open.**"
- **H2s written the way people search:** "Download for Windows", "Open old .001 fax files (Hayes JT FAX, Ulead iPhoto Plus)", "Supported file formats" (a table of extension, origin program and notes), "Organize and read your tabs", "Print or save as PDF", "Build from source", "FAQ" (as plain content, with no FAQ schema expectation).
- Give screenshots descriptive `alt` text, for example "Riffle library showing guitar tab thumbnails".
- Link to the Pages site and to the format notes (`docs/re/fax-formats.md`). That document is unique content, so give it a descriptive H1 such as "Hayes JT FAX (.001) file format: reverse-engineering notes".

### 1.4 Social preview image

- GitHub Docs: PNG, JPG or GIF **under 1 MB**, at least **640×320**, and **1280×640 for best display**. It is shared only from public repos.
- **No API can set it.** The GitHub GraphQL schema has only the read-only fields `Repository.openGraphImageUrl` and `Repository.usesCustomOpenGraphImage`, and no mutation. The REST `PATCH /repos` has no such field. A community discussion requests a write endpoint. Upload it by hand in **Settings → General → Social preview**.
- GitHub renders the image at 1200×600 in `og:image`, so keep important content away from the edges (safe area of about 1200×600 centred in 1280×640).
- Design it to work as a tiny thumbnail: the wordmark, one line ("Open your old .001 fax tabs & PDFs on Windows") and a screenshot crop. Magnific can produce a background, but the text should be real type, not generated.

### 1.5 Homepage field and releases

- The homepage field is already set. It shows in the repo sidebar and links the two properties together.
- The latest-asset link format `/releases/latest/download/{asset-name}` is officially documented and only works for manually uploaded assets. Keep the asset name `Riffle-Setup.exe` stable across versions, or the site's download button will break.
- Release naming: tag `vX.Y.Z` with the title `Riffle X.Y.Z` (current), plus a release body that begins with a one-line plain summary. Mention new formats or features by their searchable names.

---

## 3. Details: GitHub Pages site SEO

### 2.1 Title and meta description

- **Title:** Google sets no length limit and truncates by device width. It recommends titles that are descriptive and concise, page-specific, not keyword-stuffed, with the site name at the start or end after a delimiter, and matching the visible H1. Proposed home title (~60 chars):
  `Riffle: guitar tab library & reader for Windows (free)`
  Proposed title for the fax landing page:
  `Open old .001 fax files on Windows 11 – Riffle (Hayes JT FAX, DCX)`
- **Meta description:** Google says "There's no limit on how long a meta description can be". Snippets are truncated to fit the device, and Google often writes its own from page text. Write a distinct, human summary per page, with no keyword lists. Proposed home description (~155 chars):
  `Free Windows app that opens, organizes, reads and prints your scanned guitar tabs — PDF, images and old 1990s fax files (.001, .sci, .dcx) nothing else opens.`

### 2.2 Canonical, Open Graph and Twitter

```html
<link rel="canonical" href="https://theclocker.github.io/riffle/">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Riffle">
<meta property="og:title" content="Riffle — guitar tab library & reader for Windows">
<meta property="og:description" content="Open, organize, read and print scanned guitar tabs: PDF, images and old 1990s fax files.">
<meta property="og:url" content="https://theclocker.github.io/riffle/">
<meta property="og:image" content="https://theclocker.github.io/riffle/img/og.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Riffle showing a library of guitar tab thumbnails">
<meta name="twitter:card" content="summary_large_image">
```

- **Canonical:** use an absolute URL (Google says not to use relative paths). Include it on the canonical page itself, as a self-referencing canonical. It is only accepted inside `<head>`.
- **OGP:** the required properties are `og:title`, `og:type`, `og:image` and `og:url`. The optional image properties are `og:image:width`, `:height`, `:alt`, `:type` and `:secure_url`.
- **Image size:** 1200×630 (≈1.91:1) is the common target. X/Twitter `summary_large_image` uses roughly 2:1, with a minimum of 300×157 and a maximum of 5 MB, and falls back to `og:*` tags when `twitter:*` tags are missing. **[unverified]**: X's developer page returned HTTP 402 to my fetch, so these numbers come from secondary sources. The 4096×4096 maximum often quoted could not be confirmed. Using the same 1200×630 PNG under 1 MB for both is safe.
- The repo social preview (1280×640) and the site OG image (1200×630) can share one design, exported at two sizes.

### 2.3 JSON-LD `SoftwareApplication`

Google rules (Search Central, *Software app*):

- **Required:** `name`; `offers.price` (set it to `0` for free apps); **and one of `aggregateRating` or `review`**.
- **Recommended:** `applicationCategory` and `operatingSystem`.
- `applicationCategory` must be one of Google's 22 supported values. For Riffle the most accurate is **`MultimediaApplication`**; `UtilitiesApplication` or `EntertainmentApplication` are alternatives.
- Review rules: ratings must be visible on the page. AggregateRating needs `ratingValue` plus `ratingCount` or `reviewCount`. "If the entity that's being reviewed controls the reviews about itself… ineligible for star review feature." Self-serving review rules are spelled out for LocalBusiness and Organization.

**Conclusion:** without real, visible user ratings, Riffle **cannot get the software-app rich result**. Do not invent ratings. Still add the markup: it is valid schema.org, costs nothing, and states the facts (free, Windows, download URL) unambiguously. Google's AI guide says structured data is "still worth using" for rich-result eligibility. Suggested markup:

```html
<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  "name": "Riffle",
  "description": "Free Windows app to open, organize, read and print scanned guitar tabs: PDF, PNG, JPEG, TIFF, GIF, BMP, WebP and 1990s PC fax files (Hayes JT FAX .001, SciFAX .sci, Intel DCX .dcx, G3 .fax) from Ulead iPhoto Plus 4.0.",
  "applicationCategory": "MultimediaApplication",
  "operatingSystem": "Windows 10, Windows 11",
  "url": "https://theclocker.github.io/riffle/",
  "downloadUrl": "https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe",
  "softwareVersion": "0.1.1",
  "screenshot": "https://theclocker.github.io/riffle/img/library.png",
  "image": "https://theclocker.github.io/riffle/img/og.png",
  "license": "https://github.com/theclocker/riffle/blob/main/LICENSE",
  "isAccessibleForFree": true,
  "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" },
  "author": { "@type": "Person", "name": "theclocker", "url": "https://github.com/theclocker" },
  "sameAs": ["https://github.com/theclocker/riffle"]
}
</script>
```

- Check the license URL and branch name, and keep `softwareVersion` in sync with releases. Otherwise leave it out, because stale data is worse than none.
- Confirm the supported Windows versions before stating them.
- Validate with the Rich Results Test and the Schema Markup Validator. The Rich Results Test will report the missing rating; that is expected.
- Optionally add a `WebSite` node with `name: "Riffle"`. Google lists `WebSite` structured data as one of the sources it uses for site names and title links.

### 2.4 FAQPage status (late 2026)

- August 2023: FAQ rich results were limited to "well-known, authoritative government and health websites".
- **7 May 2026: FAQ rich results stopped appearing in Google Search for all sites.** The deprecation notice was added on 8 May 2026 (Search Central changelog).
- June 2026: the FAQ report, the search-appearance filter and Rich Results Test support were removed. **15 June 2026: the FAQ documentation was removed.** Search Console API support ends in August 2026.
- FAQPage is still a valid schema.org type, and leftover markup does no harm. **Recommendation:** write a real on-page FAQ. Questions like "How do I open a .001 fax file?" or "Is Riffle free?" match long-tail queries and are good text for AI answers. Skip the FAQ markup, or keep it only for non-Google consumers.

### 2.5 robots.txt and sitemap on a project site

- A project site lives at `https://theclocker.github.io/riffle/`, a path on the shared `theclocker.github.io` host (GitHub Docs).
- Google: robots.txt "must be located at the root of the site host… It cannot be placed in a subdirectory." **So `/riffle/robots.txt` is ignored.** The only robots.txt that counts is `https://theclocker.github.io/robots.txt`, which would have to come from a user-site repo named `theclocker/theclocker.github.io`. Today it returns 404, which means "crawl everything". That is fine, so no action is needed.
  - To block a page, use `<meta name="robots" content="noindex">` on that page, as Google suggests when you can't edit the root.
  - To advertise a sitemap through robots.txt, you would need to create the user-site repo. That is optional.
- Sitemap: Google says you "might not need a sitemap" for a small site (~500 pages or fewer) that is well linked internally. **A one-page site doesn't need one.** With 3 or 4 pages, add `/riffle/sitemap.xml` and **submit it in Search Console**. Without submission, a sitemap "affects only descendants of the parent directory", which is fine here. Google ignores `<priority>` and `<changefreq>` and uses `<lastmod>` only when it is accurate.
- GitHub Pages serves `404.html` from the site root if one exists. **[unverified]** how this works for project sites in this research; it is not SEO-critical.

### 2.6 Search Console verification

- **URL-prefix property** `https://theclocker.github.io/riffle/` can use the HTML file, the **HTML tag**, Google Analytics, Tag Manager or DNS.
- **Domain properties are DNS-only**, so they are impossible on `github.io`.
- HTML tag rules: you "must be able to insert a tag into the `<head>` tag on your homepage", and the page must be reachable without logging in. Put `<meta name="google-site-verification" content="…">` in `/riffle/index.html`.
- The HTML file method also works: put the file in the site folder so that it is served at `/riffle/googleXXXX.html`. **[unverified]**: I expect Google to check the file under the property's prefix path, but did not test it. The meta tag is the safer choice.
- After verifying: submit the sitemap if there is one, run URL Inspection on each page, and request indexing.

### 2.7 Page speed and Core Web Vitals for a static page with screenshots

- **"Good" thresholds** at the 75th percentile, measured separately for mobile and desktop: **LCP ≤ 2.5 s, INP ≤ 200 ms, CLS ≤ 0.1** (web.dev).
- "**Don't lazy-load images that are likely to be in-viewport when the page loads, especially LCP images.**" Use `loading="lazy"` only on screenshots below the fold.
- "Add `width` and `height` attributes to all `<img>` tags" to prevent layout shift (CLS).
- Give the hero image (the likely LCP element) `fetchpriority="high"`.
- Serve screenshots as **WebP or AVIF** through `<picture>` with a PNG fallback, at roughly 2× the displayed width, plus `srcset`/`sizes` for mobile. Screenshots of a UI compress very well in lossless or near-lossless WebP.
- Self-host fonts with `font-display: swap` and preload only the one weight used above the fold. Keep the page free of render-blocking third-party scripts. A static page should pass easily.
- Test with PageSpeed Insights and Lighthouse. Field data in Search Console only appears once there is enough traffic.

---

## 4. Agentic and AI search (brief)

Google's own guide, *Optimizing your website for generative AI features*, says that optimizing for AI Overviews and AI Mode "is still SEO". In practice:

- **Create original, first-hand content.** Riffle's reverse-engineered fax-format notes are a strong example.
- Keep facts accurate and current, use clear headings, and stay crawlable and eligible for snippets.
- Google says **llms.txt, "AI schema", chunking and AI-specific rewrites are unnecessary**. Search does not use llms.txt, and having one neither helps nor hurts.
- No special schema is needed for generative AI search, but structured data is still useful for rich results.

GitHub's robots.txt currently allows the major AI crawlers (GPTBot, ClaudeBot, PerplexityBot and others) with `Crawl-delay: 1`. So the README is reachable for AI assistants, and a clear, factual README is what they will quote: name, what it opens, platform, price, and the install link.

---

## 5. Keyword strategy

### 5a. The fax file niche, where Riffle's gap is

Candidate queries, ordered roughly by intent strength. Search volumes were **not measured** because no keyword tool was available; treat the order as a judgement call **[unverified]**.

- open .001 fax file / .001 fax file viewer / how to open .001 fax file windows 10 / windows 11
- Ulead iPhoto Plus fax files / open iPhoto Plus 4 fax / iPhoto Plus replacement windows 10
- Hayes JT FAX viewer / JT FAX file / JTFax .001 / Hayes JTFax converter
- DCX file viewer / open .dcx fax file / Intel fax DCX to PDF
- SciFAX .sci file / open .sci fax image
- G3 .fax file viewer / open raw G3 fax
- old fax files to PDF / convert 1990s fax files / open old scanned faxes windows
- Combined with the guitar angle: "old guitar tab faxes", "scanned guitar tabs .001"

What ranks today (searches run 2026-12-18):

- **File-extension directories dominate**: filext.com, fileinfo.com, file-extensions.org, filemagic, fileformatdb and file.org.
  - file-extensions.org lists 16 meanings for `.001`. The top one is part 1 of a split archive (7-Zip). Fax data is one entry, with Ricoh FAX and Smartfax as examples, and the only viewer it suggests is XnView MP. Hayes JT FAX and Ulead are not mentioned.
  - reaConverter's ".001" page treats `.001` as an S-57 nautical-chart update, not a fax.
- **`.sci` is dominated by Scilab scripts.** SciFAX shows up only as a footnote, and no current dedicated SciFAX viewer was found.
- **Ulead iPhoto Plus**: Corel says its features "are now available in Corel's PaintShop Pro" and lists it under old products. One hobbyist page (smalltridesign.com) explains how to install iPhoto Plus 4 on Windows 7/10 by copying files from an old install. That page exists only because nothing else opens these files: **the gap Riffle fills.**
- **DCX**: IrfanView lists DCX, G3 and SFF, all **plug-in required**, and does **not** list `.001`/Hayes JT FAX, `.sci` or `.fax`. ElectraSoft's "Pcx-Dcx Fax Viewer" and XnView MP also open DCX. XnView's support for Hayes JT FAX and SciFAX is **[unverified]**; no source confirms it.
- Windows Fax and Scan stores faxes as TIFF and is now an optional feature, so it is irrelevant to these legacy formats.

The gap: **no current, free, maintained Windows app clearly says it opens Hayes JT FAX `.001`/`.002` multi-file documents, SciFAX `.sci` and Ulead iPhoto Plus faxes**, and the `.001` search results are diluted by split-archive meanings. Content that disambiguates in its first line ("a `.001` file that is a *fax* from Hayes JT FAX or Ulead iPhoto Plus, not a split archive") can rank, and directory listings can capture the rest.

**Page targeting:** build one dedicated page, `open-001-fax-files`.
- H1: "Open old .001 fax files on Windows (Hayes JT FAX, Ulead iPhoto Plus)".
- Contents: how to tell a fax `.001` from a split archive (header bytes or neighbouring `.002` files), the supported formats table, steps with screenshots, export to PDF/PNG, and a short FAQ.
- Plus the format-notes page for the technical long tail ("Hayes JT FAX file format", "JTFax header").

### 5b. The guitar tab and sheet music reader niche: competitive

Candidate queries:
- guitar tab organizer windows / organize guitar tabs pdf / guitar tab library app
- sheet music reader windows / pdf sheet music viewer windows 11 / forScore for windows / forScore alternative windows
- read scanned guitar tabs / two page sheet music viewer pc / print guitar tabs

Who ranks and competes:

| App | Windows? | Price | Focus | Gap vs Riffle |
|---|---|---|---|---|
| **forScore** | No: iPad/iPhone/Mac only | Paid | PDF score reader | "forScore for Windows" is a real query with no answer from forScore itself |
| **MobileSheets** | Yes (also Android/iOS/macOS) | Paid one-off ($12.99 in an older review) | PDF/sheet library and setlists | Paid; reviewers call its design dated |
| **enScore** (AirTurn) | Yes (Microsoft Store) | Free | PDF folders, performance lists | Store-only; no legacy image/fax formats |
| **SongbookPro** | Yes | Free plus paid upgrade | Chord and lyric charts | Not a scanned-PDF or image reader |
| **SongRepertoire** | Yes | Subscription | PDF/ChordPro/images | Subscription |
| Chordle, Tablature Organizer, Guitar Pro | Yes | Varies | Chord charts, tab text files, GP editing | Different file types |

- Riffle's angle is **free, open source, Windows-native, and built for *scanned* tabs as files on disk**: it browses folders like a drive, needs no import, and can also print and clean scans.
- Head terms like "sheet music app" are owned by roundups (windowsreport, windowscentral, soundbrenner, newzik), so aim for long-tail phrases and for **getting included in those roundups and on AlternativeTo**.
- Pricing and platform details come from review sites and aggregators, so **[unverified]** against the vendors.

### 5c. Keyword placement map

| Location | Primary terms |
|---|---|
| Repo description / Google title of repo | free Windows app, guitar tabs, PDF, 1990s fax, .001, Hayes JT FAX, DCX, Ulead iPhoto Plus |
| Repo topics | see section 1.2 |
| README H1 and first paragraph | guitar tabs, Windows, free, .001 fax files, Ulead iPhoto Plus 4.0 |
| Home `<title>` and H1 | guitar tab library & reader, Windows, free |
| Fax page `<title>` and H1 | open .001 fax files, Windows 11, Hayes JT FAX, Ulead iPhoto Plus, DCX |
| Format-notes page | Hayes JT FAX file format, .001/.002 multi-file fax, U32FAX.FIO |
| Image alt text and file names | `riffle-guitar-tab-library.webp`, `open-001-fax-file-windows.webp` |

---

## 6. Things I could not verify

- X/Twitter card image limits: the official page returned HTTP 402, and the 4096×4096 maximum is unconfirmed.
- Whether XnView MP really opens Hayes JT FAX `.001` or SciFAX `.sci`.
- Search volumes for any of the proposed queries.
- Whether fileinfo.com, filext.com and file-extensions.org accept software submissions.
- The weight Google gives new, zero-star GitHub repos; the effect of a winget listing or Bing Webmaster Tools.
- HTML-file verification under a project-site subpath. The meta tag is documented and safe.
- The exact Windows versions Riffle supports: check before putting them in `operatingSystem`.

---

## 7. Sources

Google Search Central
- Software app structured data: https://developers.google.com/search/docs/appearance/structured-data/software-app
- Review snippet guidelines: https://developers.google.com/search/docs/appearance/structured-data/review-snippet
- FAQ documentation (removed 15 June 2026; changelog): https://developers.google.com/search/updates
- FAQPage doc URL (formerly carried the notice): https://developers.google.com/search/docs/appearance/structured-data/faqpage
- Title links: https://developers.google.com/search/docs/appearance/title-link
- Snippets and meta descriptions: https://developers.google.com/search/docs/appearance/snippet
- Canonical / duplicate URLs: https://developers.google.com/search/docs/crawling-indexing/consolidate-duplicate-urls
- robots.txt location: https://developers.google.com/search/docs/crawling-indexing/robots/create-robots-txt
- Sitemaps overview: https://developers.google.com/search/docs/crawling-indexing/sitemaps/overview
- Build a sitemap: https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap
- Search Console verification: https://support.google.com/webmasters/answer/9008080
- AI optimization guide: https://developers.google.com/search/docs/fundamentals/ai-optimization-guide
- AI features and your website: https://developers.google.com/search/docs/appearance/ai-features

Secondary coverage of the FAQ retirement
- Search Engine Journal: https://www.searchenginejournal.com/google-drops-faq-rich-results-from-search/574429/

GitHub
- Topics: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics
- Social preview: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview
- GraphQL schema (read-only `openGraphImageUrl`, `usesCustomOpenGraphImage`): https://docs.github.com/public/fpt/schema.docs.graphql
- Community request for a social-preview write API: https://dev.to/devactivity/automating-github-social-previews-the-missing-api-for-modern-dev-workflows-4afh
- About READMEs: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes
- Linking to releases: https://docs.github.com/en/repositories/releasing-projects-on-github/linking-to-releases
- About GitHub Pages: https://docs.github.com/en/pages/getting-started-with-github-pages/about-github-pages
- github.com/robots.txt and repo page `<head>` (live fetch, 2026-12-18)

Open Graph, cards and performance
- Open Graph protocol: https://ogp.me/
- X summary_large_image (secondary, official page unreachable): https://frontendchecklist.io/rules/seo/twitter-cards
- Core Web Vitals: https://web.dev/articles/vitals
- Lazy loading, width/height, fetchpriority: https://web.dev/articles/browser-level-image-lazy-loading
- Image formats: https://web.dev/learn/images/

Keyword and competitor landscape
- .001 meanings: https://www.file-extensions.org/extension/001
- .001 as S-57 (reaConverter): https://www.reaconverter.com/convert/001_to_fax.html
- JTF / Hayes JT Fax: https://filext.com/file-extension/JTF
- SCI: https://filext.com/file-extension/SCI , https://fileinfo.com/extension/sci
- DCX: https://filext.com/file-extension/DCX , https://fileinfo.com/extension/dcx , https://www.softpedia.com/get/Office-tools/Other-Office-Tools/Pcx-Dcx-Fax-Viewer.shtml
- IrfanView formats: https://www.irfanview.com/main_formats.htm
- iPhoto Plus on Windows 7/10: https://www.smalltridesign.com/Trimaran-Articles/installing-iPhotoPlus-on-Win7.html
- Corel on iPhoto Plus: https://www.paintshoppro.com/en/pages/old-brands/iphoto-plus
- Windows Fax and Scan on Windows 11: https://mfax.to/blog/windows-fax-and-scan-windows-11/
- MobileSheets review: https://www.windowscentral.com/mobilesheets-review-making-it-easy-read-and-annotate-music
- enScore: https://airturn.com/blogs/apps/enscore-sheet-music-viewer
- forScore alternatives (Newzik, a competitor): https://newzik.com/en/resources-sheet-music-app/best-alternative-forscore
- Songbook apps for Windows: https://windowsreport.com/songbook-apps-pc/
- AlternativeTo sheet-music listing: https://alternativeto.net/feature/sheet-music
- Topic repo counts: GitHub search API `q=topic:{name}` (live, 2026-12-18)
