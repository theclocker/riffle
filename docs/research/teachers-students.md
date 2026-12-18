# What music teachers and students need, and where Riffle fits

Research date: 2026-12-18. Scope: private instrument teachers, school band/orchestra/choir directors, and students of guitar, ukulele, piano, strings and winds. All prices are as published by vendors or resellers at the time of research and change often; confirm before quoting. Claims marked **[unverified]** come from a vendor, an aggregator or a single anecdote that I could not cross-check.

---

## 1. Findings

### Summary

Teachers have no shortage of tools. Their problems are **fragmentation**, **recurring per-seat cost**, **school IT and privacy approval**, and **vendor risk**. The well-funded products (SmartMusic, MusicFirst, Noteflight Learn, Flat for Education, Soundslice) are all cloud services with accounts and per-student subscriptions. That puts them out of reach for small private studios and leaves them exposed to district privacy reviews. Two shutdowns made vendor risk real for teachers: Tonara, a practice/assignment app, closed in December 2023 at short notice, and Finale, the notation standard, was discontinued in August 2024.

A free, offline, account-less tool that turns the PDFs, photos and scans teachers **already have** into clean, readable, printable, adaptable parts has a credible niche, because no student data ever leaves the machine. The big gaps are in **adapting** material (transposing, simplifying, large print, re-voicing for the instruments actually in the room). Displaying it is not a gap.

### 1.1 Top 10 unmet or poorly served needs

| # | Need | Who has it | How it is handled today | Why existing tools fall short (barrier) |
|---|------|-----------|-------------------------|------------------------------------------|
| 1 | **Turn scans, photos and old PDFs into clean, usable parts** | Band and orchestra directors with photocopied libraries; private teachers with method-book pages; guitar teachers with hand-drawn tab | Flat (AI credits per page), Soundslice scanner (100 to 200 pages a month by plan), PlayScore/ScanScore, MuseScore with manual re-entry | Cloud plus credits or subscription (**cost, account**). OMR accuracy drops on dark, skewed or handwritten pages and needs manual fixes (**accuracy, effort**). MuseScore re-entry has a "very steep" learning curve (**complexity**). |
| 2 | **Adapt parts for the players actually present** (missing instruments, transposing a part for another instrument) | Small or downsized school bands, community groups, mixed classrooms | Buying "flex" arrangements; manual transposition in notation software; Flat's arrangement tool | NAfME notes that groups unable to meet "full instrumentation" will always exist. No tool reassigns an arrangement to the ensemble automatically. Notation software demands skill and time (**complexity, time**). |
| 3 | **Simplify an arrangement for beginners or mixed levels** | Elementary band, beginning piano and guitar, SEND classrooms | Hand-made simplified versions in Flat or MuseScore (bigger noteheads, note names inside heads, solfege versions) | Every adaptation is manual and per piece (**time**). It needs a paid cloud editor or a notation expert (**cost, complexity**). |
| 4 | **Large-print, high-contrast and dyslexia-friendly notation** | Low-vision students, dyslexic students, SEND programs, older adult learners | RNIB transcription service (UK, free for individuals), MuseScore MSN tutorial, Finale's MSN template (Finale now discontinued), Lime Lighter magnifier, Figurenotes (colour notation) | Modified Stave Notation must be "made to order" per student (**effort, expertise**). Tools are fragmented or legacy (**availability**). Readers only zoom; they do not re-lay out the music. |
| 5 | **Reliable, private hand-off of material from teacher to student** (the student actually has the right sheet at home) | Private guitar, piano and ukulele teachers | Paper printouts, emailed PDFs, WeTransfer folders, Evernote links, Soundslice/Newzik/Practice Space portals | Printouts get lost; one teacher says learners don't bring them back or use them at home **[forum paraphrase]**. Portals need student accounts and subscriptions (**account, cost**), and COPPA applies for under-13s. |
| 6 | **Vendor-independence and durable data** | Private studio teachers after Tonara; composers and arrangers after Finale | Spreadsheets as backup; migrating between apps and losing labels and metadata | Tonara gave less than two months' notice; migrations lost data. Finale's MusicXML export "loses all formatting" on import into Dorico **[single commenter]** (**lock-in, shutdown risk**). |
| 7 | **Software that works on locked-down school devices and offline** | School music teachers; students without home internet | Web apps on Chromebooks; projecting in class; no homework that needs internet | Desktop installs are often blocked by IT, and Chromebooks dominate US K-12 (share figures conflict, roughly 40 to 60 percent **[unverified aggregators]**). Some districts keep devices at school. Rural home connectivity stays uneven (81 percent of Arizona rural districts cite connectivity as a major concern) (**platform, connectivity**). |
| 8 | **Privacy and approval friction for anything that touches minors' data** | Every K-12 teacher; private teachers of children (COPPA, GDPR/UK Children's Code) | District "approved app" lists, Student Data Privacy Consortium DPAs, ticketed review committees | Teachers can't use unapproved apps (SFUSD: unlisted apps "should not be used"). The amended COPPA Rule has applied in full since 2026-04-22. The PowerSchool breach (Dec 2024) made districts stricter (**compliance, procurement delay**). |
| 9 | **Affordable tools for the self-employed teacher** | Private studio teachers, often on a portfolio of part-time jobs | Free tools stitched together; Practice Space at $9.99 a month; Soundslice Teacher at $200 a year; Guitar Pro licence | Per-student or per-teacher subscriptions on a modest income. The Swiss Tune Barometer 2025 describes a profession with "modest earnings, fragmented work structures" (**cost**). |
| 10 | **Generating fresh, level-appropriate exercises and variants** (sight-reading, scales in a key, rhythm drills, tab exercises for guitar) | All teachers; sight-reading prep for auditions and exams | Sight Reading Factory ($45 a year per teacher plus per-student fees), Flat's generator, books, ChatGPT experiments | Subscription and cloud (**cost, account**). Generic LLM output is unreliable on rhythm: one study found 0 percent accuracy on rhythm/rest questions with MusicXML input. Output needs validating before it reaches a student (**accuracy**). |

Honourable mentions that came up but rank lower for Riffle: **practice tracking and motivation** (crowded market of Practice Space, Vivid, MetaPractice, Tonara's successors; teachers mainly want chat, assignment delivery and simplicity); **audio feedback on playing** (Yousician, SmartMusic; expensive, needs a microphone and the cloud, and accuracy complaints recur); **studio business admin** (My Music Staff; out of scope).

### 1.2 Workflows worth supporting

Ranked by fit with an offline, local-first reader.

1. **Scan or photo to clean part.** Import a PDF or phone photo, deskew, despeckle, crop, split into systems, reflow onto pages, print. Riffle already does most of this for images; the next step is optional OMR to MusicXML for staff notation and tab. *Offline-capable* with local cleanup. OMR can be local (Audiveris is open source) or optionally AI-assisted.
2. **Adapt for the reader.** Large print or Modified Stave Notation-style relayout (bigger staff, thicker lines, fewer bars per line, high contrast, tinted paper backgrounds, coloured noteheads as an option, note names in heads). This works on images by reflowing systems, and fully once the music is symbolic (MusicXML). *Must be fully offline.*
3. **Transpose and re-voice.** Transpose for B-flat, E-flat and F instruments, or for a singer's range; tab to/from staff for guitar, bass and ukulele; alternate tunings and capo. Requires symbolic music, so it depends on OMR or import from MusicXML, Guitar Pro or ABC. *Deterministic, so offline.* AI only helps to choose a key or reassign parts.
4. **Simplify an arrangement.** Reduce rhythmic density, drop to the melody plus root notes, open-position chords, fewer voices. Deterministic rules can handle basic cases offline. Musically sensible simplification is a strong **AI-assisted** case, with the result rendered and checked locally.
5. **Mixed-ensemble part assignment.** Given a score and an inventory ("2 flutes, 1 alto sax, 3 trumpets, 1 euphonium, guitar, keyboard"), produce transposed parts in the right clefs and ranges, with range warnings. **AI-assisted** planning, deterministic transposition and range checks.
6. **Annotate.** Pen and highlighter layers, fingering, bowing, breath marks, chord names; teacher layer versus student layer; stored as a sidecar file beside the PDF so annotations are portable and never locked in. *Offline.*
7. **Assign and share without accounts.** Export a self-contained "lesson pack" (PDF plus annotations plus a practice note, optionally a single HTML file or a `.riffle` zip) that can be emailed, printed, put on a USB stick or uploaded to the school's own LMS (Google Classroom, Teams). Avoids student accounts entirely, which sidesteps COPPA and district DPA review. *Offline.*
8. **Generate exercises.** Scales, arpeggios, rhythm drills, sight-reading at a level, guitar picking and chord-change drills, in tab or staff, for any instrument range. Rule-based generators work offline; **AI via MCP** for themed or targeted variety ("8 bars in D major using only the rhythms from this piece").
9. **Practice tracking (light).** Local practice log per piece (time, tempo reached, loop sections), printable or exportable for parents. No cloud. Keep it minimal; this market is crowded.
10. **Offline classroom display.** Big-screen and projector mode, one part per screen, follow-along page turns. No network needed. *Offline.*

### 1.3 Pricing and adoption realities

- **Schools buy per-student subscriptions through resellers and quotes.** MusicFirst Classroom is about $6 per user per year plus a $99 setup fee; bundles run $11 to $17 per user per year. Noteflight Learn costs $69 a year for 10 users plus $2 per extra user, or $2 per user plus $49 per school via MusicFirst. SmartMusic students pay $13.99 per year at 20+ seats (otherwise $29.99) and teachers $39.99 to $59.99. Flat for Education starts at a Teacher Plan reported at $99 a year **[G2, vendor-supplied]** with school and district plans by quote. Sight Reading Factory is $45 a year per teacher, about $3 per student at 100+.
- **Private teachers pay small monthly fees out of pocket.** Practice Space is $9.99 a month for unlimited students. Soundslice Teacher is $20 a month or $200 a year for 100 students. Newzik Premium is €49.99 a year. Guitar Pro and Dorico are one-off licences (Dorico education about $360; Sibelius education from $9.99 a month or about $299 perpetual).
- **Consumer learning apps are expensive for families.** Yousician is $119.99 to $179.99 a year; Fender Play $149.99 a year; Ultimate Guitar Pro about $59.99 a year **[App Store listing, may be stale]**. Common Sense calls cost Yousician's main challenge.
- **Free is common and expected at the low end:** MuseScore Studio, TuxGuitar, free printable chord sheets, Alfred's free practice trackers. Free products win private teachers by word of mouth; schools still need a DPA or approval-list entry, even for free tools, if student data is involved.
- **Procurement path in K-12:** teacher finds tool → checks district approved list → submits a ticket or form → privacy/security committee review → signed DPA (often through the Student Data Privacy Consortium). A tool that **collects no student data and needs no account** is the easiest to approve, but a Windows-only desktop installer may still be blocked on managed devices and unusable on Chromebooks.
- **Teachers are technology-conservative and lightly trained.** York research found many teachers "hugely anxious about using music technology". Music Mark describes the private-teaching profession as "largely unregulated and undocumented", self-taught from "a patchwork of sources". The Swiss Tune Barometer 2025 reported "little use of AI". Implication: simple, low-risk and obvious beats feature-rich.

### 1.4 Five product ideas for Riffle, ranked by value vs effort

| Rank | Idea | Value | Effort | Offline? | AI/MCP role |
|------|------|-------|--------|----------|-------------|
| 1 | **Reader-adaptation modes**: large print / MSN-style relayout of scanned systems, high-contrast and tinted-paper themes, bars-per-line control, one-system-per-screen projector mode, print presets | High: accessibility is poorly served, and teachers redo it by hand for each student | **Low to medium**: builds on existing scan cleanup, page layouts and printing; works on images, no OMR needed | **Must be fully offline** | None needed |
| 2 | **Account-free lesson packs**: annotation layer (pen, text, fingering) saved as a sidecar, plus "Export lesson pack" (flattened PDF, optional single-file HTML viewer, practice notes) for email, USB or LMS upload | High: solves the lost-printout and hand-off problem without student accounts, sidesteps COPPA and DPA friction | Medium | **Fully offline**; sharing happens through the teacher's own channels | Optional: an MCP tool to assemble a pack from a description ("week 3 pack for Sam: pages 4-5 plus the G-major scale") |
| 3 | **Tab and lead-sheet writer with exercise generator** (guitar, bass, ukulele, banjo; any tuning; chord diagrams; export PDF, MusicXML, Guitar Pro, ASCII tab) | High for guitar and ukulele teachers, Riffle's core audience; free and simple alternatives are weak (TuxGuitar is dated, Guitar Pro is paid) | Medium to high | **Offline** editor and rule-based generators | **Strong MCP fit**: ChatGPT or Claude can write tab or ABC into Riffle, generate graded drills, explain a passage; Riffle validates, renders and checks playability locally |
| 4 | **Local MCP server for the library** (Claude Desktop / ChatGPT desktop connectors talking to a localhost server): tools such as `search_library`, `open_piece`, `get_page_image`, `add_annotation`, `create_exercise`, `transpose`, `export_pack` | Medium to high: differentiator and a hook for AI-curious teachers; existing music MCP servers target MuseScore or Dorico, and none targets tab or a scanned-sheet library | Medium (protocol is simple; usefulness depends on #2, #3 and #5 existing) | Riffle stays offline; **AI is opt-in** and the user's own assistant does the thinking. No student data should be sent; default to teacher-owned material only | The feature is the AI bridge |
| 5 | **Scan-to-symbolic plus transpose and re-voice**: optional OMR (local Audiveris-class engine or opt-in cloud) to MusicXML, then transpose for B-flat/E-flat/F instruments, tab↔staff, simplify, and mixed-ensemble part assignment with range warnings | Very high (needs 1, 2 and 3 in the table above) | **High**: OMR accuracy on poor scans and handwriting is hard, multi-voice is a known weak point, and you need a correction UI | Transposition and rendering offline; OMR offline if bundled | **AI-assisted** for simplification and for planning part assignment. Deterministic code must do the actual transposition and range checks, because LLMs are unreliable on rhythm |

**Suggested sequence:** 1 → 2 → 3 → 4 → 5. Items 1 and 2 keep Riffle a reader with no new file format to maintain. Item 3 is the step from reader to writer. Item 4 is cheap once 2 and 3 exist. Item 5 is the moonshot and can be partly delegated to existing open-source OMR.

**Multiple instruments:** add them through **instrument profiles** (string count, tuning, clef, transposition, range), not separate apps. Tab covers guitar, bass, ukulele, banjo and mandolin. Staff-only instruments come in through relayout (idea 1) first and transposition (idea 5) later.

**Mobile/tablet:** the evidence points to the classroom being Chromebooks and iPads, not Windows. An iPad or Android tablet reader (forScore, Newzik and piaScore are the incumbents) is where students and performers read music. A later web/PWA or tablet build matters more for school adoption than any single feature. It is out of scope for this report.

---

## 2. Evidence

### Vendor risk and lock-in
- Tonara "was discontinued and shut down on December 8th, 2023" (Wikipedia). A teacher had "less than two months to figure out what to do next". Some data, such as labels, "did not survive the migration" to Practice Space. Her priorities for a replacement: "Pain-free migration", chat with audio, "Keep it simple", "Ease of use", "Price tag". (leilaviss.com)
- Finale development was "abruptly discontinued" in August 2024. MakeMusic pointed users to Dorico ($149 crossgrade) and added MusicXML 4.0 export (cdm.link, gearnews). A commenter reports XML from Finale "loses all formatting" in Dorico **[single anecdote, slippedisc]**.

### Scan / OMR and re-entry
- A band director scans piano accompaniments and band parts to build practice tracks; an elementary director scans purchased scores and sets bigger noteheads with note names inside (Flat blog, **vendor case studies**).
- Flat warns that dark, skewed or faint scans produce more errors and that dense or polyphonic passages need manual fixes. Scanning costs one AI credit per page (help.flat.io, **vendor**).
- Patent literature: it is "quite difficult to perfectly recognize a hand-written score sheet" (USPTO 5883970). Multi-voice music is a known challenge in OMR research.
- MuseScore users describe the learning curve as "very steep and it's very frustrating" for entering handwritten scores (musescore.org forum).

### Ensembles and adaptation
- NAfME: directors turned to music "that suited their needs"; groups that cannot meet "full instrumentation" will always exist; flex helps when "only flutes are present for a rehearsal one day".
- Yamaha's band series recommends substitutions and teacher-made transpositions. BandMusic PDF publishes manual transposition charts for missing parts.
- No commercial product automatically reassigns a full arrangement to an arbitrary ensemble. A patent (US9489932) describes the idea.

### Accessibility
- RNIB: MSN is enlarged music with a more consistent layout, used by exam boards for candidates with dyslexia or partial sight. UKAAF guidance G009 covers meeting individual needs. Finale's manual states MSN must be "made to order".
- MuseScore has an MSN tutorial (written for v2/v3). Lime Lighter is a magnifying reader. A dyslexic user quoted by Dancing Dots says colour contrasts help distinguish notes **[vendor page]**.
- Figurenotes (colour and shape notation) is used in SEND settings across the UK. Outcome claims come mostly from advocates **[unverified]**.

### Sharing material with students
- UK guitar teachers on theFretBoard use Guitar Pro or Sibelius → PDF → email or print. One reports students don't bring sheets back or use them at home; others use WeTransfer folders or phone-video recaps **[secondary summary of forum; page blocked direct fetch]**.
- Soundslice Teacher: private courses, private comments, 100 students for $20 a month, and students need a free account (soundslice.com/plans).
- Newzik Education: teachers assign scores and comments appear on students' screens; Premium €49.99 a year **[vendor]**.

### Practice tracking
- A Japanese field study (80 children, 4 months) found an app increased teacher engagement and practice duration. 83 percent of teachers' top concern was "insufficient practice days" **[from search summary; PDF not machine-readable, unverified]**.
- Teacher blog: paper notebooks work for small studios and break down at scale. Apps carry monthly fees and device hassles; Vivid's students need the "iOS or Android app (no web version for them)" (colourfulkeys.ie).

### School IT, privacy, connectivity
- SFUSD: apps not on the approved list "should not be used" (sfusd.edu). Northside ISD routes new apps through a Technology Services, Security and Academic Technology committee. MakeMusic and Spotify have DPAs hosted on the Student Data Privacy Consortium (sdpc.a4l.org).
- Amended COPPA Rule effective 2025-06-23, full compliance by 2026-04-22. The FTC did not codify school-authorized consent for edtech (Federal Register; Hunton; Davis Polk).
- PowerSchool breach (Dec 2024) exposed student SSNs, grades and medical data. Commentators say districts are re-evaluating vendor contracts and remote access (EdWeek, Proskauer).
- An elementary band director projects material because "district policy" keeps devices at school (Flat blog).
- Chromebook share of US K-12 devices is reported between about 42 and 60 percent depending on source **[aggregator sites, unverified]**.
- E-rate Trends 2025: home internet "remains uneven, particularly in rural and lower-income communities". Arizona: 81 percent of rural districts cite connectivity as a major concern.

### Teacher attitudes and AI
- York (2023): teachers "hugely anxious about using music technology"; music teaching is technologically "conservative".
- Music Mark (2025, preliminary): digital tools linked to "reduced administrative workload and increased student engagement". Teachers are split, with some keeping lessons screen-free and concerned about AI security.
- Swiss Tune Barometer 2025 (about 400 teachers): "little use of AI"; modest earnings; fragmented work (press release; detailed figures not checked).
- NAfME published AI Guiding Principles (July 2025) covering productivity tools, assessment and ethics; no member survey results were found.
- LLM music generation: GPT-4 produced parseable ABC 94.6 percent of the time in ChatMusician. Another study found MusicXML-based rhythm and rest questions at 0 percent (arXiv 2402.16153; SciTePress 2025). The output must be validated locally.
- Existing MCP servers target MuseScore, Dorico and MusicXML rendering. None was found for guitar tab or for a scanned-sheet library (glama.ai, mcp.so, PyPI).

### Pricing reference
See section 1.3. Sources: MusicFirst pricing pages, Capterra (Noteflight), MakeMusic bulk FAQ, G2 (Flat), Sight Reading Factory educator FAQ, Soundslice plans, Newzik pricing, Common Sense (Yousician), Fender store, Berklee Online (Dorico), Sweetwater (Sibelius).

---

## 3. Sources

- Tonara shutdown: https://en.wikipedia.org/wiki/Tonara_(company)
- Teacher migration from Tonara: https://www.leilaviss.com/blog/transition-from-tonara-to-practice-space
- Piano Pantry, Life After Tonara: https://pianopantry.com/podcast/episode132/
- Finale discontinued: https://cdm.link/2024/08/finale-music-notation-software-discontinued-devs-embrace-dorico/ ; https://www.gearnews.com/finale-discontinued ; https://slippedisc.com/?p=779369
- Flat for Education pricing/privacy: https://flat.io/edu/pricing ; https://help.flat.io/de/education/policies ; https://www.g2.com/products/flat-for-education/pricing
- Flat case studies and scan guidance: https://blog.flat.io/high-school-band-director-pdf-import-practice-tracks-flat-for-education/ ; https://blog.flat.io/pdf-import-beginning-band-alanna-declerck-flat-for-education/ ; https://help.flat.io/en/education/music-notation-software/omr/ ; https://blog.flat.io/flat-for-education-music-arrangement-tool-for-ensemble-teachers/
- Noteflight Learn pricing: https://www.capterra.com/p/155330/Noteflight/pricing/ ; https://www.musicfirst.com/solutions/custom
- MusicFirst pricing: https://www.musicfirst.com/pricing
- SmartMusic bulk pricing: https://www.makemusic.com/?p=38128 ; Common Sense review: https://www.commonsense.org/education/reviews/3889309/teacher-reviews
- Sight Reading Factory: https://sightreadingfactory.com/educators ; https://www.sightreadingfactory.com/pricing
- Soundslice plans and teachers: https://www.soundslice.com/plans ; https://www.soundslice.com/teachers/ ; https://www.soundslice.com/help/en/teaching/teaching/314/student-perspective/
- Newzik: https://newzik.com/en/pricing ; https://newzik.com/en/education
- forScore education pricing: https://forscore.freshdesk.com/support/solutions/articles/151000204984-education-pricing
- Practice Space: https://apps.apple.com/us/app/-/id1477106977 ; practice-app comparison: https://colourfulkeys.ie/piano-practice-apps/
- Yousician: https://www.commonsensemedia.org/app-reviews/yousician-your-personal-music-teacher
- Fender Play: https://www.fender.com/en-US/digital-products/fender-play/fender-play-subscription/fender-play-annual-subscription.html
- Ultimate Guitar reviews and pricing: https://ca.trustpilot.com/review/www.ultimate-guitar.com?page=5 ; https://apps.apple.com/app/357828853
- Notation software prices: https://online.berklee.edu/help/notation-software/2078428 ; https://avid.com/sibelius/education ; https://chamberlainmusic.com/blogs/teacher-hub/choosing-the-best-notation-software-for-you-school
- MuseScore learning curve: https://musescore.org/en/node/319964 ; https://musescore.org/en/node/361751
- Guitar teacher resource sharing: https://www.thefretboard.co.uk/discussion/276922/teaching-guitar-managing-sharing-resources-with-students ; https://startteachingguitar.com/stg-120-5-must-mobile-apps-for-teaching-guitar/
- TuxGuitar / Guitar Pro: https://help.truefire.com/hc/en-us/articles/200201296 ; https://www.capterra.com/p/166265/Guitar-Pro/reviews/?page=2
- NAfME flexible band music: https://nafme.org/blog/an-overview-and-guide-to-flexible-band-music/
- Yamaha band programming: https://hub.yamaha.com/?p=59316 ; BandMusic PDF transposition: https://bandmusicpdf.org/using/playing/
- Arrangement patent: https://patents.google.com/patent/US9489932
- OMR: https://www.scoringnotes.com/reviews/a-review-of-optical-music-recognition-software/ ; https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/5883970
- Modified Stave Notation: https://www.rnib.org.uk/living-with-sight-loss/education-and-learning/modified-stave-notation/ ; https://help.rnib.org.uk/help/daily-living/MSN-music ; https://musescore.org/en/tutorials/modified-stave-notation ; https://usermanuals.finalemusic.com/FinaleMac/Content/Finale/Large_print_music.htm ; https://dancingdots.com/limelighter/limelightermain.htm
- Figurenotes: https://network.youthmusic.org.uk/sound-swimmers-2-figurenotes-shared-language ; https://Www.Wikipedia.org/wiki/Colored_music_notation
- Copyright for teachers: https://smartcopying.edu.au/guidelines/music/ ; https://cloud.wikis.utexas.edu/wiki/spaces/BSOMEventMgmt/pages/37590193
- District approval lists and DPAs: https://www.sfusd.edu/app-approval ; https://nisd.net/sites/default/files/attachments/nisd-data-privacy-agreements.pdf ; https://sdpc.A4L.org/agreements/Make Music DPA.pdf
- COPPA amendments: https://www.federalregister.gov/documents/2025/04/22/2025-05904/childrens-online-privacy-protection-rule ; https://www.hunton.com/privacy-and-cybersecurity-law-blog/coppa-rule-amendment-compliance-deadline-approaches ; https://www.davispolk.com/insights/client-update/ftc-prioritizes-coppa-enforcement-new-compliance-obligations-take-effect
- PowerSchool breach: https://www.edweek.org/technology/what-schools-should-know-about-the-powerschool-data-breach/2025/01 ; https://www.proskauer.com/blog/the-powerschool-breach-a-privacy-lesson-on-third-party-risk-exposure
- Chromebook share (unverified aggregators): https://www.aboutchromebooks.com/chromebooks-in-schools-statistics/ ; https://commandlinux.com/statistics/chromebook-adoption-in-k-12-schools
- Connectivity: https://fundsforlearning.com/?p=98657 ; https://www.yourvalley.net/stories/bridging-arizonas-digital-divide,578107
- Teacher attitudes: https://www.york.ac.uk/news-and-events/news/2023/research/reluctance-to-use-technology-in-music-teaching/ ; https://www.musicmark.org.uk/news/research-shorts-how-digital-technologies-can-shape-instrumental-and-vocal-lessons ; https://a.storyblok.com/f/121094/x/29b506b06d/stimmungsbarometer-2025-matchspace-music.pdf
- NAfME AI: https://nafme.org/resource/guiding-principles-frameworks-and-applications-for-ai-in-music-education/
- Practice-tracking study (unverified): https://zenodo.org/record/14877353/files/000040.pdf
- LLMs and notation: https://arxiv.org/pdf/2402.16153 ; https://arxiv.org/pdf/2503.22853 ; https://arxiv.org/html/2509.16913v1
- Music MCP servers: https://mcp.so/servers/musescore-mcp ; https://glama.ai/mcp/servers/tskovlund/mcp-score ; https://pypi.org/project/dorico-mcp-server/
- Transposition apps: https://www.soundslice.com/blog/2/transposing-instruments/ ; https://apps.apple.com/app/id6479720686
