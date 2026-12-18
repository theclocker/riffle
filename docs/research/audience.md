# Riffle audience and problem-space research

Researched 2026-12-18. Purpose: make the README, website and store/search copy speak to people who actually have the problem Riffle solves.

Method note: Reddit, Super User and Stack Exchange block this research agent's crawler, so no posts from those sites are quoted. The evidence below comes from file-format databases (fileinfo.com, filext.com, file.org), vendor and archive pages (IrfanView, XnView, WinWorld, Corel, COMPUTE! archive, discmaster), and guitar and sheet-music forums (RickResource, Rig-Talk, Zubersoft/MobileSheets, IMSLP, JustinGuitar, Adobe Community, MuseScore). Quotes are kept under 15 words.

---

## 1. Findings

### 1.1 The old fax-file problem

1. **Nobody searches "Hayes JT Fax". They search for the extension.** The entry point is a folder of files named `.001`, `.002`, `.003` (or `.dcx`, `.sci`, `.fax`) and the query "how to open .001 file". Answers on page one are about split archives and 7-Zip.
2. **`.001` is badly overloaded.** filext.com lists 21 programs for `.001`, with 7-Zip as the main one. fileinfo.com lists five types: split archive, Norton Ghost, Multimedia Fusion backup, **fax image**, and a Snes9x save. Only fileinfo.com says the fax case plainly: page 1 is in `.001`, later pages in `.002`, `.003` and so on. That is exactly the sibling-file layout Riffle reads.
3. **The default advice for `.001` is wrong for this audience.** Windows guides and Microsoft Q&A answers say "install 7-Zip, Extract Here, make sure all parts are present". A fax `.001` then fails with errors like "Unexpected end of data" or "cannot open file as archive". A 7-Zip bug report says it "treats each file with .001 extension as split archive". **Riffle's main hook is to explain that error:** "7-Zip says it isn't an archive? It may be a fax page."
4. **Mainstream viewers do not cover these formats.**
   - IrfanView's official format list has only two fax entries, **G3** ("Group 3 Facsimile Apparatus format") and **SFF** (Structured Fax File). Both are plugin-only and read-only. It lists no JT Fax and no SciFax. Its "DCX" entry is the PC Paintbrush multi-page variant.
   - XnView says it reads "more than 500 formats", and filext lists it for JTF, SCI and DCX. No official page confirms it reads Hayes JT Fax `.001` pages, though. XnView's own forum has unanswered fax-format requests ("not yet implemented").
   - The remaining options are niche shareware or trialware: ElectraSoft PCX-DCX Fax Viewer, FaxSee and Smart FaxSee (whose free version cannot convert), and Able Fax Tif View. There are also online converters such as Convertio and Convert.Guru, but they upload your files to someone else's server.
5. **Format confusion runs through every extension:**
   - `.sci` is mainly Scilab source code. SciFax appears as a minor entry, described as "Scitex Continuous Tone (CT2T) bitmap image/Fax".
   - `.dcx` is also a CAD macro, a FoxPro database container and a game parameter file.
   - `.fax` advice says "it's really a TIFF, rename it". That is true for GFI FaxMaker and false for raw G3.
   - `.qfx` (Smith Micro QuickLink fax) clashes with Quicken.

   In short, users cannot work out what they have.
6. **The original programs are gone.**
   - Hayes bought JT Fax in 1989, and Hayes was liquidated in 1999.
   - Ulead iPhoto Plus ended up with Corel, whose page now just sends visitors to a PaintShop Pro trial.
   - WinFax and QuickLink are listed as "obsolete" or "discontinued". The 1991 COMPUTE! review notes JT Fax used memory-resident DOS software that could not run alongside Windows.
7. **Ulead fits the story.** WinWorld calls iPhoto Plus 4 "a Microsoft Windows based image editor bundled with scanners" (1996; Corel's page says 1998). It had a plug-in FIO module system with 30+ format modules. A Ulead FIO help file lists Intel SatisFAXtion (DCX) and a "digital fax" format as fully supported. This explains how a 1990s home scanner + iPhoto Plus setup left behind folders of fax-format images. The images were not faxes. They were scans saved in a fax format.
8. **The pain is that the files are irreplaceable.** These are someone's own 1990s scans, and the originals were thrown away or lost. Users want three things: (a) see what's in the folder, (b) read or print it, (c) get it out as PDF or PNG. Format specifics do not interest them.

### 1.2 The scanned-tab problem

1. **Guitarists keep magazines for the transcriptions and nothing else.** On RickResource a player says "I keep all of the magazines that have song transcriptions in them". They say magazine transcriptions are "notably higher" in quality than online tabs, and that the magazines are "in boxes, labelled by year, in the basement". Others give issues away, saying they average one tab they want per issue. Rig-Talk users share "entire years" of Guitar World, Guitar School and similar titles as PDF dumps of "ONLY the tab sections".
2. **Finding the right song is the real problem.** Guitar World itself publishes a Tab Index spreadsheet listing every song that has appeared in its magazines. That index exists because the scans do not tell you what they contain. A Rig-Talk user complains that magazine names are so generic that "searching gets too many garbage results". RickResource: "I will sometimes go back and find a transcription (if I can)". **Folder browsing with page previews answers this directly.**
3. **Scan cleanup is a common, unsolved annoyance:**
   - An IMSLP user asks for a Windows tool that "automatically determines the borders of a scanned music score". Replies offer only manual crop tools (PDFill, BRISS) and say ScanTailor "does NOT work on PDFs".
   - A MobileSheets user fixed an upside-down page in Preview, but the app ignored the rotation.
   - WPS has a help page just for removing black scan borders.
   - Adobe Community has a thread on splitting "a scanned book that has two pages per scan".
   - Reviewers complain that scanned tab is "fuzzy and hard to read".
4. **Generic PDF readers get in the way.** MusicReader, an open-source Windows sheet reader, was written because "sheet music is tall and narrow, monitors are short and wide". Its author also wanted to stop fighting zoom, partial pages and toolbars. Adobe Community users complain that Reader scrolls up and down instead of turning pages, and that their hands should be playing, not paging.
5. **The Windows reader market is thin, and most of it is not built for guitarists:**
   - forScore is iPad and Mac only.
   - OnSong is Apple-first, and one guitarist says it "doesn't handle tabs or PDF's very well".
   - MobileSheets runs on Windows (paid, with tablet and pedal focus) and has two-page mode and cropping. Its forum reports crop and two-page display quirks.
   - LinkeSOFT SongBook and Chordle are ChordPro and text-chord apps.
   - enScore is a free Store PDF viewer.
   - MuseScore and Guitar Pro are for notation files, not scans.

   **None of them open 1990s fax-format scans.**
6. **Printing matters.** Players print one song to put on a stand or take to a lesson, so the job is often "print pages 3–4 of this issue".

### 1.3 Who has both problems

The core user is an **older guitarist, roughly 40–65 and Windows-based**. In the 1990s they scanned tab pages from Guitar World, Guitar for the Practicing Musician, Guitar One and similar magazines with a bundled scanner and Ulead iPhoto Plus or fax software. Today they have a backup folder of `.001`/`.dcx` files that nothing opens, often mixed in with newer PDFs and JPEGs. A second, larger group has no legacy files: **players with folders of scanned tab PDFs and images** who want a fast, free, offline Windows reader with crop, rotate and two-up view.

---

## 2. Vocabulary to use in copy

Use the words people search for. Explain "JT Fax" and "SciFAX" only after the user recognises the extension.

| Concept | Words people actually use / search |
|---|---|
| The files | ".001 file", ".001 .002 .003 files", "numbered files", "old fax files", "fax image", "DCX file", "multi-page PCX", ".sci file", "G3 fax", "TIFF fax" |
| The failure | "can't open", "won't open", "Windows doesn't know how to open", "7-Zip cannot open file as archive", "unexpected end of data", "unknown file type" |
| The software era | "1990s", "Windows 95", "old scanner software", "Ulead iPhoto Plus", "Hayes JT Fax", "WinFax", "fax modem" |
| The content | "guitar tabs", "tab", "transcriptions", "tab sections", "tab books", "songbook", "Guitar World tabs", "Guitar One", "Total Guitar", "Guitar Techniques", "magazine scans" |
| The collection | "my tab folder", "tab collection", "scans", "PDFs", "boxes of magazines", "back issues" |
| Cleanup | "upside down", "rotated", "black borders", "white margins", "crop", "two pages per scan", "spread", "crooked", "fuzzy" |
| Reading | "two-page view", "side by side", "page turn", "full screen", "on the music stand", "no toolbars" |
| Output | "convert to PDF", "save as PNG", "print", "print one song" |
| Platform / price | "Windows", "Windows 10/11", "free", "offline", "no upload", "no account", "portable" |

Phrases to avoid in headlines: "G3 MH", "CCITT", "FIO module", "JTF". Put them in a format table further down for searchers.

---

## 3. Ten pain-point statements Riffle answers

1. "I have a folder of `.001`, `.002`, `.003` files from the 90s and nothing on Windows 11 opens them."
2. "7-Zip says my `.001` file isn't an archive, so what is it?"
3. "IrfanView and the Photos app don't recognise my old fax-format scans, and I don't want to buy a fax-viewer trial."
4. "I don't want to upload personal scans to an online converter just to see what's in them."
5. "I scanned years of Guitar World tab sections and can't find which file has the song I want."
6. "Half my scans are upside down and have thick black scanner borders."
7. "PDF readers make me zoom and scroll. I want the page big, or two pages side by side, like the magazine."
8. "My tab collection is a mix of PDFs, JPEGs, TIFFs and old fax files, and I need a different program for each."
9. "I just want to print pages 3 and 4 for the music stand without exporting anything first."
10. "I want to turn these old files into normal PDFs or PNGs before the last machine that can read them dies."

---

## 4. Positioning

### One-sentence options

1. **Riffle is a free Windows reader for your scanned guitar tabs, including the 1990s fax-format files nothing else opens.**
2. **Open, clean up, read and print scanned guitar tabs on Windows, from today's PDFs to `.001` fax files from 1996.**
3. **Your old tab scans, readable again: Riffle opens the `.001`, DCX and SciFAX files 90s scanner software left behind, then lets you read, print or save them as PDF.**
4. **A music-stand reader for Windows that crops scanner borders, fixes upside-down pages and shows tabs two pages at a time.**
5. (Search-led, for the README's first line) **Can't open `.001` files from an old scanner or fax program? Riffle opens Hayes JT Fax, SciFAX, DCX and G3 pages on Windows, free.**

Recommendation: use #1 as the tagline. Use #5 as the README intro sentence, because it carries the search terms. Use #4 as the feature-section lead.

### Who it's for

- Guitarists with 1990s scans in `.001`/`.002`, `.dcx`, `.sci` or `.fax` formats made by Ulead iPhoto Plus, Hayes JT Fax or similar software.
- Players with folders of scanned tab-magazine pages or tab-book PDFs who want to browse with previews and read full-screen.
- People whose scans need light fixing: crop the border, rotate upside-down pages, view two pages as a spread.
- People who want to print one song or save a clean PDF or PNG.
- Windows 10/11 users who want something free, local and offline, with no account.

### Who it's not for

- People who want to edit or write tab: use Guitar Pro, TuxGuitar or MuseScore.
- People who want notation playback or OCR to MusicXML: use MuseScore, PlayScore or SmartScore.
- iPad and Android users: use forScore or MobileSheets.
- Gigging players who need setlists, pedal page-turns or ChordPro transposition: use MobileSheets, OnSong or SongBook.
- Anyone looking for tabs to download. Riffle reads files you already own.
- People splitting `.001` archive volumes: use 7-Zip. Riffle should say this plainly and help them tell the two apart.

---

## 5. Evidence (quotes and facts by source)

### Fax and legacy formats
- **fileinfo.com (.001):** it lists a "Fax file" type, a "fax image file created by various fax devices and software programs", with later pages in `.002`, `.003`. Its other `.001` types are split archive, Norton Ghost, Multimedia Fusion and Snes9x.
- **filext.com (.001):** 21 associations. They include 7-Zip (main), HJSplit "split file chunk", "JT Fax (Hayes): fax data" and "PhotoImpact: TIFF image archive subfile (page)".
- **filext.com (JTF):** "JTF files mostly belong to Hayes JT Fax". GraphicsConverter, PhotoPhilia and XnView are listed.
- **filext.com (SCI):** SciFax is listed as "Scitex Continuous Tone (CT2T) bitmap image/Fax". The main association is Scilab.
- **filext.com (DCX):** "consists of a header and a set of bitmap images stored in PCX format". Programs include Intel SatisFAXtion, PCX-DCX Fax Viewer, XnView, IrfanView, ACDSee and Ulead Photo Explorer.
- **fileinfo.com (DCX):** calls DCX a legacy format. FaxSee Pro and ACCPAC FAXserve are discontinued.
- **IrfanView formats page:** fax support is limited to G3 and SFF, both plugin-only and read-only.
- **IrfanView plugins page:** "SFF - allows IrfanView to read SFF (Structured Fax) Files".
- **XnView forum:** fax-format request answered with "not yet implemented" (FTF fax).
- **fileformat.info (FAX):** "There is no one single FAX format". It notes HiJaak supported 22 fax formats.
- **7-Zip bug tracker #157:** 7-Zip "treats each file with .001 extension as split archive".
- **Microsoft Q&A / windowsdigitals:** the standard answer is to extract `.001` with 7-Zip with all parts present. One user reports "Unexpected end of data".
- **GFI FaxMaker support:** `.fax` "is a .tif file", so the advice is to rename it. That does not apply to raw G3.
- **Fedora list:** Microsoft fax TIFFs are "not standard TIFF's because the Gimp will not open" them.
- **LEADTOOLS blog:** fax images can render "with half the height it should have" (aspect ratio). This is relevant to Riffle's G3 decoding.
- **netpbm faxformat(1):** MH is "sometimes called 'G3,' but that is a poor name".
- **COMPUTE! July 1991 (JT Fax 4800):** "Faxes are captured and stored automatically". JT Fax can "convert its fax files from and to PC Paintbrush files (PCX)". Its software was memory-resident and did not work alongside Windows.
- **Hayes company history (referenceforbusiness):** Hayes acquired JT Fax in August 1989. **Wikipedia:** Hayes was liquidated in 1999.
- **WinWorld (Ulead iPhoto Plus 4.x):** 1996, "a Microsoft Windows based image editor bundled with scanners".
- **Corel (iPhoto Plus page):** "Iphoto Plus Is Now Part of PaintShop Pro". It says the "last and most popular version was iPhoto Plus 4".
- **Ulead iPhoto Plus 4 readme (discmaster):** iPhoto Plus 4 "comes with over thirty modules" in the FIO folder. **Ulead FIO help (1997):** SatisFAXtion fax format, "Ulead programs fully support this format".
- **file-extensions.org (QFX):** QuickLink fax bitmap; also clashes with Quicken.
- **Softpedia (Smart FaxSee / FaxSee Pro):** opens QuickLink QFX and similar. FaxSee Pro's free version cannot convert without registration.

### Guitarists, tabs and scan reading
- **RickResource forum:** "I keep all of the magazines that have song transcriptions in them"; "the quality of the magazine transcriptions is notably higher"; "they're in boxes, labelled by year, in the basement"; "I will sometimes go back and find a transcription (if I can)".
- **Rig-Talk (tab section scans):** "entire years worth of guitar world, guitar school, guitar heros" in PDF, "ONLY the tab sections". A second thread: "searching gets too many garbage results".
- **Guitar World Tab Index:** an official spreadsheet listing every song transcribed in GW and its sister magazines.
- **Rig-Talk / musicplayer / UMGF (via search):** readers keep issues only for tabs. One averaged "1 'lesson' column and 1 tab I was interested in per issue".
- **IMSLP forum:** a request for a Windows tool that "automatically determines the borders of a scanned music score". Replies say ScanTailor "does NOT work on PDFs" and BRISS and PDFill crop only manually.
- **Zubersoft MobileSheets forum (thread 10088):** "MS doesn't seem to recognize the rotation performed in Preview".
- **Zubersoft forum:** cropping distorts two-page display in MobileSheets on Windows. Users split two-page scans in PDFsam.
- **Adobe Community:** "ability to split a scanned book that has two pages per scan". Reader swipes "up or down which is not suitable" for sheet music.
- **MusicReader (GitHub, rlabbe):** "Sheet music is tall and narrow, monitors are short and wide". It has a two-page mode and auto border crop, which "does not perform well on noisy scans".
- **JustinGuitar community:** users scan songbook pages with phone apps to PDF, then sync them to a tablet.
- **Tab book review (via search):** scanned tab "fuzzy and hard to read".
- **MacRumors (OnSong):** "really doesn't handle tabs or PDF's very well".
- **Windows Central / Microsoft Store:** MobileSheets has two-up, half-page turns and auto-crop, and is aimed at tablets with pedals. enScore is a free Store PDF viewer. forScore is Apple-only.
- **WPS help:** a dedicated "remove black scan borders from PDF pages" article. Cropping in basic viewers "only visually hides" the borders.

---

## 6. Sources

Fax and legacy formats
- https://fileinfo.com/extension/001
- https://filext.com/file-extension/001
- https://filext.com/file-extension/JTF
- https://filext.com/file-extension/SCI
- https://filext.com/file-extension/DCX
- https://fileinfo.com/extension/dcx
- https://fileinfo.com/extension/sci
- https://file.org/extension/fax
- https://filext.com/file-extension/FAX
- https://www.fileformat.info/format/fax/egff.htm
- https://www.irfanview.com/main_formats.htm
- https://www.irfanview.com/plugins.htm
- https://newsgroup.xnview.com/viewtopic.php?p=160328
- https://newsgroup.xnview.com/viewtopic.php?p=7314
- https://sourceforge.net/p/sevenzip/bugs/157/
- https://windowsdigitals.com/?p=28003
- https://learn.microsoft.com/en-us/answers/a/5523786
- https://support.gfi.com/article/107015-viewing-fax-files
- https://listman.redhat.com/archives/fedora-list/2005-April/123335.html
- https://leadtools.com/blog/pdf/convert-faxes-embedded-pdf-tif
- https://man.archlinux.org/man/faxformat.1.en
- https://www.atarimagazines.com/compute/issue131/34_Hayes_JT_Fax_4800_Po.php
- https://www.referenceforbusiness.com/history2/39/Hayes-Corporation.html
- https://en.wikipedia.org/wiki/Hayes_Microcomputer_Products
- https://winworldpc.com/product/ulead-iphoto/4x-plus
- https://www.paintshoppro.com/en/pages/old-brands/iphoto-plus
- https://discmaster.textfiles.com/file/13731/IPP4_5IN1.ISO/ipp4.eng/readme.hlp/readme.pdf
- https://discmaster.textfiles.com/file/3357/Electronic%20Clipper%201997%20July.iso/browser/ulead2/fio.hlp/fio.pdf
- https://www.file-extensions.org/extension/qfxx
- https://www.softpedia.com/get/Office-tools/Fax-Telephony/Smart-FaxSee.shtml
- https://www.softpedia.com/get/Office-tools/Other-Office-Tools/Pcx-Dcx-Fax-Viewer.shtml
- https://filext.com/file-extension/FXR
- https://www.techrepublic.com/forums/discussions/a-faxawd-file-in-95-to-a-tif-in-2000/

Guitarists, tabs, readers
- https://www.rickresource.com/forum/viewtopic.php?p=133730
- https://www.rig-talk.com/forum/threads/guitar-magazine-tab-section-scans-in-pdf-data-dump.210067/
- https://www.rig-talk.com/forum/goto/post?id=2941387
- https://www.rig-talk.com/forum/threads/old-issues-of-guitar-one-guitar-world-guitar-what-should-i-do-with-them-lol.259453/
- https://www.guitarworld.com/features/tab-index
- https://thegearforum.com/threads/guitar-for-the-practicing-musician-archive.7890/post-368653
- https://forums.imslp.eu/viewtopic.php?p=45249
- https://zubersoft.com/mobilesheets/forum/thread-10088.html
- https://zubersoft.com/mobilesheets/forum/showthread.php?tid=4460
- https://community.adobe.com/t5/acrobat-discussions/ability-to-split-a-scanned-book-that-has-two-pages-per-scan/m-p/1879295
- https://community.adobe.com/t5/acrobat-reader-mobile-discussions/scrolling-sheet-music-on-kindle-fire/td-p/9725757
- https://www.wps.com/office-quick-solution/pdf-troubleshooting/how-to-remove-black-scan-borders-from-pdf-pages/
- https://github.com/rlabbe/MusicReader
- https://community.justinguitar.com/t/beginner-songbook-pdf-version-available/243023
- https://forums.macrumors.com/threads/any-one-use-the-onsong-guitar-music-app.2285127
- https://www.windowscentral.com/mobilesheets-review-making-it-easy-read-and-annotate-music
- https://apps.microsoft.com/detail/9nblggh6ct6d
- https://airturn.com/blogs/apps/enscore-sheet-music-viewer
- https://alternativeto.net/software/forscore
- https://windowsreport.com/songbook-apps-pc/
- https://www.banjohangout.org/topic/408983
