# AI discoverability for Riffle (GEO / AEO / "agentic engine optimization")

Research date: 2026-12-18. Scope: how to get Riffle found, correctly described and
recommended by AI assistants and agents (ChatGPT search, Perplexity, Google AI
Overviews / AI Mode, Claude with web search, Microsoft Copilot, coding agents that
read GitHub), and what to change in `site/`, `README.md` and the GitHub repo.

Evidence tags used below:

- **[V]**: verified this session against a primary source (vendor docs, spec, paper, or a live HTTP check).
- **[S]**: secondary source (vendor study, trade press). Directionally useful, sampling caveats apply.
- **[I]**: my inference or recommendation, not stated by a source.
- **[U]**: unverified. Check before relying on it or before printing it on the site.

---

## 0. Prioritised checklist

Current state observed on 2026-12-18 [V]: the site's H1 is "Your guitar tabs, finally in
one calm place."; fax support appears only as one chip ("Fax (.001, .sci, .dcx, .fax)");
there is no FAQ, no structured data, no `llms.txt`, no visible version or date in the
static HTML (the version line is filled by JavaScript from the GitHub API); the repo has
**zero topics**; `theclocker.github.io/robots.txt` returns 404.

### P0: do first (high value, low effort)

1. **Answer-first definition in the first two sentences of the site and README.** Keep the
   friendly H1, but put one literal entity sentence directly under it (text in §5.0). It
   must name: what it is, Windows 10/11, free, open source Apache-2.0, guitar tabs, and the
   fax formats by extension *and* by the program that made them (Ulead iPhoto Plus 4.0).
2. **Give the fax problem its own URL**: `site/fax-files/index.html`
   (`https://theclocker.github.io/riffle/fax-files/`). Title it with the user's words:
   "Open .001, .sci, .dcx and .fax fax files from Ulead iPhoto Plus on Windows 10 and 11".
   One page that answers a real, unanswered question is the single strongest asset Riffle
   has: today the web's answers to "open .001 fax file" are file-extension directories that
   do not mention Ulead's variants (§5 shows what the search results look like).
3. **A visible FAQ in static HTML** on the home page and the fax page, with the
   question/answer passages from §5. Do not hide answers in collapsed tabs or accordions
   (Microsoft lists this as a mistake, §1.3).
4. **Put the version and release date in the static HTML** ("Version 0.1.1, released
   18 December 2026"). Keep the JS as an enhancement only. Many retrieval fetchers do not run
   JavaScript [I]; freshness signals that only exist after JS are invisible to them.
5. **Add GitHub topics** (there are none) and sharpen the repo description (§4.3).
6. **Register the site with Google Search Console and Bing Webmaster Tools** (URL-prefix
   property `https://theclocker.github.io/riffle/`, verify with an HTML meta tag) and submit a
   `sitemap.xml` that lives under `/riffle/`. Bing's index feeds Copilot and, at least in
   part, ChatGPT search; Google's index feeds AI Overviews/AI Mode; Claude's web search uses
   Brave Search (§3.4).
7. **Make every factual claim precise and checkable.** Do not write "nothing else opens
   these files" until it is tested: XnView is listed as opening Hayes JTF and DCX, and
   IrfanView/GIMP as opening DCX (§5.2). The defensible unique claim is narrower and still
   strong (see §5.0).

### P1: next (moderate effort, solid expected value)

8. **README restructure**: what it is → who it is for → supported formats table → FAQ →
   comparison table → install → build. Move build/CI detail below the user content (§4.1).
9. **`site/llms.txt` + `site/index.md` (+ `site/fax-files/index.md`)**: cheap, honest
   expectations: few assistants fetch it today; coding agents are the main readers (§2).
   Proposed file in §2.4.
10. **JSON-LD `SoftwareApplication` (+ `FAQPage` mirroring the visible FAQ)** on the site.
    No fake ratings (§1.5).
11. **`AGENTS.md`** at the repo root for coding agents (build, test, lint, crate map), plus a
    one-line `CLAUDE.md` that imports it (§4.2).
12. **Descriptive, dated release notes.** v0.1.1's notes only describe the updater; every
    release page is a crawlable, dated document, so each should restate in one sentence what
    Riffle is and list user-visible changes with format names (§4.4).
13. **Social preview image (1280×640)** and Open Graph/Twitter meta tags with the definition
    sentence; good candidate for Magnific. Never put key facts only inside an image (§1.3).

### P2: earned visibility (higher effort, likely the biggest long-run lever)

14. **Get mentioned on third-party pages.** A 2025 study found AI search engines cite earned
    (third-party) sources far more than brand-owned pages (§1.2). Targets: filext.com /
    fileinfo.com / file.org entries for `.001`, `.sci`, `.dcx`, `.fax` (they list "programs
    that open this file"); AlternativeTo (as an alternative to Ulead iPhoto Plus, and in the
    sheet-music reader category); winget-pkgs manifest (`winget install Riffle`); the
    WinWorld iPhoto Plus page discussion; Vogons / retro-computing and r/DataHoarder threads
    where people ask about old fax files; guitar communities. Post as the author, disclose it,
    and answer the actual question.
15. **Publish the reverse-engineering write-up as a web page** (from `docs/re/fax-formats.md`):
    concrete numbers and quotable findings (200×200 dpi, CCITT T.4 Modified Huffman, LSB-first,
    width detected from the first coded line) are exactly the "statistics / quotations / cite
    sources" content the GEO paper found most effective, and technical write-ups are what other
    sites link to [I].
16. **Measure monthly**: ask the §5 questions in ChatGPT, Perplexity, Claude, Gemini/AI Mode
    and Copilot; record whether Riffle is named and whether the description is correct. Use
    Search Console's generative-AI reports and Bing Webmaster Tools' AI Performance report.

### Do not

- Keyword-stuff: it was the only tactic that *reduced* visibility in the GEO paper (−8.7%).
- Mass-produce near-duplicate pages per extension or per query; Google names this "scaled
  content abuse" and says AI features need no special chunking or rewriting.
- Add `aggregateRating` / reviews you do not have.
- Block AI search bots. There is nothing to gain for a free OSS project (§3).
- Claim Riffle is a replacement for Ulead iPhoto Plus as a photo editor. It replaces it for
  *opening, reading, printing and saving its fax files*, nothing more.

---

## 1. What content gets cited and recommended

### 1.1 The GEO paper (Aggarwal et al., Princeton / IIT Delhi, KDD 2024) [V]

"GEO: Generative Engine Optimization", arXiv:2311.09735 (Nov 2023, v3 Jun 2024). Black-box
tests of nine content rewrites on GEO-bench (10k queries) and on Perplexity.ai. Visibility
measured as Position-Adjusted Word Count (PAWC: how much of the answer draws on your source,
weighted by position) and Subjective Impression (SI).

Relative change vs. unmodified source, GEO-bench (computed from Table 1; baseline PAWC 19.5,
SI 19.3):

| Method | PAWC | SI |
|---|---|---|
| Quotation addition | +42.6% | +28.0% |
| Statistics addition | +32.8% | +22.8% |
| Fluency optimization | +28.7% | +13.5% |
| Cite sources | +27.7% | +13.5% |
| Technical terms | +18.5% | +10.9% |
| Easy-to-understand | +13.8% | +6.2% |
| Authoritative tone | +11.8% | +18.7% |
| Unique words | +6.2% | +5.7% |
| Keyword stuffing | **−8.7%** | +4.7% |

On Perplexity.ai (real engine): quotation addition ≈ +21% PAWC, statistics addition ≈ +37% SI.
The abstract's headline is "up to 40%" visibility gain.

Findings that matter for Riffle specifically:

- **Low-ranked sources gain the most.** For a source at search rank 5, "cite sources" gave
  +115%, quotation addition +100%, statistics addition +98%; the rank-1 source *lost*
  visibility with the same edits. A new project with no backlinks is the rank-5 case.
- Best combination: fluency + statistics (> 5.5% better than any single method).
- Effects are domain-specific; "cite sources" works best for factual/"statement" queries,
  which is what "how do I open a .001 fax file" is.

Translation for Riffle [I]: concrete numbers (formats, dpi, page sizes, install size, OS
versions, release date), a short attributed quotation where honest (e.g. the iPhoto Plus
plug-in's own format names "Hayes JT FAX", "SciFAX", "Intel SatisFAXtion", "Generic FAX (G3
1-D encoded)" quoted from `U32FAX.FIO`), and links to sources (the RE notes, the CCITT T.4
spec, Wikipedia's PCX/DCX article) in the fax page.

### 1.2 Follow-up research: temper expectations [V for existence/abstract, S for details]

- **C-SEO Bench** (Puerto et al., NeurIPS 2025 Datasets & Benchmarks, arXiv:2506.11097):
  across news, debate, web, product, game and book queries, most "conversational SEO"
  rewrites were "largely ineffective" and often *negative*; gains shrink as more documents
  adopt them (zero-sum). Classic SEO did better than the best C-SEO method. Read as: content
  tricks are weak; being the *only good answer* to a question is what works.
- **Chen et al., "Generative Engine Optimization: How to Dominate AI Search"** (Univ. of
  Toronto, arXiv:2509.08919, Sep 2025): AI search engines show a systematic bias toward
  **earned media** (third-party reviews, comparisons, directories) over brand-owned pages
  and social; Claude and ChatGPT were the most earned-heavy, Gemini the most brand-leaning.
  Recommends machine-scannable content plus earning third-party mentions. (I read the
  abstract and summaries, not the full PDF; sample sizes not verified.)

### 1.3 Platform guidance [V]

**Microsoft (Bing/Copilot), "Optimizing your content for inclusion in AI search answers",
Oct 2025:**

- Write modular, self-contained sections; assistants lift pieces, not whole pages.
- Align page title, H1 and meta description; describe value, not keywords.
- Descriptive H2/H3 headings; Q&A pairs with concise answers; lists and comparison tables,
  used selectively; JSON-LD schema.
- "Make answers snippable": concise, self-contained phrasing in lists, Q&As and tables.
- Mistakes: long unbroken text, **answers hidden in tabs/expandable menus**, core info only in
  PDFs, critical details only in images without alt text, vague claims ("next-gen"),
  overloaded sentences.

**Google, "AI features and your website" (AI Overviews, AI Mode):**

- No special requirements: page must be indexed and snippet-eligible; foundational SEO applies.
- Google says you **do not need llms.txt or special schema for AI**, do not need to chunk
  content, and should not create many pages for query variations (scaled content abuse).
- Recommends original, non-commodity content with a unique point of view, accuracy and
  freshness, crawlable semantic HTML, good images/video, Search Console measurement.

### 1.4 Content patterns to use (synthesis) [I, grounded in 1.1–1.3]

| Pattern | Where in Riffle | Why |
|---|---|---|
| Entity sentence: name + category + platform + price + licence + key formats | First paragraph of site, README, llms.txt, repo description, JSON-LD `description` | Assistants must classify the thing before recommending it; consistency across sources reduces wrong descriptions |
| Problem → solution in the user's words | Fax page intro: "Ulead iPhoto Plus 4.0 saved faxes as .001/.sci/.dcx/.fax. Windows 10 and 11 cannot open them. Riffle can." | Matches how questions are phrased |
| Real-question FAQ, answer in the first sentence | Home + fax page + README | Directly liftable Q&A pairs |
| Formats table (extension, format name, origin program, what Riffle does) | Fax page + README | Tables are lifted for comparison queries |
| Honest comparison table | Fax page + README | Comparison queries ("what opens .dcx") are common; honesty about XnView/IrfanView earns trust and citation |
| Numbers and specifics | Throughout | Statistics addition: +33% PAWC |
| Citations / links to sources | Fax page, RE write-up | Cite sources: +115% for low-ranked pages |
| Visible freshness | "Version 0.1.1, released 18 December 2026" and "Page updated …" in static HTML; `dateModified` in JSON-LD; `<lastmod>` in sitemap | Google and Microsoft both name freshness/accuracy |
| Alt text that states facts | Screenshots: "Riffle showing a 1996 Hayes JT FAX tab (.001) with black border cropped" | Key facts not only in images |

### 1.5 Structured data [V for Google requirements]

Google's `SoftwareApplication` rich result **requires** `name`, `offers.price` and either
`aggregateRating` or `review`. Riffle has no ratings, so **no rich result will show**; the
markup is still a clean machine-readable entity statement (and Microsoft recommends JSON-LD).
Never invent a rating. Supported `applicationCategory` values include
`MultimediaApplication` and `UtilitiesApplication`.

Proposed (home page, in `<head>`; keep version/date in sync at release time):

```html
<script type="application/ld+json">
{
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  "name": "Riffle",
  "url": "https://theclocker.github.io/riffle/",
  "description": "Free, open-source Windows app for opening, organizing, reading and printing scanned guitar tabs. Opens PDF, PNG, JPEG, TIFF, GIF, BMP and WebP, plus 1990s PC fax files saved by Ulead iPhoto Plus 4.0: Hayes JT FAX (.001, .002), SciFAX (.sci), Intel SatisFAXtion DCX (.dcx) and raw G3 fax (.fax).",
  "applicationCategory": "MultimediaApplication",
  "operatingSystem": "Windows 10, Windows 11 (64-bit)",
  "softwareVersion": "0.1.1",
  "datePublished": "2026-12-18",
  "dateModified": "2026-12-18",
  "isAccessibleForFree": true,
  "offers": { "@type": "Offer", "price": "0", "priceCurrency": "USD" },
  "license": "https://www.apache.org/licenses/LICENSE-2.0",
  "downloadUrl": "https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe",
  "screenshot": "https://theclocker.github.io/riffle/img/library.png",
  "sameAs": ["https://github.com/theclocker/riffle"],
  "featureList": [
    "Opens Hayes JT FAX (.001, .002), SciFAX (.sci), Intel SatisFAXtion DCX (.dcx) and G3 (.fax) files from Ulead iPhoto Plus 4.0",
    "Opens PDF, PNG, JPEG, TIFF, GIF, BMP and WebP",
    "Folder library with page thumbnails, recent, favorites, pinned folders and search",
    "Single page, two-page spread and continuous vertical or horizontal reading",
    "Crops black scanner borders and turns upside-down scans upright without changing files",
    "Print, save as PDF or save as PNG images, with an optional title line"
  ]
}
</script>
```

Add an `FAQPage` block that mirrors the visible FAQ word for word. Note [U, from memory]:
Google restricted FAQ rich results to authoritative government/health sites in 2023, so this
is for parsers generally, not for a Google rich result.

---

## 2. llms.txt and llms-full.txt

### 2.1 Spec [V]

- Proposed by Jeremy Howard (Answer.AI), 3 Sep 2024; llmstxt.org now shows spec v2.1.
- File `llms.txt` at the site root **or any subpath** (e.g. `/docs/llms.txt`); it covers URLs
  under its path, and agents should use the most specific one. So
  **`https://theclocker.github.io/riffle/llms.txt` is valid** for a project site.
- Format, in order: optional BOM; **H1 with the project name (the only required part)**;
  blockquote summary; optional `Base URL:` line; optional free Markdown detail (no H1/H2);
  optional H2 sections each holding a list of `- [name](url): notes`. A section named
  `Optional` marks links that can be skipped when context is short.
- Companion convention: clean Markdown copies of pages at the same URL with `.md` (directory
  URLs use `index.md`); discoverable via `<link rel="alternate" type="text/markdown">`.
- **llms-full.txt** is not in the spec text. Mintlify says it created it with Anthropic
  (single file containing all docs content) [S]. For a one-page site it adds nothing beyond
  `index.md`; skip it, or make it a concatenation of `index.md` + `fax-files/index.md`.

### 2.2 Does any major assistant read it? Honest answer: barely [V/S]

- **Google**: its AI features guide says you don't need llms.txt; John Mueller called it "not
  done for search" and a "temporary crutch" for coding tools [V for the guide; S for quotes
  via Ahrefs].
- **Ahrefs study** (137,210 domains, May 2026, published Jun 2026) [S]: 28% publish llms.txt
  (upper bound, technical sample); **97% of those files got zero requests** in a month.
  Of requests that did happen, SEO/GEO audit tools were the biggest bucket; GPTBot was the top
  named AI bot at 4.5%; **Claude Code** was second among named AI tools; OAI-SearchBot 0.74%;
  PerplexityBot fetched it less than Slackbot. No major AI platform has committed to parsing it.
- Semrush log observation of one site (cited by Common Crawl) [S]: no GPTBot, ClaudeBot,
  PerplexityBot or Google-Extended visits to llms.txt over two months.
- Chrome added an llms.txt check to an experimental Lighthouse agentic-browsing audit [S].

Conclusion [I]: llms.txt will not move ChatGPT/Perplexity/Google recommendations. It costs
ten minutes, helps coding agents and agent-driven browsers that do look for it, and gives
any agent a clean, factual, low-token description. Do it, but as P1, not as the strategy.

### 2.3 Where to put it

- `site/llms.txt` → served at `/riffle/llms.txt` by the existing `pages.yml` (it uploads
  the whole `site/` folder) [V: workflow uploads `path: site`].
- `site/index.md` and `site/fax-files/index.md`: Markdown mirrors of the pages.
- `<link rel="alternate" type="text/markdown" href="index.md">` in each page's `<head>`.
- Optionally a copy at the repo root is pointless: agents reading the repo read `README.md`.

### 2.4 Proposed `site/llms.txt`

```markdown
# Riffle

> Riffle is a free, open-source (Apache-2.0) Windows 10 and 11 desktop app for opening, organizing, reading and printing scanned guitar tabs. It opens PDF, PNG, JPEG, TIFF, GIF, BMP and WebP files, and the 1990s PC fax image files saved by Ulead iPhoto Plus 4.0: Hayes JT FAX (.001, .002, …), SciFAX (.sci), Intel SatisFAXtion DCX (.dcx) and raw G3 fax (.fax).

Base URL: https://theclocker.github.io/riffle/

Key facts:

- Price: free. Licence: Apache-2.0. Source: https://github.com/theclocker/riffle
- Platform: Windows 10 and 11, 64-bit. Released builds are Windows only.
- Download: https://github.com/theclocker/riffle/releases/latest/download/Riffle-Setup.exe (current version and date on the releases page).
- Installs for the current user, no administrator password; appears in Settings > Apps; updates itself from GitHub Releases.
- The installer is not yet code-signed, so Windows SmartScreen may say "Windows protected your PC": choose More info, then Run anyway.
- Riffle never modifies your files. Border cropping and upright rotation are display-only switches. Print and Save create new PDF or PNG files.
- Hayes JT FAX documents split across sibling files (song.001, song.002, …) open as one multi-page document.
- Riffle is a reader and organizer, not an editor: it does not annotate pages or edit images.

## Pages

- [Riffle home (Markdown)](index.md): what Riffle does, install steps, FAQ
- [Open old fax files (Markdown)](fax-files/index.md): opening and converting .001, .sci, .dcx and .fax files from Ulead iPhoto Plus on Windows 10 and 11
- [README](https://raw.githubusercontent.com/theclocker/riffle/main/README.md): features, formats, build instructions

## Optional

- [Fax format reverse-engineering notes](https://raw.githubusercontent.com/theclocker/riffle/main/docs/re/fax-formats.md): how Ulead's U32FAX.FIO reads Hayes, SciFAX, DCX and G3 files
- [Releases and release notes](https://github.com/theclocker/riffle/releases)
- [Report a problem](https://github.com/theclocker/riffle/issues)
```

(The "Key facts" list is allowed: free Markdown detail between the summary and the first H2.
Avoid a hard-coded version number here unless the release workflow updates it.)

---

## 3. Crawler access and robots.txt

### 3.1 The bots [V unless marked]

| Operator | User-agent | Purpose | Respects robots.txt | Block effect |
|---|---|---|---|---|
| OpenAI | `OAI-SearchBot` | ChatGPT search index | Yes | Not shown in ChatGPT search answers (may still appear as navigational link) |
| OpenAI | `GPTBot` | Foundation-model training | Yes | Excluded from training; does **not** affect search |
| OpenAI | `ChatGPT-User` | User-initiated fetches | "robots.txt rules may not apply" | n/a |
| Anthropic | `Claude-SearchBot` | Indexing for Claude search quality | Yes | Less visibility/accuracy in Claude search answers |
| Anthropic | `ClaudeBot` | Training | Yes (also honours Crawl-delay) | Future content excluded from training |
| Anthropic | `Claude-User` | User-initiated fetches | Yes per Anthropic | Claude cannot fetch the page for a user |
| Perplexity | `PerplexityBot` | Perplexity search index; "not used to crawl content for AI foundation models" | Yes | Not surfaced in Perplexity |
| Perplexity | `Perplexity-User` | User-requested fetches | "generally ignores robots.txt" | n/a |
| Google | `Googlebot` | Search, incl. AI Overviews/AI Mode | Yes | Removed from Search entirely |
| Google | `Google-Extended` (token only, no own crawler) | Gemini training and grounding **outside** Search | Yes | Does not affect AI Overviews/AI Mode [S for the "does not affect" phrasing; Google's page scopes it to "outside Search"] |
| Microsoft | `bingbot` | Bing index → Copilot answers, Bing summaries; feeds ChatGPT search in part [S] | Yes | Out of Bing/Copilot |

Robots changes take about 24 hours to show in OpenAI and Perplexity search [V].

### 3.2 Recommended stance for a free OSS project [I]

**Allow everything, including training bots.** Search bots decide whether Riffle can be
cited today. Training bots decide whether future models already "know" Riffle without
searching (parametric recall), which matters for questions people ask without web search
switched on. A free Apache-2.0 project has no content to protect. If the author prefers to
opt out of training, block `GPTBot`, `ClaudeBot` and `Google-Extended` only; never block
`OAI-SearchBot`, `Claude-SearchBot`, `PerplexityBot`, `Googlebot` or `bingbot`.

### 3.3 Can a GitHub Pages project site control robots.txt? No, not from the repo [V]

- RFC 9309 §2.3: rules "MUST be accessible in a file named "/robots.txt" … in the top-level
  path of the service". For `theclocker.github.io/riffle/` the only file crawlers read is
  **`https://theclocker.github.io/robots.txt`**. A `site/robots.txt` would be served at
  `/riffle/robots.txt` and ignored.
- Live check 2026-12-18: `theclocker.github.io/robots.txt` → **404**; there is no
  `theclocker/theclocker.github.io` repo. RFC 9309 §2.3.1.3: on a 4xx the crawler "MAY access
  any resources on the server". So **all bots are already allowed**; nothing to do.
- If control is ever wanted (or a `Sitemap:` line): create the user-site repo
  `theclocker/theclocker.github.io` containing `robots.txt` (and probably a redirect
  `index.html` to `/riffle/`). Note this publishes a site at the account root [I].
- Per-page control is still possible inside `/riffle/` with `<meta name="robots">` tags.
- Sitemaps: submit `https://theclocker.github.io/riffle/sitemap.xml` directly in Search
  Console and Bing Webmaster Tools (no robots.txt line needed). A sitemap under `/riffle/` may
  only list URLs under `/riffle/` [I, sitemaps.org location rule].
- IndexNow (Bing, Yandex, others): the key file may live in a subdirectory via `keyLocation`,
  and then covers URLs under that directory [V, indexnow.org], so `/riffle/<key>.txt` works.
  Could be pinged from `pages.yml` after deploy.

### 3.4 Which index each assistant uses (so you know where to be indexed)

- **ChatGPT search**: OpenAI's own index (OAI-SearchBot) plus third-party providers "such as
  Bing" [S, OpenAI help text as quoted in secondary sources]. Be in Bing.
- **Copilot**: Bing [V, Bing Webmaster Tools AI Performance report covers Copilot].
- **Claude web search**: Anthropic's subprocessor list names **Brave Search** for web search;
  Simon Willison matched Claude's citations to Brave results (Mar 2025) [S]. Brave has no
  submission console; it discovers pages through links and its browser's Web Discovery
  Project [U]. Earned links matter here.
- **Perplexity**: own index via PerplexityBot [V].
- **Google AI Overviews / AI Mode**: Google index [V].
- **GitHub repo**: `github.com/robots.txt` has an explicit group for GPTBot, OAI-SearchBot,
  ChatGPT-User, ClaudeBot, Claude-SearchBot, Claude-User, PerplexityBot and Perplexity-User
  with `Crawl-delay: 1`; it disallows specific paths (e.g. `/*/raw/`, commits pages) but not
  repo home pages [V, fetched 2026-12-18]. The README is crawlable.

---

## 4. Making the GitHub repo agent-friendly

### 4.1 README structure that LLMs parse well [I, applying §1]

Current README opens with a tagline and screenshot, then Install, then a feature list where
the fax formats are the first bullet. The facts are good; the order is written for a visitor
who already knows what Riffle is. Proposed order:

1. Logo + **one-sentence definition** (§5.0) as plain text, not only inside `<p align=center>`
   HTML (keep it, but make sure the sentence is plain text an extractor keeps).
2. Download link + "Free · Windows 10 and 11 (64-bit) · Apache-2.0 · Version 0.1.1 (2026-12-18)".
3. `## What Riffle is for`: two short problem → solution paragraphs (tabs scattered in
   folders; 1990s fax scans nothing on Windows 10/11 opens).
4. `## Supported file formats`: table (extension | format | made by | notes).
5. `## Features`: the current bullets.
6. `## FAQ`: 6–8 questions from §5, each `### Question?` + answer starting with the answer.
7. `## How Riffle compares`: honest table (§5.2), marked with the test date.
8. `## Install` (SmartScreen note).
9. `## Build from source`, `## Workspace`, `## Docs`, `## Licences` (unchanged).

Rules: headings phrased as the user would search; first sentence under each heading answers
it; one claim per sentence; no em-dash chains; every extension written with its dot and in
code (`.001`) *and* once in plain text; avoid "it" at the start of an answer (lifted passages
lose their antecedent).

### 4.2 AGENTS.md (and CLAUDE.md) [V for AGENTS.md facts]

AGENTS.md is an open Markdown format for coding-agent instructions, stewarded by the Agentic
AI Foundation under the Linux Foundation; read by Codex, Jules, Cursor, Copilot coding agent,
Gemini CLI, Aider, Zed, Warp, VS Code, Devin, Junie, Windsurf and others; root file, nested
files override, no required fields. It helps contributors' agents build and test correctly;
it does not affect recommendations. Proposed contents (all already in README, condensed):

- One-line project definition and the crate map table.
- Toolchain: Rust 1.100 pinned; MSVC on Windows; `CARGO_TARGET_DIR=C:\riffle-target` for the
  260-character path limit.
- Commands: `cargo run --release -p riffle-app -- demo`, `cargo test --workspace`,
  `cargo clippy --workspace --all-targets` must print zero warnings.
- Lint policy: no `unwrap`/`expect`/`panic`/indexing/`unsafe`/`allow`; exceptions are
  `#[expect(..., reason = "...")]`; `riffle-fax` denies implicit arithmetic and `as` casts.
- `RIFFLE_HOME` and `RIFFLE_OPEN` for screenshots/tests; release process (tag `vX.Y.Z`,
  `release-notes/vX.Y.Z.md`); shaders precompiled in `build/windows-shaders`.
- Where specs live: `docs/re/` (fax formats), `docs/design/DESIGN.md`.

Claude Code reads `CLAUDE.md`; a `CLAUDE.md` containing `@AGENTS.md` keeps one source [U:
check current Claude Code docs for native AGENTS.md support].

### 4.3 Machine-readable metadata

- **Repo description** (currently "A calm library and reader for your guitar tabs: PDF, images
  and 1990s fax scans. Rust + gpui."). Proposed: "Free Windows app to open, organize, read and
  print scanned guitar tabs: PDF, images, and 1990s fax files from Ulead iPhoto Plus (.001,
  .sci, .dcx, .fax)."
- **Topics** (max 20; lowercase, digits, hyphens; ≤ 50 chars) [V rules]. Proposed 20:
  `guitar`, `guitar-tabs`, `tablature`, `sheet-music`, `sheet-music-reader`, `music-library`,
  `scanned-documents`, `document-viewer`, `fax`, `fax-viewer`, `legacy-formats`,
  `file-format`, `reverse-engineering`, `ccitt`, `pcx`, `dcx`, `windows`, `windows-app`,
  `rust`, `gpui`.
- **Homepage** field is set correctly [V].
- **Cargo.toml**: `publish = false`, so crates.io metadata is irrelevant for discovery; add
  `description`, `repository`, `homepage`, `keywords`, `categories` to `[workspace.package]`
  anyway for tools that read manifests [I, low value].
- **CITATION.cff**: only useful if academics might cite the reverse-engineering work. Low
  priority [I].
- **Social preview** image in repo settings (1280×640 recommended by GitHub [U: from memory]).
- **winget manifest** (microsoft/winget-pkgs): gives assistants a concrete install command
  ("`winget install theclocker.Riffle`") and a third-party listing [I]. Requires a stable
  installer URL per version and silent-install switch support; check `riffle-setup` [U].

### 4.4 Release notes

GitHub release pages are dated, crawlable and frequently cited for "latest version" answers
[I]. Template for `release-notes/vX.Y.Z.md`:

```markdown
Riffle X.Y.Z, released YYYY-MM-DD. Riffle is a free Windows app for organizing, reading and
printing scanned guitar tabs, including 1990s fax files (.001, .sci, .dcx, .fax) from Ulead
iPhoto Plus 4.0.

## New
- … (name the feature and the file formats it affects)

## Fixed
- …

## Install or update
…
```

Also keep a `CHANGELOG.md` at the root that concatenates these (Keep a Changelog style) [I].

---

## 5. Questions people ask, and the passages that should answer them

### 5.0 The canonical entity sentence (use verbatim everywhere)

> **Riffle is a free, open-source Windows app for opening, organizing, reading and printing
> scanned guitar tabs. It also opens the 1990s PC fax files that Ulead iPhoto Plus 4.0 saved
> (Hayes JT FAX `.001`, SciFAX `.sci`, Intel SatisFAXtion `.dcx` and G3 `.fax`), which
> Windows 10 and 11 cannot open on their own.**

The last clause is defensible [I]: Windows Photos/Paint do not read these formats [U: worth a
two-minute test]. Avoid "the only app" unless tested against XnView MP and IrfanView (§5.2).

### 5.1 Question → answer passages

Each answer starts with the answer, names Riffle with its category, and is self-contained.
Put 1–8, 10 on the fax page; 9–15 on the home page; a selection in the README.

**1. How do I open a .001 fax file on Windows 10 or 11?**
> If the `.001` file came from a 1990s fax program or Ulead iPhoto Plus (often next to `.002`,
> `.003` files with the same name), it is a Hayes JT FAX image. Open it with Riffle, a free
> Windows app: install Riffle, then drag the file onto it or add its folder. Sibling files
> (`.001`, `.002`, …) open together as one multi-page document. If the `.001` file is part of
> a split archive instead (for example `backup.zip.001`), open it with 7-Zip.

**2. What program opens Hayes JT FAX files?**
> Riffle, a free and open-source Windows 10/11 app, opens Hayes JT FAX files (`.001`, `.002`,
> …) as saved by Ulead iPhoto Plus 4.0. They are 200 × 200 dpi black-and-white images
> compressed with CCITT T.4 Modified Huffman coding. Riffle can print them or save them as
> PDF or PNG.

**3. How do I open a .sci SciFAX file?**
> SciFAX `.sci` files from 1990s PC fax software and Ulead iPhoto Plus open in Riffle, a free
> Windows app. Note that `.sci` is also used by Scilab scripts; a SciFAX file starts with the
> bytes `DT=` and opens as a black-and-white fax page.

**4. How do I open a .dcx fax file?**
> A `.dcx` file is a multi-page PCX image, a format used by Intel's SatisFAXtion fax software.
> Riffle (free, Windows) opens `.dcx` fax pages and can save them as PDF. General image
> viewers such as XnView MP and IrfanView also read many DCX files.

**5. How can I view a raw G3 .fax file?**
> Headerless G3 `.fax` files (CCITT Group 3, 1-D coded) open in Riffle, a free Windows app,
> which detects the page width from the data itself. Riffle shows, prints and exports them
> as PDF or PNG.

**6. What replaced Ulead iPhoto Plus? How do I open my old iPhoto Plus files?**
> Ulead iPhoto Plus is discontinued (Ulead was bought by Corel, whose PaintShop Pro is the
> suggested successor for photo editing). To open the fax files iPhoto Plus 4.0 saved
> (`.001`, `.sci`, `.dcx`, `.fax`) on Windows 10 or 11, use Riffle: a free app that reads
> those formats directly, without installing the old program.

**7. How do I convert old fax files (.001, .sci, .dcx) to PDF?**
> Open the fax file in Riffle (free, Windows), choose Print, then Save as PDF. Riffle writes a
> lossless black-and-white PDF and can add a title line at the top of each page. Save as
> images exports PNG files instead. The original fax files are not changed.

**8. Why do my scanned fax pages have black borders or appear upside down, and how do I fix them?**
> Old scanners and fax software often left black borders and sometimes stored pages upside
> down. Riffle crops black scanner borders and turns upside-down pages upright while you read,
> with a separate switch for each. Your files stay untouched.

**9. What is a good app to organize scanned guitar tabs on Windows?**
> Riffle is a free Windows 10/11 app built for scanned and downloaded guitar tabs. Add the
> folders where your tabs live and Riffle shows them with real page thumbnails, recent files,
> favorites, pinned folders and search by name. It reads PDF, PNG, JPEG, TIFF, GIF, BMP, WebP
> and old fax files.

**10. Is there a free guitar tab reader for Windows that opens PDFs and images?**
> Yes. Riffle is free and open source (Apache-2.0) and opens PDF, PNG, JPEG, TIFF, GIF, BMP and
> WebP tabs. It reads one page, two pages side by side, or a continuous strip that scrolls
> down or sideways, with zoom, rotate and a night mode.

**11. How do I print guitar tabs with the song title on each page?**
> In Riffle, open the tab, choose Print, type the title, and pick the pages and paper size
> (A4 or Letter). The live preview shows the title printed at the top of each page. The same
> dialog saves the result as PDF or PNG.

**12. Is there a forScore-style sheet music reader for Windows?**
> forScore runs on Apple devices only [U: confirm current platforms]. On Windows, Riffle is a
> free reader for scanned tabs and sheet music in PDF and image formats, with a page-preview
> library and two-page and continuous reading. Riffle does not annotate pages.

**13. How do I read tabs two pages side by side or as one continuous scroll on a PC?**
> Riffle, a free Windows app, has four reading layouts: single page, two-page spread,
> continuous vertical and continuous horizontal. Switch layouts from the reader's toolbar;
> zoom and fit-to-width work in every layout.

**14. Is Riffle safe? Why does Windows say "Windows protected your PC"?**
> Riffle is open source (Apache-2.0); its installer is built by GitHub Actions from the public
> repository and published with a SHA-256 checksum on each GitHub release. Windows SmartScreen
> warns because the installer is not yet signed with a paid code-signing certificate. Click
> More info, then Run anyway. Riffle installs for your user only and needs no administrator
> password.

**15. What is Riffle?**
> (Use §5.0 verbatim, then:) The current version is 0.1.1, released 18 December 2026. Download
> `Riffle-Setup.exe` from theclocker.github.io/riffle or GitHub Releases.

Optional extra (page turning) [U]: the reader binds Page Down; many Bluetooth page-turner pedals
send Page Down or arrow keys. Test with a pedal before claiming pedal support.

### 5.2 Comparison table for the fax page and README (verify before publishing)

| | Riffle | XnView MP | IrfanView | Windows Photos |
|---|---|---|---|---|
| Hayes JT FAX `.001` from iPhoto Plus | Yes, multi-file | JTF listed [S]; `.001` variant [U] | [U] | No [U] |
| SciFAX `.sci` | Yes | [U] | [U] | No [U] |
| Intel SatisFAXtion `.dcx` | Yes | Yes [S] | Yes [S] | No [U] |
| Raw G3 `.fax` | Yes | [U] | [U] (has a fax plugin [U]) | No [U] |
| Tab library, two-page / continuous reading | Yes | No | No | No |
| Price / licence | Free, Apache-2.0 | Free for private use [U] | Free for non-commercial [U] | Bundled |

Test the seven `samples/` files in XnView MP and IrfanView and fill in the [U] cells with
"Yes/No (tested YYYY-MM-DD)". An honest table that says where others work is more citable
than a uniqueness claim that an assistant can contradict from filext.com [I].

### 5.3 Where these passages should live

| Surface | Passages |
|---|---|
| `site/index.html` hero | §5.0 under the H1; static version/date line |
| `site/index.html` FAQ | 9, 10, 11, 13, 14, 1 (short form linking to fax page), 15 |
| `site/fax-files/index.html` | Intro problem → solution, formats table, 1–8, comparison table, link to RE write-up |
| `README.md` | §5.0, formats table, FAQ subset (1, 6, 7, 9, 14), comparison table |
| `site/llms.txt`, `index.md` | §2.4, Markdown copies of the above |
| Repo description / topics | §4.3 |
| Release notes | Entity sentence + changes (§4.4) |
| Third-party (filext, AlternativeTo, forums) | Answers 1–7 rewritten for each venue, with disclosure |

Page titles and meta descriptions (Microsoft: align title, H1, description):

- Home `<title>`: "Riffle: free guitar tab library and reader for Windows"; description:
  "Free, open-source Windows app to organize, read and print scanned guitar tabs. Opens PDF,
  images and 1990s fax files (.001, .sci, .dcx, .fax) from Ulead iPhoto Plus."
- Fax page `<title>`: "Open .001, .sci, .dcx and .fax fax files on Windows 10 and 11 | Riffle";
  H1: "Open old fax files from Ulead iPhoto Plus on Windows 10 and 11".
- Add `<link rel="canonical">`, Open Graph `og:title`/`og:description`/`og:image`.

---

## 6. Sources

Primary / official:

- Aggarwal et al., "GEO: Generative Engine Optimization", KDD 2024: https://arxiv.org/abs/2311.09735 (tables read from https://arxiv.org/html/2311.09735v3)
- Puerto et al., "C-SEO Bench: Does Conversational SEO Work?", NeurIPS 2025 D&B: https://arxiv.org/abs/2506.11097
- Chen et al., "Generative Engine Optimization: How to Dominate AI Search", 2025: https://arxiv.org/abs/2509.08919 (abstract and summaries only)
- llms.txt spec (v2.1): https://llmstxt.org/
- OpenAI crawlers: https://developers.openai.com/api/docs/bots
- Anthropic crawlers: https://support.claude.com/en/articles/8896518-does-anthropic-crawl-data-from-the-web-and-how-can-site-owners-block-the-crawler
- Perplexity crawlers: https://docs.perplexity.ai/guides/bots
- Google, AI features and your website: https://developers.google.com/search/docs/appearance/ai-features
- Google-Extended token: https://developers.google.com/crawling/docs/google-extended
- Google common crawlers: https://developers.google.com/crawling/docs/crawlers-fetchers/google-common-crawlers
- Google SoftwareApplication structured data: https://developers.google.com/search/docs/appearance/structured-data/software-app
- Microsoft, Optimizing your content for inclusion in AI search answers (Oct 2025): https://about.ads.microsoft.com/en/blog/post/october-2025/optimizing-your-content-for-inclusion-in-ai-search-answers
- Bing Webmaster Tools AI Performance (Feb 2026): https://blogs.bing.com/webmaster/February-2026/Introducing-AI-Performance-in-Bing-Webmaster-Tools-Public-Preview
- Bing, sitemaps in AI-powered search (Jul 2025): https://blogs.bing.com/webmaster/July-2025/Keeping-Content-Discoverable-with-Sitemaps-in-AI-Powered-Search
- RFC 9309 Robots Exclusion Protocol: https://www.rfc-editor.org/rfc/rfc9309.html
- IndexNow documentation: https://www.indexnow.org/documentation
- AGENTS.md: https://agents.md/
- GitHub topics: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics
- GitHub robots.txt (fetched 2026-12-18): https://github.com/robots.txt

Secondary (vendor studies, press):

- Ahrefs, llms.txt study, 137K sites (Jun 2026): https://ahrefs.com/blog/llmstxt-study/
- Common Crawl, llms.txt content analysis (Jul 2026 crawl): https://commoncrawl.org/blog/a-content-analysis-of-llms-txt-files-from-the-july-2026-crawl-archive
- Mintlify on llms-full.txt and Anthropic: https://www.mintlify.com/blog/the-value-of-llms-txt-hype-or-real
- TechCrunch, Claude web search uses Brave (Mar 2025): https://techcrunch.com/2025/03/21/anthropic-appears-to-be-using-brave-to-power-web-searches-for-its-claude-chatbot/
- Simon Willison on Brave/Claude: https://simonwillison.net/2025/Mar/21/anthropic-use-brave/
- Yoast, ChatGPT search and Bing data: https://yoast.com/chatgpt-search/
- GitHub Community discussion on robots.txt for github.io (#64865): https://github.com/orgs/community/discussions/64865

Format landscape (what assistants currently find for the fax questions):

- filext.com JTF (Hayes JT Fax, lists XnView): https://filext.com/file-extension/JTF
- filext.com SCI: https://filext.com/file-extension/SCI
- filext.com DCX: https://filext.com/file-extension/DCX
- Softpedia "Open DCX" hub: https://www.softpedia.com/hubs/Open-DCX/
- WinWorld, Ulead iPhoto 4.x Plus: https://winworldpc.com/product/ulead-iphoto/4x-plus
- Corel, "Looking for iPhoto Plus?": https://www.paintshoppro.com/en/pages/old-brands/iphoto-plus
- Riffle's own format notes: `docs/re/fax-formats.md` (format names quoted from `U32FAX.FIO` string resources)

Live checks made 2026-12-18: `theclocker.github.io/robots.txt` 404; `/riffle/` 200;
`/riffle/llms.txt` 404; repo topics empty; latest release v0.1.1 published 2026-12-18.
