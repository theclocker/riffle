# Ulead iPhoto Plus 4.0 (1996/97): feature inventory

This document lists what the original program did, as a basis for deciding what a modern tab-page viewer (viewer, browser and print) should carry over.

**Method.** Static inspection only; no executable was run. Sources:

- The PE resources (RT_MENU, RT_DIALOG, RT_STRING, RT_ACCELERATOR) of the EXEs and DLLs, dumped with `re_scripts/peres.py`.
- The user guide `IPP4.ENG/MANUAL/IPEGUIDE.PDF` (52 pages), extracted with `re_scripts/pdftext.py`.
- The WinHelp files (`IPE.HLP`, `PE4.HLP`, `DB.HLP`, `GUIDE.HLP`, `FIO/FIO.HLP`, `SCANNER.HLP`), decoded with `re_scripts/hlp.py` (LZ77 and Hall phrase decompression).
- The plain-text `.CNT` contents files.

All scripts are in `<scratch>\re_scripts\`, and the raw dumps are in `...\re_scripts\out\`.

**Citation keys.**

- `IPE:MENU129` means IPE.EXE, menu resource 129. `IPE:DLG254` means a dialog resource and `IPE:STR14343` means string ID 14343.
- `PDF p.N` is a page of IPEGUIDE.PDF. The PDF page index equals the printed page number.
- `IPE.HLP "Topic"` is a WinHelp topic title.

**Evidence labels.**

- **[O] Observed:** stated directly in a resource, a help topic or the PDF.
- **[I] Inferred:** reasoned from indirect evidence. The reasoning is given.

Paths are relative to `scratchpad\iso\IPP4.ENG\`.

---

## 0. Program map

| Component | Role | Evidence |
|---|---|---|
| `PROGRAMS\IPE.EXE` (2 MB, MFC 4) | **iPhoto Plus 4**, the MDI photo editor. Task-oriented UI: a Group bar on the left (QuickTask, Start, Adjust, Enhance, Finish) and a Task bar across the top. | [O] PDF p.9–11; IPE.CNT "Groups"; IPE:STR23362–23366 |
| `PROGRAMS\PE4.EXE` (244 KB, MFC) | **iPhoto Plus 4 Explorer**: a separate thumbnail file browser with a folder tree and thumbnail pane. It hands images to IPE.EXE or to another editor. | [O] PE4.HLP "What is Explorer?"; PE4:STR20010 `ipe.exe` |
| `U32BROWS.DLL` | Shared "Browse" (find files) dialog: name wildcard, sort, delete, rename, scan subfolders. | [O] U32BROWS:DLG100; DB.HLP "Browse dialog box" |
| `U32FILE.DLL` | Shared Open dialog with image preview and file info, plus the Preferences property sheet (Memory, Display, File Format, Photo CD, Associate). | [O] U32FILE:DLG110–114, DLG132 |
| `U32PRINT.DLL` | Print dialog, Layout dialog and printer Options (Calibration, Halftone, PostScript). | [O] U32PRINT:DLG101–105, 254, 1538 |
| `U32SLIDE.DLL` | Slide show and screen saver builder and player (`.shw` files). | [O] U32SLIDE:DLG1226, 5000–5004 |
| `U32CVT.DLL` | Data-type conversion dialogs (B&W↔Grayscale, 16/256-colour, HiColor). | [O] U32CVT dialog titles; DB.HLP "Convert to …" |
| `U32VIEW.DLL` | "Ulead QuickViewer" Explorer shell extension. It opens items in an external viewer (`viewer3.exe`), which is **not** on the CD. | [O] U32VIEW:STR336–337, 400–401; PE4:STR20009, 10007; [I] viewer not shipped (absent from the PROGRAMS listing) |
| `PROGRAMS\FIO\*.FIO` | File-format plug-ins: BMP, CUR, **FAX**, JPG, PCD, PCX, PNG, PSD, RLE, TGA, TIF, TPL. | [O] directory listing; IPE.HLP "File formats supported…" |
| `PLUGIN\*.UPI` | Calendar, Red-eye, Turnpage and Video-capture plug-ins. | [O] directory listing |
| `TEMPLATE\*\*.TPL` | Greeting card, business card and frame *object* templates. These are not print layouts. | [O] file listing; IPE.HLP format list "Ulead Template (TPL)" |
| `IPPLUS.ENG\` | iPhoto Plus **1.2** for Windows 3.1 (16-bit NE, SZDD-compressed). Its menus are a classic paint-program set: File/Edit/Image/View/Capture/Window. It has no Explorer and no fax format strings. | [O] decompressed `IPPLUS.EX_` strings; [I] no fax support (grep for fax/dcx/hayes found nothing) |

---

## 1. Menu trees with accelerators

### 1.1 IPE.EXE, iPhoto Plus 4 (editor)

There are two main menus. MENU128 is shown when no image is open. MENU129 is shown when an image is open; it is reproduced below. Shortcuts come from the menu text, cross-checked with ACCEL128. [O] IPE:MENU128, MENU129, ACCEL128.

```
File
  New...                 Ctrl+N
  Open...                Ctrl+O
  Open Template...
  Close                  Ctrl+W
  ---
  Save                   Ctrl+S
  Save As...
  ---
  Acquire ▸  Image... | Select Source... | --- | Input Device Troubleshooter...
  ---
  Print Preview ▸  Normal... | Tile... | Poster
  Print...               Ctrl+P
  ---
  Send...                          (MAPI e-mail)
  ---
  Preferences...         F6
  ---
  Exit                   Ctrl+Q
  (recent files list, up to 9)     [O] IPE.HLP "Recently Opened Images"
Edit
  Undo Before ▸ (history list)     Ctrl+Z, Alt+Backspace
  Redo To ▸ (history list)         Ctrl+Y
  ---
  Cut   Ctrl+X / Shift+Del     Copy  Ctrl+C / Ctrl+Ins
  Paste Ctrl+V / Shift+Ins     Clear Del
  ---
  Select ▸  None | All (Ctrl+A) | Invert | Make Floating | Merge Floating | --- | Properties...
  Stitch...
  Crop                   Ctrl+R
  Fill...                Ctrl+F
  Rotate & Flip ▸  Flip Horizontally | Flip Vertically | --- |
                   Rotate Left 90° | Rotate Right 90° | Rotate 180° | Rotate Freely
  Free Resize
View
  Actual View
  Zoom In                +
  Zoom Out               -
  Fit in Window
  Full Screen            Ctrl+U
  ---
  Photo Properties...    Alt+Enter
Photo
  Color Balance...       Ctrl+L
  Lighting...            Ctrl+B        (brightness / contrast / gamma)
  Focus...               F7            (sharpen / blur)
  Hue & Saturation...
  ---
  Resize...              Ctrl+G        (size or density)
  Frame & Shadow...
  Convert ▸  Black & White (1-bit) | Grayscale (8-bit) | Indexed 16-Color (4-bit) |
             Indexed 256-Color (8-bit) | True Color (24-bit)
  Windows Wallpaper...
Window
  Cascade                Shift+F5
  Tile Horizontally
  Tile Vertically        Shift+F4
  Arrange Icons
  ---
  Effect Palette
  ---
  Tile with iPhoto Plus 4 Explorer
  (list of currently open images)  [O] IPE.CNT "Currently Open Images"
Help
  iPhoto Plus 4 Tour... | Photo Capture Tour... | --- | Ulead iPhoto Plus 4 Help...  F1 |
  --- | iPhoto Plus 4 Screenbook | --- | About Ulead Products | On-line Registration | --- |
  About iPhoto Plus 4
  (Shift+F1 = context-sensitive "What's this" help)   [O] ACCEL128 → 57669, IPE:STR57669
```

**Other accelerators in ACCEL128.**

- [O] `Space` maps to command 36072, and the dispatchers for Ctrl+V/Shift+Ins (36070), Ctrl+A (36073) and `+`/`-` (36075/36076) have no strings of their own.
- [I] These are context-sensitive dispatchers that route to the active tool or window. Space is probably a temporary hand/pan or tool toggle; this is unconfirmed.

**Popup and context menus.** All [O] from IPE:MENU127, the bank of popups.

| Menu | Items |
|---|---|
| Floating-selection ("Object") | Undo/Redo, Select Base Image, Select Previous Selection, Merge, Duplicate, Delete, Add/Remove Shadow, Properties |
| Selection | Undo/Redo, Cut/Copy/Paste/Clear, Select None/All/Invert, Make Floating |
| Effect Palette (FX/VIP/Custom/…) | Apply, Modify Properties and Apply, Use Image as Thumbnail, Reset Thumbnails, Tile Effect Palette left/right/top/bottom |
| Tool panel | Simple Shape, Lasso, Magic Wand, Mask Brush, Eyedropper, **Zoom**, Transform, Retouch, Paint, Clone, Eraser, Fill, Text, Path |
| Zoom-tool popup | Actual View, Fit in Window |
| Transform-tool popup | Rotate Left/Right 90°, Rotate 180°, Flip H/V |
| **Print-preview Options (Normal)** | Fit to Page, Center Horizontally, Center Vertically, --- Size Reset |
| **Print-preview View** | Actual View, Zoom In `+`, Zoom Out `-`, --- Inch, Cm, --- Ruler |
| **Print-preview Options (Tile)** | Fit as many as possible, Customize... |
| **Print-preview Options (Poster)** | Cutting Grid, --- Layout..., Select Pages... |
| Template placeholder "Fit into photo" | Fit by Width & Height, Fit by Width, Fit by Height |
| Replace Photo | Open from file, Scan, Paste from Clipboard |
| Explorer launcher (CVDBA) | iPhoto Plus 4 Explorer; tile position left/right/top/bottom; iPhoto Plus 4 CD Browser |
| Toolbars (MENU302) | Basic/Intermediate/Advanced UI levels; Standard toolbar, Attribute toolbar, Tool & Color panel, Effect Palette, Status bar |
| Units (MENU303) | Pixels, Inches, Cm |

**Task groups.** This is the primary navigation; the menus duplicate it. [O] IPE.CNT "Groups"; PDF p.9–11, 16, 26–27, 33, 37, 44.

- **QuickTask:** Quick card, Calendar, Namecard, Poster, Screen Art, Fax, Copier (and E-Mail, IPE:STR23413)
- **Start:** Open, Scan, Import, New, Paste
- **Adjust:** Undo/Redo, Straighten, Rotate/Flip, Crop, Focus, Lighting, Color, Remove Red Eye, Resize
- **Enhance:** Undo/Redo, Selection, Transform, Text, Paint, Effects, Fit into photo, More
- **Finish:** Save, Calendar, Print (Print / Print tile / Print poster), Screen Art, Export, Send

### 1.2 PE4.EXE, iPhoto Plus 4 Explorer (browser)

PE4.EXE is a separate SDI program, a "visual Windows Explorer for media files". It launches IPE.EXE or another editor. [O] PE4:MENU128, ACCEL128.

```
File
  Open to iPhoto Plus 4      Ctrl+G
  Open to Another Editor
  Play                              (AVI/WAV/MIDI via MCI)
  ---
  Delete                     Del
  Rename...
  Properties...              Alt+Enter
  ---
  Create Thumbnail Files...         (pre-build caches recursively)
  Delete Thumbnail Files...
  ---
  Acquire ▸  Image... | Select Source... | --- | Troubleshooting
  ---
  New Folder...
  Go to...                   Ctrl+F
  ---
  Preferences...             F6
  ---
  Exit                       Ctrl+Q
  (recently visited folders, 0–9)   [O] PE4:STR10013, PE4.HLP "Recently Visited Folders"
Edit
  Copy                       Ctrl+C     (file to clipboard)
  Paste                      Ctrl+V     (file into current folder)
  ---
  Select All                 Ctrl+A
  Invert Selection
  ---
  Search Filename...                (substring match, keyword history)
View
  Always on Top
  ---
  Layout ▸  Full View | Top | Bottom | Left | Right | --- | Hide Folder Tree
  Sort ▸    by Name | by Type | by Size | by Date
  Thumbnail Size ▸  32x32 | 48x48 | 64x64 | 80x80 | 96x96 | 128x128
  Set Background Color...
  Disable Slide Frame
  ---
  Refresh                    F5
  Duplicate Window
  ---
  Toolbars...
Photo
  Wallpaper...
  ---
  Slide Show...
  Screen Saver...
Help
  Ulead %s Help Topics...    F1 | --- | About Ulead Products | --- | About %s
```

**Extra accelerators.**

- [O] `Backspace` = Up One Level (32846, PE4:STR32846).
- [O] `Shift+Del` = "Really Delete" (MENU141).
- [I] Really Delete bypasses the Recycle Bin.
- [I] `Esc` (32855) and `Enter` (32856) have no strings. They are probably "stop thumbnail generation" and "open selection".
- [O] `Shift+F1` = context help.

**Context menus.** [O] PE4:MENU130, 141, 142, 143, 153, 160.

| Menu | Items |
|---|---|
| Thumbnail (image) | Open to iPhoto Plus 4, Open to Another Editor, Copy, Wallpaper, Slide Show, Screen Saver, Delete, Rename, Properties |
| Thumbnail (multimedia) | Play, Open to Another Editor, Copy, Slide Show, Screen Saver, Delete, Rename, Properties |
| Thumbnail (empty area) | Paste, New Folder |
| Folder tree | New Window, Refresh, Go To, Explorer from here (runs `explorer.exe /n,/e,%s`, PE4:STR20063), Show Tree, Parent Folder, Recently Opened Folders |
| Toolbar | Standard Toolbar, Task Bar, Status Bar, Color Buttons, Large Buttons, Show ToolTips, Preferences |

**What PE4 is compared with IPE.** IPE is the editor. PE4 is the browser or "album": folder tree, thumbnails, file operations, slide show and wallpaper. They run as separate processes and cooperate in these ways:

- Drag and drop. [O] PE4.HLP "Opening files"
- IPE's *Window ▸ Tile with Explorer* docks PE4 in compact mode beside the editor. [O] IPE.HLP "Tile with iPhoto Plus 4 Explorer"; IPE:STR34650–34653
- IPE opens PE4 to pick a file for Quick tasks (Poster, Namecard, Calendar, Wallpaper). [O] PDF p.20, 22–24

---

## 2. Viewing features

| Feature | Details | Ev. | Source |
|---|---|---|---|
| Actual View (1:1) | "Show an image at its actual size (100%)". | O | IPE:MENU129 id 33311, STR33311 |
| Zoom In / Zoom Out | Keys `+` / `-`. Status-bar buttons. Zoom tool: click to zoom, drag a rectangle to zoom into an area. | O | ACCEL128; PDF p.12; IPE:STR14801 |
| Zoom range | **1/16x … 1x … 16x**, integer steps. The Zoom-tool attribute bar has a trackbar from 1/16x to 16x and a "View" button. | O | IPE:STR23330–23344, DLG186 |
| Zoom shortcuts Ctrl+0…9, Ctrl+Shift+0 | Menu strings exist ("&1x Ctrl+1", "1/&2x Ctrl+2", …, "1&0x Ctrl+Shift+0") but are **not** in ACCEL128. | I | IPE:STR21250–21276. Probably inherited from the PhotoImpact codebase and not wired up in iPhoto. |
| Fit in Window | "Optimize an image's window size and zoom ratio": the largest zoom with no scroll bars. | O | IPE:STR33312, 14346; PDF p.12 |
| Fit by Width / Height | Exists only for **template placeholders** ("Fit into photo"). It is not a view mode. | O | IPE:MENU127 ids 35307–35309; STR14504–14506 |
| Full Screen | Ctrl+U. Hides all UI. Esc returns. | O | IPE.HLP "Full Screen"; IPE:STR33361 |
| Global Viewer (navigator) | When zoomed, press and hold to get a thumbnail with a draggable viewport. Releasing the mouse closes it. | O | IPE.HLP "Global Viewer"; IPE:STR10020–10021 |
| Rulers and units | Show/Hide Ruler. Unit toggle between pixels, inches and cm (status bar button, MENU303). | O | PDF p.12; IPE.HLP "Unit", "Ruler" |
| Status bar | Tool hint, pointer position, pixel colour value under the pointer, zoom buttons, Photo Properties button. Zoom percent shown as `[%d%% %d%%]`. | O / I | PDF p.12; IPE:STR20021 (format string; [I] it is the zoom read-out) |
| Rotate / Flip | Rotate Left 90°, Rotate Right 90°, Rotate 180°, Flip H, Flip V, Rotate Freely (mouse). Transform tool rotates by an entered number of degrees. These **change pixels**; they are edits, not view rotation. | O | IPE:MENU129; IPE.HLP "Rotate & Flip", "Rotating by degree" |
| Multi-window | MDI with Cascade (Shift+F5), Tile Horizontally, Tile Vertically (Shift+F4), Arrange Icons, and a list of open images in the Window menu. | O | IPE:MENU129; IPE.CNT |
| Image-to-image / page navigation | **None in IPE.** No Next/Previous image or page command exists in any IPE menu or accelerator. The user goes back to PE4 to pick the next file. | O (absence) | IPE:MENU128/129, ACCEL128 |
| Slide show (from PE4) | Plays selected files. Transitions: Blind H/V/Chess, Chess, Wipe ×4, Strip ×4, Dissolve, Spiral in/out, Interlace, Concertina, Random. Delay 0–300 s, manual control, sync to audio, repeat, resize large images to fit the screen, hide pointer. Caption attributes: file name, size, dates, attributes, Subject. Text location and alignment. Background music `.mid`/`.wav`. Saved as `.shw`. | O | U32SLIDE:DLG1226, 5000–5003, STR20164–20181, 20200–20208, 20600; DB.HLP "Slide Show and Screen Saver dialog boxes" |
| Slide show keys | Next: Right/Down/Space/Left click. Previous: Left/Up/Right click. Fast forward/back: PgDn/PgUp. First/last: Home/End. Pause: P. Stop: Esc. | O | U32SLIDE:DLG5004; DB.HLP |
| Display options | Hi-color dithering, common palette, ignore background quality, monitor gamma 0.01–7.99 with calibration squares. | O | U32FILE:DLG112; IPE.HLP "Preferences dialog box -- Display" |

---

## 3. Browsing and album features (PE4 Explorer)

| Feature | Details | Ev. | Source |
|---|---|---|---|
| Folder tree + thumbnail pane | Splitter layout like Windows Explorer. Tree width is persisted (`TreeWidth`). | O | PE4.HLP "What is Explorer?"; PE4:STR20091 |
| Layouts | Full View, or **compact docked strip** (single row Top/Bottom, single column Left/Right). Hide Folder Tree. | O | PE4:MENU128; PE4.HLP "Layout" |
| Command line | `PE4 <folder> [/T|/B|/L|/R] [/S.EX1.EX2]`: start folder, docked layout and extension filter. | O | PE4.HLP "Starting iPhoto Plus 4 Explorer" |
| Shell integration | Folder verb "Open with iPhoto Plus 4 Explorer" (`shell\Open with iPhoto Plus 4 Explorer\command`). File associations are set in Preferences ▸ Associate. | O | PE4:STR20069; U32FILE "Associate" |
| Thumbnail sizes | 32, 48, 64, 80, 96, 128 px square. | O | PE4:MENU128, STR20107–20112 |
| Thumbnail look | "Slide frame" border around each thumbnail (toggle). Custom background colour. | O | PE4.HLP "Disable Slide Frame", "Set Background Color" |
| Sorting | By Name, Type (extension), Size (ascending) and Date (newest first). Default sort is persisted (`DefaultSort`). A "Sort by user defined order" string exists without a menu item. | O / I | PE4.HLP "Sort"; PE4:STR32789 ([I] unused) |
| Thumbnail cache ("folder reference files") | Per-folder `IMAGINFO.PE4` + `IMAGEIIO.PE4`. For read-only media (CD-ROM, network) the cache goes to `\ulead.dat\PhotoImpactExplorer` with a max count (`MaxCacheNum`). Compression: None, JPEG or Lossless. Create recursively ("Create Thumbnail Files"). Delete with a size report. | O | PE4:STR20017–20020, 20049–20055; PE4.HLP "Preferences dialog box", "Delete Thumbnail Files"; files in `TEMPLATE\*\` |
| Selection | Click, Ctrl-click, Shift-range, Select All, Invert Selection. | O | PE4.HLP "Selecting files" |
| Find | Search Filename: substring, case-insensitive [I], keyword history (`MaxKeywordNum`, `Keyword%d`). Go To folder (with Browse). Shared Browse dialog: wildcards, sort ascending/descending, recurse subfolders ("Scan"). | O | PE4.HLP "Search Filename"; PE4:STR20102–20103; U32BROWS:DLG100 |
| History | Recently visited folders (0–9) in the File menu and the tree popup. | O | PE4:STR10013, MENU141 |
| File operations | Copy/Paste files, Delete (and "Really Delete"), Rename, New Folder, drag and drop to other apps. | O | PE4:MENU128/141; PE4.HLP "Opening files" |
| Multiple windows | Duplicate Window opens a second Explorer on a folder. Always on Top. | O | PE4.HLP "Duplicate Window", "Always on Top" |
| Status bar | `%d media file(s), Total %d file(s)`; `%d media file(s) selected`; thumbnail-generation progress `%d %%`. "The current folder contains no media files." | O | PE4:STR20043–20045, 20061; PE4.HLP status topics |
| Properties (metadata) | **Attributes:** data type, width, height, resolution, size in memory. **File:** name, format, compression, preview present?, saved size, "Readable?". Prev/Next buttons step through files. | O | PE4.HLP "Properties dialog box"; U32VIEW:DLG1; U32FAX:DLG104 |
| Data-type names shown | Black & White, RGB 8-Color, Indexed 16/256, Grayscale, RGB HiColor, RGB True Color 24/32, CMYK, Vector. | O | PE4:STR20089 |
| Open-with | "Open to iPhoto Plus 4" (Ctrl+G), "Open to Another Editor" (path set in Preferences). Double-click opens images in IPE and plays media. | O | PE4.HLP "Opening files", "Choosing another editing program" |
| Albums | **No album or catalogue database.** Browsing is folder-based only. The "album" role is played by folders plus thumbnail cache files. | O (absence) / I | No album menu or strings in PE4 or IPE. DB.HLP mentions "PhotoImpact Album" only in passing as another product. |
| Open dialog (IPE) | Win 3.1-style list with **Preview** pane, **File information** button, Options (format-specific), Browse (find), Read-only, and "List files of type". | O | U32FILE:DLG132; DB.HLP "File dialog boxes" |
| Template browser | "Open Template" uses Explorer thumbnails of `.TPL` files. | O | IPE.HLP "Open Template File"; PDF p.17 |

---

## 4. Printing features

### 4.1 Print dialog

[O] U32PRINT:DLG1538; DB.HLP "Print dialog box".

- Shows the current printer. Copies spinner. Printer... (Windows Print Setup).
- **Scale to fit the page**, **Center horizontally**, **Center vertically**.
- **Title:** a caption printed under the image.
- **Preview...** button. **Options...** button (see 4.5).
- Progress box: "Now sending image to … on …" with Cancel (DLG105).

### 4.2 Print Preview, Normal mode

[O] IPE.HLP "Normal Print Preview Window", "Print Preview Options & View Menus"; PDF p.47; IPE:MENU127.

- Full-window page preview. The image has 8 resize handles and is dragged to position it.
- Toolbar: **Print**, **Setup**, **Mode** (Normal/Tile), **Copies**, **Start From** (Left/Top offsets), **Title** (`&f` inserts the file name), **Options**, **View**, **Close**.
- Options menu: Fit to Page, Center Horizontally, Center Vertically, Size Reset.
- View menu: Actual View, Zoom In/Out, Inch/Cm units, Ruler (the ruler is not printed).
- Mode picker dialog: Normal, Tile or Poster (IPE:DLG254).

### 4.3 Tile mode: many copies per sheet ("Namecard")

[O] IPE.HLP "Tile Print Preview Window", "Customize dialog box"; PDF p.23; IPE:DLG256.

- **Fit as many as possible** (automatic grid), or **Customize**: Rows, Columns, X/Y spacing, Keep original size (the grid is centred on the page).
- **Cutting Grid:** dotted cut lines. The cutting range width and height can be set (IPE:STR1234–1235).
- Error when the settings don't fit: "Current settings are not valid for tiled printouts" (IPE:STR23430).
- Only **one image** is tiled. [O] PDF p.23 says "copies of your namecard"; [I] there is no N-up of different pages.

### 4.4 Poster mode: one image across many sheets

[O] IPE.HLP "Poster Print Preview Window", "Layout dialog box", "Select Pages dialog box"; PDF p.22; IPE:DLG253, DLG255.

- **Layout:** image size as width/height in units or %, Keep aspect ratio, Fit to page, Left/Top margin, paper width/height (read-only).
- Toolbar: **Pages** (sheet count), **Copies**, **Overlap** (duplicated strip on joined edges).
- **Cutting Grid**.
- **Select Pages:** a grid map of sheets. Print all, or a space-separated list of page numbers.

### 4.5 Printer Options dialog (U32PRINT:DLG101–104)

[O] DB.HLP "Options dialog box".

- **Calibration:** tone-map curve per channel (Master/R/G/B). Show control points, Accumulative, Smooth. Load/Save `.MAP`. Presets: Darken, Highlight, Lighten, Midtone, … (U32PRINT:MENU8).
- **Halftone:** printer default, or shape (Dot, Ellipse, Diamond, Line, Square, Cross), Optimized screen, Frequency (lpi) and Angle. Four edit boxes per row, [I] for C/M/Y/K.
- **PostScript:** Level 2 features, best quality, compress bitmap (JPEG or LZW, level 1–100).

### 4.6 Other print-related features

- **Copier quick task:** scans straight to the printer. [O] IPE.HLP "Copier"; PDF p.25
- **Calendar** (plug-in): photo plus month grid; print or wallpaper. [O] PDF p.24
- **Templates:** `.TPL` files are object templates (cards), not page layouts. [O]
- **Headers/footers:** **none** beyond the single Title caption with the `&f` file-name token. [O] (absence); IPE.HLP "Title dialog box"
- **Multi-page document printing:** **none.** Each print job is one image (×copies, tiled or postered). [O] (absence in menus and dialogs)

---

## 5. Adjustments relevant to scanned bilevel and greyscale pages, and export formats

| Operation | Details | Ev. | Source |
|---|---|---|---|
| **Straighten (auto deskew)** | "Automatically straighten an image according to dominant horizontal and vertical features". Fall back to Rotate Freely. Only on the main image (not on floating selections). | O | IPE.HLP "Straighten", "Straightening images"; IPE:STR14340, 33382 |
| Rotate by degree / freely | Transform tool: enter degrees and press CW/CCW, or drag handles. | O | IPE.HLP "Rotating by degree", "Rotating with the mouse" |
| Rotate 90/180, Flip | Edit ▸ Rotate & Flip. | O | IPE:MENU129 |
| **Crop** | Ctrl+R. Handles appear with no selection; double-click to apply. With a non-rectangular selection, the bounding box is used and filled with the background colour. | O | IPE.HLP "Crop", "Trimming unwanted edges"; PDF p.34 |
| Auto crop / Auto-Process | Post-scan and Auto-Process dialog: Straighten, Crop, **Remove Moiré**, Focus, Brightness, Contrast, Balance, with Preview, Undo and Reset. "You cannot apply post processing to Black-&-White images." | O | IPE:DLG322, STR8090–8098, 23353; IPE.HLP "Acquire Image dialog box -- Post Process" |
| Lighting | Brightness, contrast and gamma with thumbnail previews (Ctrl+B). | O | PDF p.35; IPE.HLP "Lighting" |
| Focus | Sharpen or blur slider, before/after preview (F7). | O | PDF p.34 |
| Resize | **Size** (resample) or **Density** (DPI only, pixels unchanged); standard sizes, keep aspect, units (Ctrl+G). | O | PDF p.36; IPE:DLG107 |
| **Convert data type** | B&W 1-bit, Grayscale 8-bit, Indexed 16, Indexed 256, True Color 24. | O | IPE:MENU129/304 |
| Convert → B&W options | Resolution. Halftone **None (threshold)**, **Dispersed**, **Diffused**, or a pattern shape (Round, Elliptical, Diamond, Line, Square, Cross) with frequency and angle. | O | DB.HLP "Convert to Black & White dialog box"; U32PRINT:STR0–8 |
| **Convert B&W → Grayscale options** | **Cell size** (1 = pure line art; 8 = 65 grey levels) and **Scale down**, which turns grey into a downsampled anti-aliased image. Directly relevant to rendering 200-dpi fax pages legibly at small zoom. | O | DB.HLP "Convert to Grayscale or HiColor dialog box" and the cell-size popup; U32CVT "Black & White to Grayscale" |
| Invert / negative | A string "Reverse the colors of an image or selection" exists, but **no menu item** in iPhoto 4. | I | IPE:STR33412. Not in MENU128/129; probably a PhotoImpact leftover. iPhoto 1.2 had Image ▸ Invert (F8). |
| Despeckle / noise removal | "Despeckle" and "Remove Moire" appear in the effect-name table. The iPhoto Effect Palette visual guide does not list Despeckle, and **effects do not run on B&W or indexed images**. | I | IPE:STR33505, 33531; PDF p.50 effect list; PDF p.10 ("cannot apply effects … to indexed color images"); IPE.HLP "Converting images" |
| Stitch | Join two grayscale or true-colour images. Manual or auto-stitch, overlap range, vertical tolerance, deskew buttons, transparency. | O | IPE:DLG172; IPE.HLP "Joining two images" |
| Undo | Multi-level, maximum 5 levels. Undo Before / Redo To history lists. | O | IPE.HLP "Preferences dialog box -- iPhoto Plus 4"; PDF p.14 |
| Save confirmation | Warns about loss when saving to a lossy format or with floating objects. | O | IPE:DLG335; IPE.HLP Preferences |

**Formats (FIO plug-ins).** [O] FIO directory; IPE.HLP "File formats supported by iPhoto Plus 4"; FIO.HLP. Each FIO exports `ufDLLFileRead_*` and `ufDLLFileWrite_*`, so both read and write are present.

- **Common formats:** BMP (Windows/OS2), PCX, PNG (interlace, description, background colour), JPEG (quality, progressive), TGA, PSD, RLE, CUR. PCD is read only.
- **TPL:** Ulead object template, RLE.
- **TIFF:** IBM PC or Mac byte order. Compression None, **CCITT Group 3 1-D**, LZW (with horizontal differencing) or PackBits. Strip or tile size 4K/8K/16K. Preview. [O] U32TIF:STR610–613, DLG

The help file's open/save versus view-only icons are bitmaps and could not be read. [I] All FIOs export Write functions, so all formats were probably savable except PCD (no write path was inspected).

---

## 6. Fax-specific features

### 6.1 The FAX file plug-in (`PROGRAMS\FIO\U32FAX.FIO`)

[O] Exports and string table; the plug-in describes itself as "Plug-in DLL for various FAX formats, U-Lead Systems Inc. (c) 1994".

| Sub-format | Extension | Exported entry points |
|---|---|---|
| Hayes JT FAX | `.001` | `ufDLL{GetFormatInfo,GetFileData,ShowDlgFileData,FileRead,FileWrite}_Hayes` |
| SciFAX | `.sci` | `…_Sci` |
| Intel SatisFAXtion | `.dcx` | `…_DCX` |
| Generic FAX (G3 1-D encoded) | `.fax` | `…_Gen` |

- **The user's `.001` files are the "Hayes JT FAX" variant.** [O] U32FAX:STR121–122
- **Data type:** only "Black & White (1-bit)" is meaningful. The 4/8/16/24-bit strings are shared table entries. [O] STR110–116; [I] fax is bilevel only
- **Resolution** is shown as `%d Pixels/Inch` or `/Cm`, so the plug-in reads X/Y DPI. Fax files are typically anisotropic: 204×98 normal, 204×196 fine. [O] STR218–219; [I] the anisotropy
- **Format Info dialog** (`ID_BOX_BMP_FORMAT_INFO`): its text is copy-pasted from BMP and is wrong for fax. [O] U32FAX dialog text
- **Properties dialog (DLG104):** Data type, Width, Height, Res, Size; Name, Format, Compression, Preview, Size, "Readable?", with Prev/Next. [O]
- **FAX Save Options (DLG107):** offers "Windows / OS/2 bitmap type", a vestigial copy of the BMP dialog. [O] dialog controls; [I] not meaningful for fax
- **FAX Open Options (DLG109):** a single list box plus OK/Cancel. **U32FAX.FIO does not import `SendDlgItemMessage` or any list-box API.** [O] import table; [I] the list box is never filled, so there is **no page picker** and no user-visible fax open option. If multi-page DCX or Hayes files are supported, it is not through this UI.
- **Settings** are stored in `ULEAD32.INI`, section `UF_FAX`, key `WindowsBmp`. [O] STR230–232
- Multi-page handling inside the decoders is **not determined** statically here. It needs a disassembly of `ufDLLFileRead_Hayes`; see the separate fax-format RE work in `scratchpad\faxprobe\` and `fax.asm`.

### 6.2 The "Fax" quick task (unrelated to the file format)

- It scans via TWAIN and sends through MAPI (MS Exchange fax or other fax software), with a Subject and Message prompt. [O] IPE.HLP "Fax"; PDF p.25; GUIDE.HLP "Faxing"
- The "Copier" task scans straight to the printer. [O]

---

## 7. Preferences of note

[O] IPE.HLP "Preferences dialog box -- …"; PE4.HLP "Preferences dialog box"; PDF p.14.

- **IPE:**
  - Measurement unit.
  - Undo levels, up to 5.
  - Recent files, up to 9.
  - Generation quality (Best or Good).
  - Save-confirmation warning.
  - Tips at startup.
  - Automatically switch to Adjust after opening.
  - Task-bar scroll speed.
  - Memory: temp folders, limit disk and RAM use.
  - Display: dithering, common palette, gamma.
  - Photo CD resolution and type.
  - File associations.
  - Active/inactive file formats (U32FILE:DLG113).
  - UI level: Basic, Intermediate or Advanced (MENU302).
- **PE4:**
  - Number of recent folders.
  - Other editor path.
  - Save folder reference files (thumbnail cache) on or off.
  - Cache count for read-only media.
  - Cache compression.
  - Display gamma and dithering.

---

## 8. Carry over / Modernize / Drop

Recommendations for a modern cross-platform **tab-page viewer**: browse folders, view scanned G3 `.001` pages, print.

| # | Original feature | Decision | Recommendation for the new app |
|---|---|---|---|
| 1 | Hayes JT FAX `.001` reading (also `.dcx`, `.sci`, generic `.fax`) | **Carry over** | This is the core decoder. Also read TIFF CCITT G3/G4, PNG and PDF later. Honour X/Y DPI (fax normal or fine mode), or pages will look squashed. |
| 2 | PE4 folder tree + thumbnail grid | **Modernize** | Google-Drive-style: sidebar tree, breadcrumbs, grid or list toggle, big page thumbnails, preview pane. Keep the "media files only / N of M files" status. |
| 3 | Thumbnail sizes 32–128 px | **Modernize** | A continuous size slider (about 96–320 px). Tab pages need large, portrait thumbnails. |
| 4 | Thumbnail cache files written *into* each folder (`IMAGINFO.PE4`) | **Modernize** | Cache in the OS cache directory, keyed by path, mtime and size. Never write into user folders. Background generation with progress. "Create thumbnails recursively" becomes background indexing. |
| 5 | Sort by Name/Type/Size/Date | **Carry over** | Add natural numeric sort (`page2` before `page10`) and ascending/descending. |
| 6 | Search Filename (substring + history), Go To folder | **Carry over** | Instant filter-as-you-type, optional recursive search, recent and pinned folders (replaces the "recently visited folders" list). |
| 7 | Copy/Paste/Delete/Rename/New Folder in browser | **Modernize** | Keep Rename and Reveal in file manager. Delete only to the OS trash. Drop "Really Delete". |
| 8 | Properties (data type, W×H, DPI, size, format, compression) with Prev/Next | **Carry over** | An info panel: dimensions, DPI, compression, page count, file size, modified date. |
| 9 | Compact docked strip layouts (Top/Bottom/Left/Right) | **Modernize** | A filmstrip of sibling pages inside the viewer, not a separate window. |
| 10 | Separate browser EXE + editor EXE + "Tile with Explorer" | **Drop** | Use a single window, single layout and back/forward navigation, as the user asked. |
| 11 | Actual size, Zoom ±, zoom tool, 1/16x–16x | **Carry over** | Continuous zoom, Ctrl+wheel or pinch, `+`/`-`/`0`. Snap points at 100% and "1:1 device pixels". |
| 12 | Fit in Window | **Carry over / extend** | Fit page, **Fit width** (the most useful mode for reading tabs) and Fit height. Remember the choice per session. |
| 13 | Full Screen (Ctrl+U, Esc) | **Carry over** | F11 / Cmd+Ctrl+F, Esc to exit. Add a distraction-free reading mode with keyboard paging. |
| 14 | Global Viewer (navigator thumbnail) | **Modernize** | An optional minimap when zoomed. Drag-to-pan with space or middle mouse. |
| 15 | Next/Previous page or file | **Add** (missing originally) | PgUp/PgDn, arrows, Home/End within a page set and across files in the folder. Continuous vertical scroll as an option. |
| 16 | Slide show keys (arrows, PgUp/PgDn, Home/End, P, Esc) | **Carry over (as keys)** | Reuse this key map for page navigation. Add an auto-advance or "auto-scroll" reading mode instead of transitions. |
| 17 | Slide show transitions, music, captions, `.shw` files, screen saver | **Drop** | Not relevant to tab pages. |
| 18 | Rotate 90/180, Flip (destructive) | **Modernize** | Non-destructive **view** rotation, per page and remembered. Optional "save rotated copy". Flip can be dropped. |
| 19 | Straighten (auto deskew), Rotate by degree | **Modernize (later)** | An optional non-destructive deskew for crooked scans; useful but not MVP. |
| 20 | Crop (Ctrl+R) | **Modernize (later)** | Non-destructive "trim margins" or auto-crop of white borders for viewing and printing. |
| 21 | Convert B&W→Grayscale with cell size / scale-down | **Modernize** | Implement as **anti-aliased downscaling** of 1-bit pages (area-average to grey) in the renderer. This is essential for legibility below 100%. |
| 22 | Invert (only in v1.2), Lighting / brightness-contrast | **Modernize** | A "dark mode page" invert toggle (render-time) and optional contrast or "ink darkness". |
| 23 | Despeckle / Remove Moiré | **Optional later** | A render-time light despeckle filter for noisy fax scans. |
| 24 | Colour balance, hue/sat, effects palette, paint, text, clone, red-eye, frames, turnpage, templates, calendar, stitch | **Drop** | Photo-editing features outside the viewer's scope. |
| 25 | Undo (5 levels) | **Drop / N/A** | With non-destructive view state, undo is unnecessary. Back/forward navigation history replaces it. |
| 26 | Print dialog: copies, scale to fit, centre H/V, title caption | **Carry over** | Use the OS print dialog where available. Fit to page / actual size / custom %, centring, margins. Optional header/footer with file name and page number (the generalised `&f`). |
| 27 | Print Preview (Normal) with drag-to-position and handles | **Modernize** | An in-app print preview page within the single layout. Show page boundaries and margins. |
| 28 | Tile mode (N copies per sheet) | **Modernize** | Replace with **N-up of different pages** (2-up or 4-up) for tab booklets. Keep the cutting-guide option. |
| 29 | Poster mode (overlap, select pages, cutting grid) | **Drop (or much later)** | Low value for magazine pages. |
| 30 | Print range | **Add** | Print current page, a selection or a range across a multi-page set (never present originally). |
| 31 | Printer Calibration / Halftone / PostScript options | **Drop** | Leave to OS and printer drivers. For 1-bit pages, send at native DPI and do not dither. |
| 32 | Export: TIFF CCITT G3, PNG, BMP, PCX, JPEG, … | **Modernize** | Export the page or selection to PNG, TIFF (CCITT G4) or **PDF (multi-page)**. Skip legacy formats. |
| 33 | Write `.001` / `.dcx` / `.sci` / `.fax` | **Drop** | Read-only legacy support is enough. |
| 34 | TWAIN Acquire, Copier, Fax-send (MAPI), Send e-mail, wallpaper, screen saver | **Drop** | Use OS share sheets if anything. |
| 35 | Display gamma, dithering, common palette | **Drop** | Modern displays and GPUs make these unnecessary. Respect the OS light/dark theme. |
| 36 | File associations, folder context-menu verb, CLI `PE4 <folder> /S.EXT` | **Modernize** | Register `.001` (and friends) per platform. CLI: `app <file-or-folder>`. Accept drag-and-drop onto the window. |
| 37 | Recent files (9) / recent folders (9) | **Carry over** | A "Recent" view in the sidebar, plus pinned favourites. |
| 38 | Basic / Intermediate / Advanced UI levels, task-group navigation | **Inspiration** | The original's "single window, groups on the left" idea fits the requested single-layout design. Use a sidebar of destinations (Library, Recent, Favourites, Print) with the content area swapping. |

---

### Appendix: unresolved items

- **Multi-page `.001` files.** Static resources show no page-navigation UI anywhere in IPE or PE4, and the fax Open Options list box is unpopulated. Whether `ufDLLFileRead_Hayes` reads only the first page is unknown. Resolve by disassembling the decoder, or empirically with `faxprobe`.
- **Commands 36070–36076 (IPE) and 32855–32856 (PE4)** are accelerator targets with no strings. Their behaviour (Space, Esc, Enter) is inferred only.
- **The open/save capability icons** in IPE.HLP "File formats supported" are bitmaps (`|bm*`) and were not decoded.
