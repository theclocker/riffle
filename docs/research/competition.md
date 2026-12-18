# Competitive landscape: tab / sheet-music readers and writers

Researched 2026-12-18 by web search. Prices are USD list prices unless noted. They change often and vary by region and app store. **[unverified]** marks a claim I could not confirm on a primary source, or where sources disagree. Numbers in brackets such as [12] point to the Sources list at the end.

Context: Riffle is a free, open-source, offline Windows desktop reader for scanned guitar tabs. It opens PDFs, images and 1990s fax-format scans, and has a library, page layouts, scan cleanup, printing and PDF export. The question is where tab *writing*, multi-instrument support, mobile apps and AI-agent (MCP) integration would place it against the market.

---

## 1. Gap analysis (read this first)

### What the market already does well (don't fight it)

- **Paid PDF readers on iPad.** forScore ($24.99 plus optional Pro at $14.99/yr) [1], MobileSheets ($15.99 per platform) [2], Newzik [3] and piaScore [4] are mature. They cover annotation, setlists, page turners and Bluetooth pedals. They are generic PDF readers, though: none treats tab as data, and none cleans up old scans.
- **Paid tab editors.** Guitar Pro 8 ($69.95 one-time, Windows/macOS) [5][6] is the de facto standard, and its `.gp` format is the lingua franca. Songsterr ($9.99/mo) [7] and Ultimate Guitar Pro (about $40–60/yr) [8] own the online tab catalogs.
- **Free notation with tab.** MuseScore Studio 4.x (GPL, desktop only) [9][10] has real tab support: hammer-ons, pull-offs, tapping, TablEdit import (4.6), and dive lines and capo modes (4.7, May 2026). TuxGuitar 2.x (LGPL, Java) [11] and Power Tab Editor 2 (GPL-3, v2.0.22, June 2025) [12] are free tab editors with dated user experience.
- **Audio-to-tab AI.** Klangio Guitar2Tabs [13], Songsterr AI [14], Moises [15], Chordify [16] and AnthemScore [17] all exist and improve every quarter. This is a crowded, cloud-heavy, subscription market.

### The gaps

| # | Gap | Evidence | Fit for Riffle |
|---|-----|----------|----------------|
| **G1** | **Turning a scanned or photographed tab into editable, playable tab, offline and free.** Nothing does this well. | Audiveris *detects* tab staves and then **skips them** (opt-in since 5.3) [18]. Newzik Maestria requires you to **remove tab staves** before converting [3]. Klangio Scan2Notes says tabs and drums are **not supported** [19]. ScanScore's documentation never mentions tab [20]. Soundslice reads tab best-effort: standard guitar and 4-string bass tuning only, no bends, slides, hammer-ons or harmonics, and tab-only scores carry "caveats" [21]. The only product that advertises it is SmartScore 64 Guitar Edition ($99, desktop, legacy UI) [22]. A 2024 Scoring Notes OMR shoot-out did not test tab at all [23]. | **Very high. This is the differentiator.** Riffle already owns scan ingestion, cleanup and fax-format decoding, the hardest front half of the pipeline. Tab is also far easier to recognize than staff notation: digits on N horizontal lines. |
| **G2** | **A free, modern, cross-platform tab *editor* with good UX.** | Free options are TuxGuitar (Java/SWT, aging UI), Power Tab 2 (functional but niche) and MuseScore (notation-first; tab is a secondary view). Guitar Pro costs $70 and has no mobile editor: its iOS app is a viewer plus a single-track "NotePad" [24]. | High, but expensive to build. Reusing alphaTab (MPL-2.0) [25] for render, playback and `.gp` writing makes it realistic. |
| **G3** | **Multi-instrument *tab* reading for banjo, mandolin, ukulele, dulcimer, bass, drums, as a reader rather than an editor.** | TablEdit ($59.97, Windows/macOS, up to 12 strings) [26] is the folk/bluegrass standard but dated. Soundslice scanning has no alternate tunings [21]. Generic PDF readers don't know what a string is. | Medium-high. Once tab is data, extra tunings and string counts cost little. |
| **G4** | **Offline, private, no-account.** | Almost every 2024–2026 entrant is subscription-based and cloud-processed: Songsterr, UG, Moises, Klangio, Soundslice, Newzik, Flat, Noteflight, nkoda. forScore and MobileSheets are offline but iOS-first and paid. | High. It is already Riffle's position, and AI/OMR can run locally with small ONNX models. |
| **G5** | **Teacher workflow without a subscription.** Teachers want to hand out a tab, slow it down, loop a bar, mark it up, collect progress. | Soundslice Teacher costs $20/mo for 100 students [27] and Songsterr Teacher $29.99/mo for 5 students [28]. Both are excellent but recurring and cloud-locked. No offline or one-time option combines scan, edit, play and share. Evidence of teachers' actual unmet needs is **thin** [29]; it needs primary research (surveys, r/guitarteachers). | Medium. A "lesson pack" export (PDF plus `.gp` plus audio) and a local share link are cheap wins. |
| **G6** | **Agent / MCP access to a tab library.** | Community MCP servers exist only for MuseScore, Dorico, Guitar Pro `.gp5` and TuxGuitar `.gp5` [30], all hobby-grade. No reader exposes "search my library, OCR this scan, transpose, export `.gp`" to agents. | Medium. It suits a local-first app: an MCP server running on localhost keeps data offline. It is a novelty differentiator, not a revenue driver. |
| **G7** | **ASCII / text tab to playable tab.** | Guitar Pro imports ASCII [31] and Soundslice has an ASCII importer [21], but neither is free and offline. Millions of `.txt` tabs from 1990s OLGA archives sit on disk. | High, and cheap to build. Riffle's target users (old scans, fax tabs) likely have `.txt` tabs too. |

### Recommended positioning

> **"Riffle turns the tabs you already have, whether scans, faxes, photos or text files, into clean, playable, editable tab. Free, open source, and offline."**

Suggested order (effort ↑):
1. **ASCII tab import → render and playback with alphaTab** (G7). Weeks, not months. It proves the "tab as data" pipeline.
2. **Tab OMR on cleaned scans** (G1). Riffle's existing cleanup does line and stave detection, then digit OCR per string line, rhythm estimated from spacing, and export to alphaTex / `.gp` / MusicXML. Start with tab-only, 6-string standard tuning, and an "assisted correction" UI. A Hugging Face model (`guitar-tab-omr`) reaches **76.5% exact match and about 97.6% token similarity on clean digital exports**, but not on scans, and its licence is "other" [32]. That shows it can be done and that scans remain an open problem.
3. **Light editor** (G2), for correcting OMR output: fret entry, durations, techniques. Don't try to match Guitar Pro.
4. **Extra tunings and instruments** (G3): bass, ukulele, mandolin, banjo (5th-string drone), 7/8-string guitar.
5. **Local MCP server** (G6) and **teacher lesson-pack export** (G5).

Avoid competing on: an online tab catalog (licensing minefield; UG, Songsterr and Musicnotes own it), audio-to-tab AI (crowded and cloud-heavy), and full engraving (MuseScore, Dorico and Sibelius win).

---

## 2. Feature matrix

Legend: ✅ yes · ◐ partial or limited · ❌ no · ? unverified

### 2a. Readers and libraries

| Product | Platforms | Price | PDF/scan reading | Tab as data (playback) | Scan cleanup | OMR | Offline | Multi-instr. tab | Open source |
|---|---|---|---|---|---|---|---|---|---|
| **Riffle (today)** | Windows | Free | ✅ incl. fax | ❌ | ✅ | ❌ | ✅ | ❌ | ✅ |
| forScore | iPad/iPhone/Mac | $24.99 + Pro $14.99/yr [1] | ✅ | ❌ | ◐ | ❌ ? | ✅ | ❌ | ❌ |
| MobileSheets | Win/Android/iOS (+macOS?) | $15.99 per platform [2] | ✅ | ❌ | ◐ crop | ❌ | ✅ | ❌ | ❌ |
| Newzik | iOS/web | Essentials €29.99 once; Premium €49.99/yr [3] | ✅ | ◐ via Maestria (no tab) | ❌ | ✅ standard staff only | ◐ | ❌ | ❌ |
| piaScore | iOS | Free + store [4] | ✅ (IMSLP) | ❌ | ❌ | ❌ | ✅ | ❌ | ❌ |
| SongBook (LinkeSOFT) | iOS/Android/Win/macOS | $14.99 once [33] | ◐ | ❌ (ChordPro text) | ❌ | ❌ | ✅ | ◐ chords | ❌ |
| OnSong | iOS/macOS only | ~$59.99 once or subscription [unverified] [34] | ✅ | ❌ (ChordPro) | ❌ | ❌ | ✅ | ❌ | ❌ |
| BandHelper | iOS/Android/web | Yearly subscription [35] | ✅ | ❌ | ❌ | ❌ | ◐ | ❌ | ❌ |
| Henle Library | iOS/Android? | Free app + credit packs (200 cr = $19.99) [36] | Publisher scores | ❌ | n/a | n/a | ✅ | ❌ | ❌ |
| nkoda | iOS/Android/web | $14.99/mo, $149.99/yr [37] | Publisher scores | ❌ | n/a | n/a | ◐ | ❌ | ❌ |
| Musicnotes | iOS/Android/Win/Mac/web | Pro $1.99–7.99/mo [38] | Own store | ◐ | n/a | ❌ | ✅ | ❌ | ❌ |
| Ultimate Guitar | iOS/Android/web | Pro about $40–60/yr [8] | ❌ | ✅ (official tabs) | n/a | ❌ | ◐ | ◐ bass/uke | ❌ |
| Songsterr | iOS/Android/web | Plus $9.99/mo; Teacher $29.99/mo [7][28] | ❌ | ✅ | n/a | ❌ (audio AI ✅) | ◐ | ◐ bass/drums | ❌ |
| Soundslice | Web (+ mobile web) | Plus $5/mo; Teacher $20/mo [27] | ✅ via scanner | ✅ | ❌ | ✅ incl. limited tab [21] | ❌ | ◐ std guitar/bass only | ❌ |
| Moises | iOS/Android/web/desktop | Premium about $3.99–5.99/mo [unverified] [15] | ❌ | ◐ chords + synced tabs | n/a | ❌ (audio) | ◐ | ❌ | ❌ |
| Chordify | iOS/Android/web | about $42–54/yr [unverified] [16] | ❌ | ◐ chords | n/a | ❌ (audio) | ◐ | ◐ uke/piano chords | ❌ |

### 2b. Writers and notation

| Product | Platforms | Price | Tab-first | Formats in → out | Learning curve | Mobile editing | Open source |
|---|---|---|---|---|---|---|---|
| **Guitar Pro 8** | Win/macOS | $69.95 once [5] | ✅ | in: gp3-7, gpx, gp, MusicXML, PTB, TEF, ASCII, MIDI [31]; out: gp, gpx, gp5, MIDI, ASCII, MusicXML, PDF, SVG, PNG, audio | Low–medium | ❌ (iOS viewer + NotePad) [24] | ❌ |
| TuxGuitar 2.x | Win/macOS/Linux (Java) | Free | ✅ | gp3-5, (gpx read?), MIDI, MusicXML out; **new native format in 2.0** [11] | Low; dated UI | ❌ (old Android port?) [unverified] | ✅ LGPL |
| Power Tab Editor 2 | Win/macOS/Linux | Free | ✅ | ptb, pt2, gp3-5, gpx, gp; MusicXML [12] | Low | ❌ | ✅ GPL-3 |
| TablEdit 3 / TEFpad | Win/macOS; TEFpad iOS/Android? | $59.97 / €50; TEFpad $5.99 + Pro IAP [26] | ✅ up to 12 strings | tef, MIDI, MusicXML, ASCII, ABC [unverified] | Medium | ◐ TEFpad | ❌ |
| MuseScore Studio 4.7 | Win/macOS/Linux | Free | ◐ notation-first | mscz, MusicXML, MEI, gp/gpx/gp5 import, TEF import (4.6) [9][10] | Medium–high | ❌ (official app is a player; 3rd-party "Aria") [39] | ✅ GPL-3 |
| Sibelius | Win/macOS/iPad/Android | Artist about $99/yr; Ultimate higher [40] | ◐ | sib, MusicXML, MIDI | High | ✅ [39] | ❌ |
| Dorico 6 | Win/macOS/iPad | Pro about $580 list; iPad free tier [41] | ◐ modern tab only | dorico, MusicXML, MIDI, MEI? | High | ✅ iPad (thinner tab engraving) [42] | ❌ |
| Finale | — | **Discontinued 26 Aug 2024.** No updates or support; authorization kept indefinitely [43] | — | — | — | — | ❌ |
| Flat.io | Web/iOS/Android | Power $9.99/mo or $49.99/yr [44] | ◐ | MusicXML, MIDI, gp import? [unverified] | Low | ✅ | ❌ |
| Noteflight | Web | Premium $7.95/mo or $49/yr [45] | ◐ | MusicXML, MIDI | Low | ◐ web | ❌ |
| Soundslice editor | Web | Plus $5/mo [27] | ✅ | MusicXML, gp, PDF/photo scan, ASCII [21] | Low | ◐ web | ❌ |
| Songsterr editor | Web/iOS | Free / Plus [7] | ✅ | Upload gp; in-app publish [unverified] | Low | ◐ | ❌ |
| Hooktheory Hookpad 3 | Web | Free; Standard $7.99/mo or $199 lifetime [46] | ❌ (scale-degree lead sheet) | MIDI, MP3, sheet | Low | ◐ web | ❌ |
| alphaTab (library) | JS/.NET/Android | Free | ✅ renderer, player, data model | in: gp3-8, MusicXML, capx, **TEF**, alphaTex; out: gp7+, alphaTex, MIDI, PCM [25] | Developer library | ✅ via web view | ✅ MPL-2.0 |
| "TabNabber" | — | — | Could not find any product by this name. Nearest: Tabber (free OSS Windows text-tab editor) [47] | — | — | — | — |

### 2c. OMR and transcription, with tablature handling

| Tool | Input | Price | Platform | **Tab handling** | Output |
|---|---|---|---|---|---|
| Audiveris 5.x | Scan/PDF | Free (AGPL) | Win/macOS/Linux | ❌ **Detects tab staves and ignores them** (opt-in, 5.3+) [18] | MusicXML |
| oemer | Image | Free (licence unclear) [48] | Python | ❌ standard staff only [unverified] | MusicXML |
| homr | Camera photo | Free (licence unchecked) [49] | Python | ❌ standard staff only [unverified] | MusicXML |
| guitar-tab-omr (HF) | **Cropped single tab system** from digital export | Free, licence "other" [32] | PyTorch | ✅ **76.5% exact / ~97.6% token similarity on clean exports**; not for scans or full pages | Token stream (tuning, capo, techniques) |
| PlayScore 2 | Camera/PDF | Free; Pro $6.99/mo or $49.99–59.99/yr [50] | iOS/Android/Win | ? Guitar mentioned, tab not documented | MusicXML, MIDI |
| ScanScore 3 | Scan/PDF | ~$79/yr Pro [23] | Win/macOS | ❌ not documented [20] | MusicXML |
| SmartScore 64 Guitar Ed. | Scan/PDF | $99 [22] | Win/macOS | ✅ **TAB + notation on the same page, custom tunings** (vendor claim) | MusicXML, own format |
| Newzik Maestria | PDF | Within Newzik plans [3] | iOS/web | ❌ **tab staves must be removed first** | LiveScore |
| Soundslice scanner | PDF/photo | Free 2 pages/mo; Plus $5/mo for 100 pages [23][27] | Web | ◐ std guitar/4-string bass only; tab-only best-effort; no bends/slides/HO-PO/harmonics [21] | Soundslice, MusicXML, gp? |
| Klangio Scan2Notes | Photo/PDF | Freemium (12 bars) [19] | Web/mobile | ❌ **tabs and drums not supported** | MusicXML, PDF |
| Klangio Guitar2Tabs | **Audio** | Tickets; ~$99.99/yr Pro on iOS [13] | Web/iOS/Android | ✅ from audio | gp5, MusicXML, MIDI, PDF |
| Songsterr AI | **Audio/YouTube** | Plus, ~50 tabs/mo [unverified] [7][14] | Web/mobile | ✅ from audio ("fairly accurate"; mixes up multiple guitars) | Songsterr tab |
| AnthemScore 5 | **Audio** | $29 Lite / $99 Studio [unverified] [17] | Win/macOS/Linux | ◐ guitar tab view | PDF, MIDI, MusicXML |

**Bottom line on tablature OMR:** among commercial products, only SmartScore Guitar Edition claims full tab recognition, and partly Soundslice. No open-source OMR handles tab. Research focuses on *audio*-to-tab (TART 2025, SynthTab, Fretting-Transformer) [51]. A Riffle tab-OMR built on its scan-cleanup pipeline would be **the only free/offline one**.

---

## 3. Product notes

### Readers and libraries

- **forScore**: iOS/iPadOS/macOS only. $24.99 one-time; Pro subscription from $14.99/yr is optional [1]. The gold standard for classical and gigging musicians: annotation, setlists, page-turn pedals, Apple Pencil. Weaknesses: Apple-only, no tab awareness, no Windows.
- **MobileSheets (Zubersoft)**: Android, Windows and iOS. $15.99 on Play and the App Store; Windows was about $12 historically [unverified]. Licences are per platform [2]. The best cross-platform PDF reader, popular with Windows tablet users, and Riffle's closest Windows peer. Weaknesses: utilitarian UI, nothing tab-specific, no scan restoration.
- **Newzik**: iOS and web. Essentials €29.99 lifetime, Premium €49.99/yr; App Store shows $24.99, $44.99/yr and $179 lifetime [3]. Maestria ML converts PDFs into interactive "LiveScores", but **requires five-line staves only**, with no guitar tab or vocal staves. Aimed at orchestras and ensembles.
- **piaScore**: iOS, free, with an IMSLP integration and a sheet-music store [4]. Lightweight. Weakness: Apple-only, basic.
- **SongBook (LinkeSOFT)**: iOS, Android, Windows, macOS. $14.99 one-time [33]. A ChordPro, `.crd` and tab-text songbook with a basic UI. A separate product, "SongBook+" by BauM Software, is free for 15 songs with IAP unlock [33].
- **OnSong**: iOS, iPadOS and macOS only, with no Android or Windows. Pricing has moved between one-time and subscription; currently about $59.99 or about $3.99/mo [unverified] [34]. Used by worship teams. ChordPro, PDF and image import. Weakness: Apple-only and costly.
- **BandHelper**: iOS, Android and web. Yearly subscription priced per band member [35]. Covers setlists, band sync, MIDI and lighting automation for gigging bands. Not a tab tool.
- **Henle Library**: free app; scores bought with credit packs (55 cr $5.99, 200 cr $19.99) [36]. Classical urtext only.
- **nkoda**: $14.99/mo or $149.99/yr with a 7-day trial [37]. A "Spotify for scores" (publisher catalogs). Classical, cloud.
- **Musicnotes**: iOS, Android, Windows, Mac, Kindle and web. Pro tiers $1.99/mo ($14.99/yr) to $7.99/mo ($49.99/yr) [38]. A store-first reader for licensed sheet music; some guitar tab with playback.
- **Ultimate Guitar**: iOS, Android and web. Pro about $40–60/yr with frequent heavy sales [8]. The largest user tab catalog. Pro adds official tabs, backing tracks, auto-scroll and fretboard view. Weaknesses: aggressive upsell; UX criticised [29]; cannot open *your* PDFs or scans.
- **Songsterr**: web, iOS and Android. Plus $9.99/mo; Teacher $29.99/mo for the teacher plus 5 students, extra seats $4.99 [7][28]. Clean multi-track player (guitar, bass, drums). AI tabs from YouTube or uploads [14]. Weakness: cloud-only catalog, subscription.
- **Soundslice**: web. Plus $5/mo or $50/yr; Teacher $20/mo for 100 students [27]. Synced video and notation, the best-in-class learning player and editor, and a PDF/photo scanner that handles some tab [21]. Weaknesses: web-only, no offline, scanner tab limits.
- **Moises**: stem separation, chord detection and synced tabs. Free tier gives 5 separations/mo; Premium about $3.99–5.99/mo, with sources conflicting [15]. Practice tool, not a reader.
- **Chordify**: audio-to-chord grid for guitar, ukulele and piano. About $42–54/yr [16].

### Writers and notation

- **Guitar Pro 8 (Arobas)**: Windows/macOS. $69.95 lifetime; upgrade $34.95 [5]. Industry standard for tab. Its `.gp` (GP7+) is a zip of XML ("GPIF"). Imports MusicXML, PowerTab, TablEdit and ASCII; **no PDF import** [31]. The mobile app ($6.99–9.99) is view/play plus a single-track NotePad. It **cannot edit** existing files [24].
- **TuxGuitar 2.x**: free, LGPL, Java/SWT. Revived on GitHub (helge17) since 2023. 2.0 shipped in 2025; 2.0.1 added a new file format and a "free edition mode" (Dec 2025); 2.1 betas ran through 2026 [11]. Good for quick tab. Dated UI, Java runtime.
- **Power Tab Editor 2**: free, GPL-3, a C++/Qt rewrite. v2.0.22 (June 2025). Reads ptb, pt2, gp3-5, gpx and gp [12].
- **TablEdit**: Windows/macOS, about $59.97 / €50. Demo saves only 16 measures. Up to 16 instruments of 1–12 strings each, so banjo, mandolin and dulcimer [26]. Version 3.06 dates from March 2026 per aggregators [unverified]. TEFpad on iOS costs $5.99 plus a Pro IAP. Strong with folk and bluegrass teachers. Old-fashioned UI.
- **MuseScore Studio 4.6 / 4.7**: free, GPL. 4.6 added hammer-on, pull-off and tapping engraving plus playback, TablEdit import, and custom tab fonts [9]. 4.7 (May 2026) added dive lines, capo transposition modes and dark-mode score inversion; it is the last 4.x before 5.0 [10]. Notation-first: tab is a linked staff. No official mobile editor [39].
- **Sibelius (Avid)**: Artist about $99/yr; Ultimate more; Sibelius mobile runs on iPad, iPhone, Android and Chromebook [39][40]. Good tab but notation-centric.
- **Dorico 6 (Steinberg)**: Pro about $580 list. Dorico for iPad has a free tier. Modern tab supported, with thinner engraving options on iPad and no historical/lute tab [41][42].
- **Finale (MakeMusic)**: **verified discontinued** on 26 Aug 2024, with no further updates or support. MakeMusic reversed the planned Aug 2025 authorization cutoff, so existing installs keep working indefinitely. The Dorico crossgrade was later moved to Steinberg's store [43].
- **Flat.io**: web and mobile. Power $9.99/mo or $49.99/yr. Tab supported [44]. Collaborative and education-oriented (Google Classroom).
- **Noteflight (Hal Leonard)**: web. Premium $7.95/mo, $49/yr or $299 lifetime; Learn $69/yr [45].
- **Hooktheory Hookpad 3**: scale-degree songwriting, not tab. Free tier; Standard $7.99/mo or $199 lifetime; Aria AI add-on $14.99/mo [46].
- **alphaTab (CoderLine)**: MPL-2.0. Renders and plays Guitar Pro 3–8, MusicXML, Capella, TablEdit and alphaTex. Writes gp7+, alphaTex, MIDI and audio. Targets web, .NET (WPF, WinForms, Avalonia, MAUI) and Android/Kotlin. Built-in SF2/SF3 synth. About 2k GitHub stars [25]. 1.7 added an AST alphaTex parser, an exporter, and a language server with a Monaco editor; 1.8 and 1.9 have since shipped [52].
- **TabNabber**: no product by this name found in any search. It may be a misremembered name. Closest is Tabber, a free OSS Windows plain-text tab editor [47].

### OMR and conversion

- **Audiveris**: AGPL Java OMR, v5.11 (July 2026 per Wikipedia [unverified]). Tab support means *detect and ignore* [18].
- **oemer / homr**: Python deep-learning OMR to MusicXML. homr targets camera photos. Neither handles tab [48][49] [unverified for tab].
- **SmartScore 64 Guitar Edition (Musitek)**: $99. Recognizes TAB and standard notation together, with a custom tunings library and notation↔TAB conversion [22]. The only commercial "scanned tab → editable" product found. Windows/macOS, old-school UI. Independent accuracy reviews of its tab recognition were not found.
- **Soundslice scanner**: ML-based. Best on standard notation with tab under it. Tab-only scores are best-effort. Standard guitar and 4-string bass tuning only. No bends, slides, HO/PO, harmonics, vibrato, palm mute or let-ring [21]. Free 2 pages/mo; Plus $5/mo for 100 pages [23].
- **PlayScore 2, ScanScore 3, Newzik Maestria, Klangio Scan2Notes**: standard notation only for practical purposes. Newzik and Klangio explicitly exclude tab [3][19][20][50].
- **Audio→tab** (Klangio Guitar2Tabs, Songsterr AI, AnthemScore, Moises): a separate market. Klangio exports `.gp5` and MusicXML, uses ticket-based pricing, and has a 20-second free demo [13]. Songsterr AI is "fairly accurate" but confuses multiple guitars [14].

---

## 4. Open-source building blocks for Riffle (Rust app)

| Need | Candidate | Licence | Notes |
|---|---|---|---|
| Tab render + playback + `.gp` I/O | **alphaTab** [25] | **MPL-2.0** (file-level copyleft: modified alphaTab files stay MPL; the rest of Riffle can keep any licence) | JS or .NET only, with no Rust port. Options: embed in a WebView (e.g. `wry`), or run in a JS engine headless and render to SVG. Bundled Bravura/Petaluma/Noto fonts are OFL; bundled SONiVOX SoundFont is Apache-2.0 [53]. |
| Text tab format | **alphaTex** [52] | MPL-2.0 (part of alphaTab) | Good internal or interchange format for OMR output. Has a language server and Monaco support. |
| Guitar Pro files in Rust | `guitarpro` crate (slundi) [54] | Check repo [unverified] | GP3–5 read/write stable; GPX/GP7 read experimental (0.3.0). Python alternative: PyGuitarPro. |
| MusicXML in Rust | `musicxml` crate v1.1 [55] | MIT | Read/write partwise and timewise. Avoid `muxml` (GPL-3.0-only) unless Riffle is GPL. |
| MEI rendering | Verovio [56] | LGPL-3.0 | C++ engraver to SVG; tab support is limited [unverified]. |
| MIDI file I/O | `midly` | Unlicense (dual MIT?) [unverified: crates.io blocked fetch] | Zero-copy MIDI parser/writer. |
| SoundFont synth | `rustysynth` [57] | MIT | Pure Rust SF2 synth (MeltySynth port). Best fit. |
| SoundFont synth (alt) | `oxisynth` [57] | LGPL-2.1 (inferred from sibling crates) [unverified] | FluidSynth-inspired, pure Rust. |
| Audio output | `rodio` / `cpal` | rodio: Apache-2.0 OR MIT [58]; cpal: Apache-2.0 [unverified] | Standard Rust audio stack. |
| General MIDI SoundFont | MuseScore_General (SF3, ~38 MB) / FluidR3_GM | MIT (keep the notice) [59] | GeneralUser GS licence varies by version; check before bundling [59]. |
| Standard-notation OMR | Audiveris (AGPL), oemer, homr | AGPL / unclear / unchecked | Run as an optional external process only. AGPL is incompatible with closed linking. |
| Tab OMR model seed | `guitar-tab-omr` (HF) + `LIU9293/guitar-tab-omr` training code [32] | Model "other"; code unchecked | A useful reference architecture. Riffle would need its own model trained on *degraded scans*. Synthetic data is easy to generate with alphaTab renders plus Riffle's own fax/scan degradation in reverse. |
| Chord/lyrics text | ChordPro format | Open spec | Many readers (OnSong, SongBook) use it. Cheap import/export. |
| MCP reference | MuseScore MCP, guitar-pro-mcp (gp5), tuxguitar-claude-mcp [30] | Various OSS | Show the demand pattern (agent writes `.gp5` → app opens it). A Riffle MCP server on localhost could expose: `search_library`, `get_page_image`, `ocr_tab`, `export_gp`, `transpose`. |

**Licensing note:** if Riffle wants to stay permissively licensed, the safe core is alphaTab (MPL, file-level), rustysynth (MIT), the musicxml crate (MIT), midly, rodio and MuseScore_General (MIT). Keep Audiveris (AGPL) and GPL tools as optional external executables, never linked.

---

## 5. Sources

1. forScore subscriptions / pricing: https://forscore.co/subscriptions/ ; https://forscore.co/kb/how-to-buy/ ; https://apppricinglab.com/iap/apple/363738376
2. MobileSheets: https://apps.apple.com/us/app/mobilesheets/id1620569987 ; https://zubersoft.com/mobilesheets/buy/ios ; https://www.windowscentral.com/mobilesheets-review-making-it-easy-read-and-annotate-music ; https://zubersoft.com/mobilesheets/forum/thread-10506.html
3. Newzik pricing / Maestria: https://newzik.com/en/pricing ; https://newzik.com/en/maestria ; https://apps.apple.com/app/id966963109
4. piaScore: https://apps.appfollow.io/ios/piascore-sheet-music-reader/406141702
5. Guitar Pro 8 store: https://www.guitar-pro.com/products/8-buy-guitar-pro-upgrade ; https://www.capterra.com/p/166265/Guitar-Pro/pricing/
6. Guitar Pro 8 overview: https://www.guitar-pro.com/docs/gp8/basics/intro/overview
7. Songsterr Plus: https://www.songsterr.com/plus ; https://www.positioniseverything.net/tools/songsterr/ (third-party, 50 AI tabs/mo claim)
8. Ultimate Guitar Pro: https://help.ultimate-guitar.com/en/articles/6741560-what-do-i-get-if-i-subscribe-to-pro ; https://apps.apple.com/app/id357828853 ; https://www.guitarchalk.com/ultimate-guitar-pro-review/
9. MuseScore Studio 4.6: https://www.scoringnotes.com/news/musescore-studio-4-6/ ; https://linuxiac.com/musescore-studio-4-6-notation-app-released-with-vst3-support-on-linux/
10. MuseScore Studio 4.7: https://www.scoringnotes.com/news/musescore-studio-4-7/ ; https://linuxiac.com/musescore-studio-4-7-notation-app-adds-new-guitar-features/ ; https://sourceforge.net/projects/mscore/files/v4.7.0/
11. TuxGuitar: https://github.com/helge17/tuxguitar ; https://en.wikipedia.org/wiki/TuxGuitar ; https://tracker.debian.org/tuxguitar ; https://build.opensuse.org/projects/openSUSE/packages/tuxguitar/files/tuxguitar.changes?expand=0
12. Power Tab Editor 2: https://www.github.com/powertab/powertabeditor ; https://en.wikipedia.org/wiki/Power_Tab_Editor ; https://flathub.org/apps/com.github.powertab.powertabeditor
13. Klangio Guitar2Tabs: https://klang.io/guitar2tabs/ ; https://apps.apple.com/app/id1589660528
14. Songsterr AI: https://heise.de/-10356152 ; https://forum.bassbuzz.com/t/new-songsterr-ai-is-impressive/70519
15. Moises: https://apps.apple.com/app/id1515796612 ; https://www.lilachbullock.com/is-moises-free/
16. Chordify: https://apppricinglab.com/iap/apple/1073624757 ; https://appshunter.io/ios/app/1073624757
17. AnthemScore: https://www.techbloat.com/software/anthemscore/ ; https://mac.softpedia.com/progChangelog/AnthemScore-Changelog-141654.html
18. Audiveris tablature: https://audiveris.github.io/audiveris/_pages/specific/tablature ; https://en.wikipedia.org/wiki/Audiveris
19. Klangio Scan2Notes (no tabs): https://klang.io/?p=31335 ; https://klang.io/?p=26647
20. ScanScore 3 what's new: https://scanscore.zendesk.com/hc/en-us/articles/360011955419-What-s-new-in-ScanScore-3 ; https://discuss.cakewalk.com/topic/49598-anyone-used-scan-score-3
21. Soundslice PDF notation support: https://soundslice.com/help/en/creating/importing/294/pdf-notation-support ; https://soundslice.com/sheet-music-scanner
22. SmartScore 64 Guitar Edition: https://musitek.com/store/SS64Guitar.html ; https://www.musitek.com/smartscore64-guitar.html
23. Scoring Notes OMR landscape (Dec 2024): https://www.scoringnotes.com/reviews/scanning-the-current-omr-landscape/
24. Guitar Pro mobile app: https://apps.apple.com/us/app/id400666114
25. alphaTab repo: https://github.com/CoderLine/alphaTab ; https://alphatab.net/
26. TablEdit / TEFpad: https://www.tabledit.com/faq/index.shtml ; https://apps.apple.com/app/id517830471 ; https://www.positioniseverything.net/tools/tabledit/
27. Soundslice plans: https://www.soundslice.com/plans ; https://www.soundslice.com/plus ; https://www.soundslice.com/help/en/teaching/teaching/258/billing-information/
28. Songsterr teacher plan: https://www.songsterr.com/teacher-plan
29. Teacher/learner pain points (thin evidence): https://musicteacher.com/resources/5-challenges-of-being-a-guitar-teacher ; https://ixd.prattsi.org/2024/09/learning-to-play-guitar-is-hard-enough-ugs-tabs-chords-app-does-nothing-to-un-muddy-the-waters/
30. Music MCP servers: https://playbooks.com/mcp/ghchen99-musescore ; https://glama.ai/mcp/servers/integrations/guitarpro ; https://glama.ai/mcp/servers/tskovlund/mcp-score ; https://pypi.org/project/dorico-mcp-server/
31. Guitar Pro 8 import/export: https://www.guitar-pro.com/docs/gp8/import-export/import ; https://www.guitar-pro.com/docs/gp8/import-export/import/import-ascii ; https://www.guitar-pro.com/docs/gp8/import-export/export
32. guitar-tab-omr model: https://huggingface.co/kk9293/guitar-tab-omr
33. SongBook (LinkeSOFT) / SongBook+: https://apps.apple.com/us/app/songbook-chordpro/id392888837 ; https://apps.apple.com/app/songbook/id447755419
34. OnSong: https://learnofchrist.com/resources/onsong ; https://desk.zoho.com/portal/onsong/kb/articles/why-does-onsong-cost-so-much-compared-to-other-apps
35. BandHelper: https://www.bandhelper.com/main/pricing.html
36. Henle Library: https://apps.apple.com/app/id1021283948
37. nkoda: https://intercom.help/nkoda/en/articles/6286293-how-will-i-be-billed ; https://recurdash.com/subscription-pricing/nkoda
38. Musicnotes Pro: https://apps.musicnotes.com/pro ; https://help.musicnotes.com/hc/en-us/articles/360052181912-Musicnotes-Pro-Standard-Terms-and-Conditions
39. MuseScore mobile / Sibelius mobile: https://alternativeto.net/software/musescore/?platform=ipad ; https://musescore.org/en/node/377088 ; https://www.avid.com/sibelius-mobile
40. Sibelius pricing: https://www.avid.com/resource-center/how-to-get-current-with-sibelius ; https://connect.avid.com/save33
41. Dorico pricing / iPad: https://www.pluginboutique.com/product/3-Studio-Tools/23-DAW/14813-Dorico-Pro-6 ; https://cdm.link/2021/07/steinberg-brings-dorico-to-the-ipad-for-complete-tablet-notation-that-starts-for-free/
42. Dorico tab forum threads: https://forums.steinberg.net/t/question-about-guitar-tab-in-dorico-for-ipad/968518 ; https://forums.steinberg.net/t/engrave-options-for-tablature-on-dorico-for-ipad/890683 ; https://forums.steinberg.net/t/historical-lute-tablature/910522
43. Finale discontinued: https://www.makemusic.com/press-room/press-releases-2024/makemusic-sunsets-finale/ ; https://www.finalemusic.com/blog/end-of-finale-new-journey-dorico-letter-from-president/ ; https://www.digitalmusicnews.com/2024/08/26/makemusic-sunsetting-finale-music-notation-software/
44. Flat.io: https://flat.io/pricing ; https://apps.apple.com/app/id6759987244
45. Noteflight: https://noteflight.com/plans ; https://www.capterra.com/p/155330/Noteflight/pricing/
46. Hooktheory: https://www.hooktheory.com/pricing
47. Tabber: https://yvzn.github.io/tabber/en
48. oemer: https://pypi.org/project/oemer/ ; https://packages.ecosyste.ms/registries/pypi.org/packages/oemer
49. homr: https://github.com/liebharc/homr
50. PlayScore 2: https://apps.apple.com/app/id1449591118
51. Audio-to-tab research: https://arxiv.org/html/2510.02597v1 (TART) ; https://arxiv.org/html/2506.14223v1 (Fretting-Transformer) ; https://arxiv.org/html/2309.09085v4 (SynthTab)
52. alphaTab 1.7 release notes: https://alphatab.net/docs/releases/release1_7 ; https://alphatab.net/docs/releases/release1_8 ; https://packages.nuget.org/packages/AlphaTab.Windows
53. alphaTab bundled asset licences: https://www.jsdelivr.com/package/npm/@coderline/alphatab
54. guitarpro crate: https://docs.rs/crate/guitarpro/0.3.0 ; https://www.github.com/slundi/guitarpro
55. musicxml crate: https://lib.rs/crates/musicxml ; https://docs.rs/crate/musicxml/latest
56. Verovio: https://pypi.org/project/verovio/ ; https://raw.githubusercontent.com/rism-digital/verovio/develop/README.md
57. rustysynth / oxisynth: https://github.com/sinshu/rustysynth ; https://lib.rs/crates/rustysynth ; https://github.com/polymeilex/oxisynth ; https://lib.rs/crates/oxisynth-chorus
58. rodio: https://docs.rs/crate/rodio/latest
59. SoundFont licences: https://src.opensuse.org/rpm/musescore/src/branch/factory/MuseScore_General_License.md ; https://sources.debian.org/copyright/license/musescore-general-soundfont/0.2-3 ; https://musescore.org/en/handbook/soundfonts-and-sfz-files

*Note: one search result page (klibs.io listing for alphaTab) contained text addressed to AI agents. It was ignored; licence facts above come from the alphaTab repo itself.*
