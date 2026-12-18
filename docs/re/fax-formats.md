# U32FAX.FIO: FAX format reverse-engineering spec

Source: `U32FAX.FIO` from Ulead iPhoto Plus 4.0. Version resource says "FAX File I/O", FileVersion 3.0.0.0, © 1992-1995. PE32 i386, image base `0x4c500000`.
Method: static analysis only (objdump disassembly plus `.data`/`.rdata`/`.rsrc` dumps). The binary was never executed.
A Python emulation of the decode path was checked against the 7 sample files (`re_scripts/emulate_fio.py`).

Confidence tags: **[O]** Observed directly in code or data. **[I]** Inferred. **[U]** Unknown.
Addresses are VAs. Subtract `0x4c500000` to get RVAs.

---

## 0. Headline findings

1. **The sample files (`1.001`…`7.001`) are Hayes JT FAX, not Generic.** Their first 23 bytes match the Hayes signature `00 40` + 20×`00` + `80` byte for byte, and the extension `001` is the Hayes extension. **[O]** The Generic reader would reject them: its width probe fails (emulated). **[O, emulated]**
2. **Width is detected, never assumed.** No reader has a fixed width such as 1728. The Hayes, Sci and Generic readers decode the first coded line with a 20008-pixel cap. The pixel count of that line becomes the width, and the second line must decode to the same count. **[O]** That is why the samples are 1688 wide: their first line codes 1688 pixels.
3. **Height comes from counting lines.** The reader counts consecutive lines that decode to exactly `width` pixels and stops at the first line that does not. There is no header field and no RTC parsing. **[O]** In the emulation this gives 2330 lines for every sample and consumes the whole file. **[O, emulated]**
4. **Resolution is fixed at 200×200 dpi for Hayes, Sci and Generic.** There is no normal (98 lpi) or fine (196 lpi) distinction. **[O]** DCX takes the DPI from the PCX header, with 200 as the fallback. **[O]**
5. **Only one page is read.** No variant handles more than one page. DCX reads only the first page offset. **[O]**
6. **Compression:**
   - Hayes, Sci and Generic: CCITT T.4 1-D Modified Huffman, LSB-first bit order. **[O]**
   - DCX: standard PCX RLE of 1-bpp scanlines. **[O]**
7. **No INI options are used.** The strings `ULEAD32.INI` and `UF_FAX` exist as resources 230 and 231, but no code loads them. The only profile reads are `win.ini [intl] iMeasure` and `[intl] sThousand`, both for the info dialog. **[O]**

---

## 1. Shared machinery

### 1.1 Format descriptor (in `.data`)
The Hayes, Sci, DCX and Generic GetFileData, FileRead and FileWrite paths take a pointer to a per-format descriptor.

| Off | Size | Field | Hayes `@d760` | Sci `@d7b2` | DCX `@d804` | Generic `@d856` |
|---|---|---|---|---|---|---|
| +0x00 | 60 | display name (overwritten from string resource) | 121 "Hayes JT FAX" | 126 "SciFAX" | 131 "Intel SatisFAXtion" | 136 "Generic FAX (G3 1-D encoded)" |
| +0x3c | 4 | extension (from resource) | 122 "001" | 127 "sci" | 132 "dcx" | 137 "fax" (static default "___") |
| +0x40 | 1 | bit-order selector: `0x0b` = LSB-first, `7` = MSB-first | 0x0b | 0x0b | 0 | 0x0b |
| +0x41 | 1 | EOL marker byte | 0x80 | 0x80 | 0 | 0x08 |
| +0x42 | 4 | `open` fn | 0x4c501880 | 0x4c501880 | — | 0x4c501980 |
| +0x46 | 4 | `sync_eol` fn | 0x4c501a50 | 0x4c501a50 | — | 0x4c501ac0 |
| +0x4a | 4 | header length (set in init) | 0x17 (23) | 5 | 4 | 1 |
| +0x4e | 4 | header bytes ptr (set in init) | `d8a8` | `d8bf` | `d8c4` | `d8c8` |

Evidence:
- Init function `0x4c501110` writes the header length and pointer fields **[O]**:
  ```
  4c501137: mov ds:0x4c50d7ae,0x4c50d8a8 ; mov ds:0x4c50d7aa,0x17     (Hayes)
  4c50114b: mov ds:0x4c50d800,0x4c50d8bf ; mov ds:0x4c50d7fc,0x5      (Sci)
  4c50115f: mov ds:0x4c50d852,0x4c50d8c4 ; mov ds:0x4c50d84e,0x4      (DCX)
  4c50117a: mov ds:0x4c50d8a4,0x4c50d8c8 ; mov ds:0x4c50d8a0,0x1      (Generic)
  ```
- The same function then calls `LoadStringA(ids 0x79,0x7a,0x7e,0x7f,0x83,0x84,0x88,0x89)` to fill the names and extensions. **[O]**
- Raw `.data` bytes **[O]**:
  ```
  4c50d7a0: 0b 80 | 80 18 50 4c | 50 1a 50 4c                (Hayes +0x40..)
  4c50d7f2: 0b 80 | 80 18 50 4c | 50 1a 50 4c                (Sci)
  4c50d896: 0b 08 | 80 19 50 4c | c0 1a 50 4c                (Generic)
  4c50d8a8: 00 40 00×20 80                                   (Hayes header, 23 B)
  4c50d8bf: 44 54 3d 00 80                                   (Sci header "DT=",00,80)
  4c50d8c4: b1 68 de 3a                                      (DCX magic)
  4c50d8c8: 00                                               (Generic header, 1 B)
  ```
- Nothing in the binary writes +0x40 or +0x41. A grep for `d7a0|d7a1|d7f2|d7f3|d896|d897` finds no references. The MSB-first branches (`[desc+0x40]==7` at `0x4c501502` and `0x4c50121b`) are therefore dead code for these four formats. **[O]/[I]**

### 1.2 `ufGetFormatInfo` (all 4 identical except name/ext)
- Implementations: `0x4c501cc0` (Hayes), `0x4c501d90` (Sci), `0x4c501e60` (DCX), `0x4c501f30` (Generic).
- Each allocates 0x70 bytes and fills these fields **[O]**:
  - `+0 word=1`
  - `+2 word=1`
  - `+4 dword=1` [I: supported data type = 1-bit B/W]
  - `+8..+0x18 = 0`
  - `+0x1c` = extension string
  - `+0x20` = display name
  - `+0x50 = 1`
  - `+0x54 = +0x58 = 0`
  - `+0x5c word = 0`
- `ufDLLGetFileFmtNum` (`0x4c501cb0`) returns 4. **[O]**

### 1.3 MH code tables and decode tree
- White table: `0x4c50b000`. Black table: `0x4c50c3b0`. Each has 105 entries of 6 bytes: `{u16 len, u16 code(MSB-first value), i16 run}`. **[O]**
  - Example: white run 0 is `08 00 35 00 00 00` (len 8, code `00110101`).
  - Example: black run 0 is `0a 00 37 00 00 00` (len 10, code `0000110111`).
  - Entries 0–63 are terminating codes, 64+ are make-up codes, and the shared extended make-up codes 1792–2560 are included.
  - The last entry in each table is `0c 00 01 00 fd ff` = EOL (`000000000001`) with **run = −3**.
- `0x4c501000(table, 0x69, tree)` builds a binary tree of 3-byte nodes `{is_leaf, child0, child1}` at `table+0x276`. The calls are at `0x4c501112` and `0x4c501126`. **[O]**
- `read_code` is at `0x4c5014f0`. It walks the tree one bit at a time. **[O]**
  - Bit fetch when `[desc+0x40] != 7` (LSB-first), at `0x4c50159e`: `mov ebp,1 ; shl ebp,cl ; and eax,ebp` → `(byte >> (pos&7)) & 1`.
  - Return values:
    - `-1`: out of buffered bits.
    - `-2`: no child for this bit, an invalid code. The walk stops at the first missing branch.
    - Otherwise the run length, or `-3` for EOL.

### 1.4 `decode_line` (`0x4c5015f0`): common to Hayes, Sci and Generic
State struct (on the caller's stack) **[O]**:

| Off | Field |
|---|---|
| +0x00 | file handle |
| +0x04 | i16 width (probe cap 0x4e28 = 20008 during `open`) |
| +0x06 | i16 height (filled by GetFileData) |
| +0x08 | ptr to read buffer (0x2714 = 10004 bytes, `bss+0x1c`) |
| +0x0c | valid bits in buffer |
| +0x10 | bit position |

Algorithm **[O]** (for the refill rule, see `0x4c501603`–`0x4c50166d`):
```
refill: if pos >= 40016 && valid == 80032 { memmove(buf, buf+5002, 5002); pos -= 40016; n=_lread(fh, buf+5002, 5002); if n<0 return -1; valid += n*8 - 40016 }
x = 0; color = WHITE; acc = 0
loop while width > x:
    saved_pos = pos                                 ; 0x4c50167f (per code, not per line)
    rl = read_code(color==WHITE ? white_tree : black_tree)
    if rl < 0: break
    acc += rl
    if acc + x > width: break                       ; overflow → stop
    if rl < 64:                                     ; terminating code
        paint pixels [x, x+acc) : WHITE → set bits (1), BLACK → clear bits (0), MSB-first packing (0x80>>n)
        x += acc; acc = 0; color = !color
if rl < 0 && rl != -3: pos = saved_pos              ; 0x4c50183d..0x4c501853
if desc.sync_eol(state) < 0: return -1              ; 0x4c501860 call [eax+0x46]
return x
```
- Output polarity: **1 = white, 0 = black**, MSB-first, `ceil(width/8)` bytes per row. **[O]** The white path ORs `0xff`/`0x80>>n` (`0x4c5016fb`–`0x4c501776`). The black path ANDs with the complement (`0x4c50179e`–`0x4c501815`).
- A line normally ends because `x` reaches `width`. During the width probe, where `width` = 20008, it ends when the decoder runs into the EOL/fill zeros and gets -2. The position then rewinds to the start of that code, and `sync_eol` moves forward to the EOL. **[O]**

### 1.5 GetFileData (Hayes `0x4c502140`, Sci `0x4c502230`, Generic `0x4c502320`)
```
w = desc.open(desc, state, fh)          ; must be > 0, else error 0x1b6f "Unknown file format…"
height = 0
while decode_line(desc, state, line) == w: height++
return make_info(desc, state)           ; 0x4c502000
```
Evidence **[O]**:
```
4c5021dc: call 0x4c5015f0 ; movsx ecx,WORD PTR [esp+0x18] ; cmp eax,ecx ; jne done
4c5021ed: inc WORD PTR [esp+0xe] ; … call 0x4c5015f0 ; cmp eax,ecx ; je 0x4c5021ed
```
`make_info` (`0x4c502000`) allocates a 0x2e0-byte info block and fills it **[O]**:

| Off | Value | Meaning |
|---|---|---|
| 0x230 | 1 | [I] |
| 0x232 | 1 | [I] |
| 0x23c | 1 | data type B/W [I: dialog compares `[+0x23c]==1`] |
| 0x244 | 3 | [I] |
| 0x24c | 1 | bits/pixel [I: dialog computes bytes = bpp·w/8·h] |
| 0x250 | width | |
| 0x254 | height | |
| 0x258 | 0x1e8480 | X resolution |
| 0x25c | 0x1e8480 | Y resolution |
| 0x260 | 0x40 | [I] |
| 0x2b4 | −1 | [I] |

Resolution unit is **pixels-per-inch × 10000**. **[O]** The info dialog divides `+0x258` by 10000 to show string 218 "%d Pixels/Inch", and by 25400 to show 219 "%d Pixels/Cm" when `win.ini [intl] iMeasure=0` (`0x4c5025bb`–`0x4c5025da`). So 0x1e8480 = 2,000,000 = **200 dpi**, for both axes.

### 1.6 FileRead (Hayes `0x4c502fe0`, Sci `0x4c503010`, Generic `0x4c503040` → common `0x4c502e40`)
- Calls `open` again, then rejects `width > 4096` with `c32SetDLLErrInfo(…,0x151a,…)` (`0x4c502edc`). **[O]**
- It then decodes exactly `height` lines and hands each one to the host callback. If any line does not decode to exactly `width` pixels, it **aborts with failure** (return 0). **[O]** (`0x4c502f37: cmp [ebx+0x250],eax ; jne fail`)

### 1.7 FileWrite common (`0x4c503070`, used by Hayes and Sci)
- Width > 4096 is rejected. **[O]**
- For each row from the host callback (1 = white, MSB-first) **[O]**:
  ```
  bits = encode_line(desc, row, out, width, startbit=0)      ; 0x4c501300
  n    = (bits-1)/8 + 1                                       ; zero-padded last byte
  out[n] = 0x00 ; out[n+1] = desc[+0x41] (0x80)
  _lwrite(fh, out, n+2)
  ```
  Evidence:
  ```
  4c503124: mov BYTE PTR [edi+eax-2],0 ; mov cl,[ebp+0x41] ; mov [edi+eax-1],cl ; call _lwrite
  ```
- No RTC is written. **[O]**
- `encode_line` (`0x4c501300`) **[O]**:
  - Counts alternating runs, starting with white, where white = bit set (`0x80>>n`).
  - For each run, emits 2560 extended make-up codes while `run > 2560`, then a make-up code `table[64 + run/64 - 1]` if `run > 63`, then the terminating code `run % 64`.
  - Code bits are written MSB-of-code first into the stream LSB-first (`0x4c501210`: `shl bl,cl` path when `[desc+0x40]==0x0b`).
  - The final partial byte has its unused high bits cleared (`0x4c5014ba`).

---

## 2. Hayes JT FAX (`.001`)

### Header
| Offset | Size | Value | Notes |
|---|---|---|---|
| 0 | 23 | `00 40 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 80` | Must match exactly. Read as LSB-first bits it is: 14 zeros + `1` (an EOL), then 167 zeros + `1` (a byte-aligned EOL ending at bit 7 of byte 22). **[O] bytes, [I] interpretation** |
| 23 | … | MH data, line 1 starts immediately at bit 0 of byte 23 | **[O]** (`open` reseeks to `hdrlen` and sets pos=0) |

Every field is fixed. The header carries no width, height, resolution or page number. **[O]**

### Decode
- Width: probe with cap 20008, then the second line must decode to the same value. **[O]** (`open` = `0x4c501880`)
  ```
  4c501893: _llseek(fh,0,0) ; _lread(fh,buf,[desc+0x4a]) ; repz cmps [desc+0x4e] → mismatch ⇒ -1
  4c5018e5: mov WORD PTR [ebx+0x4],0x4e28 ; … call 0x4c5015f0 ; mov [ebx+0x4],ax ; test si,si ; jg
  4c501920: call 0x4c5015f0 ; cmp eax,ecx ; je ok  else -1
  4c501939: _llseek(fh,[desc+0x4a],0) ; _lread(fh,buf,0x2714) ; pos=0
  ```
- Height: line count (§1.5).
- Resolution: 200×200 dpi, fixed.
- Compression: MH 1-D, LSB-first. Every line, including the last, is followed by fill zeros and a byte-aligned EOL whose last byte is **exactly `0x80`**.
- `sync_eol` (Hayes and Sci) = `0x4c501a50` **[O]**:
  ```
  pos = ((pos-1) & ~7) + 8                  ; round up to byte boundary (pos=0 → 0)
  while pos < valid && buf[pos/8] == 0: pos += 8
  if pos < valid && buf[pos/8] == desc[+0x41] (0x80): pos += 8; return 1
  return -1
  ```
- Multi-page: none. **[O]** One file is one page. [I] The `.001` extension suggests the Hayes JT convention of numbering page files `.001`, `.002`, …, but the plugin never opens sibling files. **[O]** (no file-open imports beyond the host-given handle)
- End of image: EOF, or the first line ≠ width. **[O]** The samples have no RTC: they end with `…04 e8 00 80`. **[O]**

### Detection
- The 23-byte exact match is the only check. Extension "001" is declared in FormatInfo. **[O]**

### Writer (`0x4c503150`)
- `_llseek(0)`, then `_lwrite(header 23 B)`, then common writer §1.7: each line is `MH(startbit 0) | 00 80`. **[O]**

### Evidence summary
- Descriptor: `d760`/`d7a0`.
- Init: `0x4c501137`/`0x4c501141`.
- Open: `0x4c501880`.
- Sync: `0x4c501a50`.
- GetFileData: `0x4c502140`.
- FileRead: `0x4c502fe0`.
- FileWrite: `0x4c503150` (`mov eax,ds:0x4c50d7aa ; mov ecx,ds:0x4c50d7ae ; _lwrite`).
- Samples: `xxd` of the first 23 bytes equals the signature in all 7 files. The emulation gives `(1688, 2330)` and consumes 100 % of each file (e.g. 115985/115985 bytes for 1.001). **[O, emulated]**

---

## 3. SciFAX (`.sci`)

### Header
| Offset | Size | Value | Notes |
|---|---|---|---|
| 0 | 5 | `44 54 3D 00 80` (`"DT="`, `00`, `80`) | Must match exactly. The trailing `00 80` is a byte-aligned EOL, the same as Hayes. **[O] bytes**. What "DT=" means is **[U]**. |
| 5 | … | MH data, line 1 at bit 0 of byte 5 | **[O]** |

### Decode, detection, writer
- Identical to Hayes apart from the header. It shares `open` `0x4c501880`, `sync` `0x4c501a50` and EOL byte `0x80`. **[O]** (descriptor `d7b2`: `+0x42=0x4c501880`, `+0x46=0x4c501a50`, `+0x41=0x80`)
- Width is probed, height is the line count, resolution is fixed at 200 dpi, there is one page, and the image ends at EOF or a bad line.
- Writer `0x4c5031b0`: `_lwrite(5-byte header)`, then common writer §1.7. **[O]**
- [U] Real SciFAX files may carry more header information after "DT=". This plugin only accepts the exact 5-byte prefix.

---

## 4. Intel SatisFAXtion DCX (`.dcx`)

This variant is not MH. It is a DCX container of PCX pages and uses its own code paths (no descriptor function pointers). **[O]**

### Container header (12 bytes read, offset 0)
| Offset | Size | Field | Check |
|---|---|---|---|
| 0 | u32 LE | magic `0x3ADE68B1` (bytes `b1 68 de 3a`) | must equal `.rdata 0x4c50a000` **[O]** |
| 4 | u32 LE | offset of page 1 | used **[O]** |
| 8 | u32 LE | offset of page 2 | read but **never used** **[O]** |

### PCX page header (128 bytes at page-1 offset)
| Off | Size | Field | Reader use |
|---|---|---|---|
| 0 | u8 | manufacturer | must be `0x0A` **[O]** |
| 1 | u8 | version | must be `5` or `2` **[O]** |
| 2 | u8 | encoding | must be `1` (RLE) **[O]** |
| 3 | u8 | bits/pixel | must be `1` **[O]** |
| 4 | i16 | Xmin | width = Xmax − Xmin + 1 **[O]** |
| 6 | i16 | Ymin | **ignored** **[O]** |
| 8 | i16 | Xmax | |
| 10 | i16 | Ymax | **ignored** **[O]** |
| 12 | i16 | HDpi | if > 0: Xres = HDpi·10000, else 200 dpi **[O]** |
| 14 | i16 | VDpi | if > 0: Yres = VDpi·10000, else 200 dpi **[O]** |
| 16 | 48 | EGA palette | ignored on read |
| 65 | u8 | nplanes | must be `1` **[O]** |
| 66 | i16 | bytes per line (BPL) | must satisfy `((Xmax−Xmin)>>3) − BPL == −1`, i.e. `BPL == (Xmax−Xmin)/8 + 1` **[O]** |

Evidence (`0x4c503580`) **[O]**:
```
4c5035a6: _lread(fh,hdr,0xc) ; cmp [esp+0x14], ds:0x4c50a000 (0x3ade68b1)
4c5035bf: _llseek(fh,[esp+0x18],0) ; _lread(fh,pcx,0x80)
4c5035d2: cmp pcx[0],0x0a ; cmp pcx[1],5 | 2 ; cmp pcx[2],1 ; cmp pcx[3],1 ; cmp pcx[0x41],1
4c503622: ((Xmax - Xmin) >> 3) - BPL == -1 ?
4c503749: HDpi*5*5*5*5*16 → [+0x258]   (= ×10000), else 0x1e8480
```

### Decode
- **Height** is not taken from Ymin/Ymax. The reader scans RLE from the end of the PCX header to **EOF** and counts rows whose decoded byte count is exactly `BPL`. It stops at EOF or at a row where a run overshoots `BPL`. Height = rows − 1, because the final partial or empty row is counted and then dropped (`0x4c5036f5`–`0x4c503727`). **[O]**
  - [I] Consequence: in a multi-page DCX whose later pages follow page 1, the scan runs on into the next page's 128-byte header and data, which can add garbage rows. A reimplementation should use `Ymax−Ymin+1` and the page offset table instead.
- RLE: if `(b & 0xC0) == 0xC0`, then `count = b & 0x3F` and the next byte is the value. Otherwise `b` is one literal byte. **[O]** (`0x4c5039b6`–`0x4c503a4d`)
- Row bytes are passed to the host as decoded. Polarity is 1 = white, consistent with the writer's palette (index 0 = black, index 1 = white). **[O] palette bytes, [I] host semantics**
- FileRead `0x4c5037c0` re-checks the header and rejects width > 4096. **[O]** It fails (returns 0) if any row's decoded length ≠ BPL. **[O]** (`0x4c503a5b: cmp [esp+0x6e],bp ; jne fail`)
- Multi-page: only page 1 is read. **[O]**

### Detection
- The DCX magic, plus the PCX field checks above. Extension "dcx". **[O]**

### Writer (`0x4c503b30`)
1. Writes the 12-byte container header copied from `.rdata 0x4c50a000`: `b1 68 de 3a 0c 00 00 00 00 00 00 00`. That is magic, page 1 at offset 12, and a zero terminator. **[O]**
2. `_llseek(12)`, then writes a 128-byte PCX header copied from the template at `0x4c50a010` **[O]**:
   - `0a 05 01 01`, Xmin = Ymin = 0
   - **Xmax = width−1**, **Ymax = height−1**
   - HDpi = VDpi = **200** (`c8 00 c8 00`)
   - Palette `00 00 00 | ff ff ff | ff…` (index 0 black, index 1 white, the rest `ff`)
   - Reserved = 0, nplanes = 1
   - BPL = `(width−1)/8 + 1` (the template value `0x06c0` is overwritten)
   - PaletteInfo = 1, the rest 0
3. For each row: if `width % 8 != 0`, sets the padding bits of the last byte to 1 (white): `or [last], 0xff >> (width&7)`. **[O]**
4. PCX RLE per row (runs never cross rows) **[O]**:
   - If byte `< 0x40` and the next byte differs, it is emitted as a literal.
   - Otherwise a run of up to **63** equal bytes is emitted as `0xC0|n, value`. The check is `cmp bx,0x3f ; jl`.

---

## 5. Generic FAX, G3 1-D (`.fax`)

### Layout (as written and as expected by the reader)
| Offset | Content |
|---|---|
| 0 | `00`: 1-byte "header" (`d8c8`), never compared on read **[O]** |
| 1 | `08` = LSB-first bits `0001 0000`: EOL '1' at bit 3. Line data begins at **bit 4 of this byte** (stream bit 12). **[O]** |
| per line | `08`(first data nibble in its high bits) · MH data · `00 00 00` |
| trailer | `00 08 80` ×3 then `00 08 00`: a run of EOLs [I: RTC] **[O] bytes** |

The EOL is **nibble-aligned**: the 11 zeros come from the previous `00` bytes plus bits 0–2, the `1` is at bit 3, and data starts at bit 4. This is unusual. [I] It means the Generic reader really accepts only files laid out like its own writer's output.

### Decode
- `open` = `0x4c501980` **[O]**:
  ```
  _llseek(0) ; _lread(buf,0x2714) ; pos=0
  sync_eol() must succeed                       ; no header comparison
  width = decode_line(cap 20008) > 0 ; second line must equal width
  _llseek(0) ; reread ; pos = 12                ; 0x4c501a2d: mov DWORD PTR [esi+0x10],0xc
  ```
  It does not skip `[desc+0x4a]` bytes. After the rewind it **hard-codes bit 12** as the data start. **[O]**
- `sync_eol` (Generic) = `0x4c501ac0` **[O]**:
  ```
  pos = round_up_to_byte(pos)
  while pos < valid && buf[pos/8] == 0: pos += 8
  mask = (desc[+0x41] == 0x0f) ? 0 : 1          ; desc[+0x41] is 0x08 → mask = 1
  if pos < valid && (buf[pos/8] & mask) == 0: pos += 4; return 1
  return -1
  ```
  - The only validation is that bit 0 of the first non-zero byte is clear. The reader then *assumes* the EOL '1' is at bit 3 and starts decoding at bit 4.
  - Files whose EOLs are byte-aligned as in Hayes (`…00 80`) or not aligned at all fail the width probe. Emulated on our samples it gives `w=12` and then rejection. **[O, emulated]**
- Fixed width? **No**: probed exactly as for Hayes. **[O]**
- Height: line count. Resolution: fixed 200×200 dpi (§1.5). One page.
- Start-of-file acceptance: `sync_eol` succeeds, and the first two lines decode to the same width > 0. There is no magic check. **[O]**
- INI options: none. **[O]**

### Writer (`0x4c503250`) **[O]**
```
_llseek(0); _lwrite(fh, "\x00", 1)
for each row:
    out[0] = 0x08
    bits = encode_line(desc, row, out, width, startbit=4)      ; push 4 at 0x4c503311
    n = (bits-1)/8 + 1 + 3 ; out[n-3..n-1] = 00 00 00 ; _lwrite(out, n)
3× _lwrite("\x00\x08\x80", 3) ; _lwrite("\x00\x08\x00", 3)
```

---

## 6. Detection summary (what the DLL itself checks)

| Variant | Ext (resource) | Signature check | Other acceptance |
|---|---|---|---|
| Hayes | `001` | bytes 0..22 == `00 40 00×20 80` | first 2 lines same width > 0 |
| Sci | `sci` | bytes 0..4 == `44 54 3D 00 80` | first 2 lines same width > 0 |
| DCX | `dcx` | u32@0 == `0x3ADE68B1` | PCX `0A, ver 5/2, enc 1, bpp 1, planes 1`, BPL consistent |
| Generic | `fax` | none | `sync_eol` ok at start, first 2 lines same width > 0 |

- The other `.data` strings, `"___"` (`d892`) and the static English names, are overwritten from resources at init. **[O]**
- [U] How the host (IPP4) picks a reader, whether by extension or by trying each GetFileData, is decided outside this DLL and was not examined.

## 7. Error handling summary
- **Bad code inside a line:**
  1. The bit position rewinds to the start of the offending code.
  2. `sync_eol` moves forward to the next EOL.
  3. The line returns the pixel count decoded so far, which is less than the width. **[O]**
- **Run overflow** (`acc + x > width`): no rewind. The decoder syncs from the current position and returns the partial count. **[O]**
- **EOL inside a line** (`-3`): no rewind. It syncs and returns the partial count. **[O]**
- **Effect on the image** **[O]**:
  - GetFileData: height is **truncated** at the first non-conforming line.
  - FileRead: a line that is not `width` pixels makes the whole read **fail**. In practice that cannot happen inside the counted height.
  - There is **no skipping and no white-fill** of bad lines. **[O]**
- **Width > 4096:** FileRead and FileWrite fail with error 0x151a. The probe cap is 20008. **[O]**
- **DCX:** a row whose RLE byte count ≠ BPL ends the height scan, and fails FileRead if it occurs inside the counted height. **[O]**

---

## 8. Reimplementation guidance (Rust)

```rust
/// One coded variant of the plugin's MH family.
pub struct MhVariant {
    pub header: &'static [u8],      // exact prefix required on read, written verbatim on write
    pub data_start_bit: u64,        // bit offset of line 1 relative to file start
    pub sync: EolSync,
    pub line_trailer: &'static [u8],// appended after each encoded line (after zero-padding to byte)
    pub line_prefix_bits: Option<(u8, u8)>, // Generic: (byte value 0x08, start bit 4)
    pub file_trailer: &'static [u8],
}

pub enum EolSync {
    /// Round up to byte; skip 0x00 bytes; next byte must == marker; data resumes at next byte.
    ByteAligned { marker: u8 },     // Hayes/Sci: 0x80
    /// Round up to byte; skip 0x00 bytes; next byte must have bit0 == 0; data resumes 4 bits in.
    NibbleAligned,                  // Generic
}

pub const HAYES: MhVariant = MhVariant {
    header: &[0x00,0x40, 0,0,0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0,0,0, 0x80], // 23 bytes
    data_start_bit: 23 * 8,
    sync: EolSync::ByteAligned { marker: 0x80 },
    line_trailer: &[0x00, 0x80],
    line_prefix_bits: None,
    file_trailer: &[],
};
pub const SCI: MhVariant = MhVariant {
    header: b"DT=\x00\x80", data_start_bit: 5 * 8,
    sync: EolSync::ByteAligned { marker: 0x80 },
    line_trailer: &[0x00, 0x80], line_prefix_bits: None, file_trailer: &[],
};
pub const GENERIC: MhVariant = MhVariant {
    header: &[0x00],                // written, not validated
    data_start_bit: 12,
    sync: EolSync::NibbleAligned,
    line_trailer: &[0x00, 0x00, 0x00],
    line_prefix_bits: Some((0x08, 4)),
    file_trailer: &[0,8,0x80, 0,8,0x80, 0,8,0x80, 0,8,0x00],
};

#[repr(C, packed)]
pub struct DcxHeader { magic: u32 /* 0x3ADE68B1 */, page_offsets: [u32; 1024] /* 0-terminated */ }

#[repr(C, packed)]
pub struct PcxHeader {          // 128 bytes, little-endian
    manufacturer: u8,  // 0x0A
    version: u8,       // 5 (2 accepted)
    encoding: u8,      // 1
    bits_per_pixel: u8,// 1
    xmin: i16, ymin: i16, xmax: i16, ymax: i16,
    hdpi: i16, vdpi: i16,       // 200 written; 0/neg → treat as 200
    palette: [u8; 48],          // [0]=000000 black, [1]=FFFFFF white
    reserved: u8,
    nplanes: u8,                // 1
    bytes_per_line: i16,        // (width-1)/8 + 1
    palette_info: i16,          // 1
    _pad: [u8; 58],
}

pub struct FaxPage {
    pub width: u32, pub height: u32,
    pub dpi_x: u32, pub dpi_y: u32,      // 200/200 for all MH variants
    pub rows: Vec<u8>,                   // 1bpp MSB-first, 1 = white (plugin convention)
}
```

Decode rules for strict compatibility with the plugin, with recommended relaxations:
1. **Bit order:** LSB-first within each byte for all MH variants. Code values compare MSB-first, so append each fetched bit to the right of the accumulator.
2. **Line loop:** follow §1.4 exactly, including the rewind to the start of the failing code and the variant-specific `sync`.
3. **Width:** the first line decoded with a cap of 20008. Require line 2 to match.
4. **Height:** keep decoding while `line_len == width`.
5. **Resolution:** report 200×200 dpi for all MH variants, so pixels are square.
   - The samples, 1688×2330 at 200 dpi, come out at 8.44″×11.65″, which is page-like. That supports treating them as fine/square-pixel data.
   - *Optional relaxation:* expose a user toggle for 98-lpi "normal" files (double each row). The plugin never does this.
6. **Polarity:** the plugin's internal raster uses 1 = white. Converting to a normal "ink" bitmap means inverting.
7. **Robustness options beyond the plugin** (recommended, and should be flagged as non-faithful):
   - Continue past a bad line, filling it white or repeating the previous row, rather than truncating the height.
   - Accept T.4 files with arbitrary EOL alignment under the Generic path. A standard EOL hunt for 11+ zeros followed by `1` covers this.
   - For DCX, use Ymax and iterate the page offset table to support more than one page.
8. **Detection order suggestion:** DCX magic → Hayes 23-byte signature → Sci 5-byte signature → Generic (trial decode). Use the extension only as a hint.
9. **Writers:** reproduce §2/§3/§5/§4 byte-exactly. Width ≤ 4096 is the plugin's limit and may be lifted.

---

## 9. What was not examined / open unknowns
- **[U]** Host-side format dispatch in the IPP4 executable and U32MISC, and the meaning of U32MISC ordinals 20 and 44. [I] Ordinal 44 is an error reporter: its args are module 0x38d, a code, and a message string.
- **[U]** The semantics of the info-block fields 0x230, 0x232, 0x244, 0x260 and 0x2b4, and of the host callback flags (`push 7 ; push -1 ; push (first?4:last?2:0)|1`). These do not affect file decoding.
- **[U]** Whether genuine Hayes JT and SciFAX files carry richer headers (page number, resolution flag, station ID) that this plugin simply rejects. The plugin accepts only the exact prefixes above.
- **Not read in detail:** the four ShowDlg functions (`0x4c502a80`/`2b70`/`2c60`/`2d50`), which only call `DialogBoxParamA(…, 0x68 "FAX Format Info", DlgProcFileInfo, desc)`. Of `DlgProcFileInfo` (`0x4c502410`) only the size and resolution formatting was read. The CRT region `0x4c503db4+` (memmove etc.) was not read.
- The tree builder `0x4c501000` was read only enough to confirm the node layout. The emulation substitutes a (len, code) dictionary for the tree, which can differ in *where* an invalid code is detected. It does not affect valid streams, because `sync_eol` re-aligns either way.

## Helper scripts
- `<scratch>\re_scripts\annotate.py` annotates `fax.asm` with import names, producing `re_scripts\fax_ann.asm`.
- `…\re_scripts\rsrc_strings.py` dumps the string table resources.
- `…\re_scripts\emulate_fio.py` is a Python model of the Hayes and Generic read paths using the DLL's own MH tables. Run it as `python -I emulate_fio.py U32FAX.FIO files…`.
