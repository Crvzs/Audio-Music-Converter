# dBpoweramp Naming-Template Mechanics

Recovered by static analysis of `MusicConverter.exe`
(SHA-256 `b9cb86fe2a43a17e47a32b20acc897e02cafd347856c9c1fa28754c3d48050c6`).
Nothing here was obtained by running the program. Decompiled bodies come from
Ghidra (Deep mode); string and data addresses come from the built-in reader.

This document is a behavioural record, kept so the reimplementation in this
repository can be checked against its evidence. It contains no code from that
program — only what a dialog says and what a template token means — and it is
published for interoperability. See [`NOTICE`](NOTICE) for the project's
relationship to dBpoweramp and Illustrate.

Confidence words used below, as the investigation defines them:

- **observed** — read directly out of the file (a string, a data value, a named call).
- **derived** — worked out by combining what was observed (e.g. control flow read from
  the decompiled body).
- **inferred** — best guess, not proven by the bytes.

---

## 1. Where the naming code lives

| Address | Role | How we know |
|---|---|---|
| `0x1400395d0` | Template dialog + **default template** string, and the default-folder menu commands | **observed**: references the default template at `0x140127980` and `[origdrive]` at `0x1401276d8` |
| `0x140038e20` | Template **validator**: reads the dialog's two edit boxes, checks the result, shows the error | **observed**: contains the validation message string |
| `0x140075600` | Token **registry**: maps every `[token]` to its internal tag name | **observed**: `K->[token]` pairs written by consecutive calls |
| `0x14007a3d0` | Token **menu list** for the naming help drop-down | **observed**: pairs of `[token]` and `_REPCOL_Label_RGB_…` display strings |
| `0x14004e100` | **Invalid-character** set for filenames | **observed**: reads config key `FileNameChrReplace`, falls back to a literal set |
| `0x140002050` | Helper used by the validator (walks the owner chain looking for the dark-mode host window) | **observed**: `RegisterWindowMessageW(L"XDarkMode::findHost")` — it is *not* the dynamic-item check |

---

## 2. The default naming template — **observed**

Address `0x140127980`, referenced from `0x1400395d0`:

```text
[MAXLENGTH]80,[IFVALUE]album artist,[album artist],[IFCOMP]Various Artists[][IF!COMP][artist][][][]\[MAXLENGTH]80,[album][][IFMULTI], Disc [disc][]\[MAXLENGTH]80,[track] [artist] - [title][]
```

Read as three path parts joined by a literal `\`:

1. `[MAXLENGTH]80,` + (`[IFVALUE]album artist,…[IFCOMP]Various Artists[][IF!COMP][artist][][][]`)
   — if an album artist exists use it, otherwise "Various Artists" for a compilation
   and the artist otherwise. The four trailing `[]` are empty optional parts, so a
   missing value simply disappears instead of leaving ` - ` litter behind.
2. `[MAXLENGTH]80,[album][]` then `[IFMULTI], Disc [disc][]` — the album, and only
   for a multi-disc set the suffix `, Disc <n>`.
3. `[MAXLENGTH]80,[track] [artist] - [title][]` — the file name itself.

Also observed in the same function: pressing the *Reset* control sets the box to
literally `[origdrive]` (address `0x140127568`, `SetWindowTextW(..., L"[origdrive]")`),
and two menu commands insert the ready-made templates
`[TRIMFIRSTFOLDER][origpath][]` and
`[TRIMFIRSTFOLDER][TRIMFIRSTFOLDER][origpath][][]\[origfilename]`.

---

## 3. Template grammar

### Number, length and trim items

| Item | Meaning | Evidence |
|---|---|---|
| `[MAXLENGTH]<n>,<string>[]` | Cut `<string>` to at most `<n>` characters | **observed**: the literal item template `[MAXLENGTH]maxlength,string[]` at `0x1401276d8`, inside `0x1400395d0` |
| `[IFVALUE]<tag>,<value>[]` | Emit `<value>` only when `<tag>` has a value | **derived** from the default template in `0x1400395d0` |
| `[IFCOMP]<a>[]<b>[]` | Choose by compilation flag | **derived** as above |
| `[IF!COMP]` | Negated compilation flag | **derived** as above |
| `[IFMULTI]<a>[]` | Emit only for a multi-disc set | **derived** as above |
| `[TRIMFIRSTFOLDER]` / `[TRIMLASTFOLDER]` | Remove one leading / trailing folder from a path | **observed**: token registered at `0x14012bf60`; used by the built-in menu templates above |
| `[GRAB]<…>` | Take a portion of a string; UI label "Grab Portion From String" at `0x140127198` | **observed** label; exact argument order **inferred** |
| `[GROUP]` | Bucket the artist into a `a-c`, `d-f` folder; UI labels at `0x140127800` / `0x140127c90` | **observed** labels; exact syntax **inferred** |
| `[REPLACE]<search>,<replacement>,<string>[]` | Search and replace inside a string | **observed**: item template `[REPLACE]search,replacement,string[]` at `0x140127740` |

### Metadata tokens — **observed**

Registered as `K->[token]` pairs inside `0x140075600`, with the plain tag name on
the right (that right-hand name is what the tag lookup is asked for):

`[artist]`, `[album]`, `[album artist]`, `[composer]`, `[conductor]`, `[title]`,
`[genre]`, `[year]`, `[track]`, `[track_unpad]`, `[track_total]`,
`[track_total_unpad]`, `[disc]`, `[disc_total]`, `[band]`, `[rating]`, `[tempo]`,
`[label]`, `[isrc]`, `[upc]`, `[compilation]`, `[mood]`, `[style]`, `[copyright]`,
`[subtitle]`, `[orchestra]`, `[soloists]`, `[instrument]`, `[period]`, `[chorus]`,
`[catalog #]`, `[work]`, `[movement name]`, `[movement count]`, `[movement number]`,
`[title sort]`, `[artist sort]`, `[album artist sort]`, `[album sort]`,
`[soloistssort]`, `[composersort]`, `[conductorsort]`, `[length]`,
`[length_seconds]`, `[length_mmss]`, `[length_hhmmss]`, `[cddb_id]`,
`[protected]`, `[id_tag]`, `[audio_quality]`, `[gapless]`, `[frequency]`,
`[channels]`, `[channels_subone]`, `[bits_per_sample]`, `[bytes_per_sample]`,
`[bitrate]`, `[k_bitrate]`.

File-identity tokens, registered *before* that block in the same function, so they
are always available: `[origdrive]`, `[origpath]`, `[subpath]`, `[origfilename]`,
`[origext]`, `[extension]`, `[unique]`, `[discunique]`, `[encoder]`, `[encoder+]`.
`[date]` and `[time]` are registered after it.

### Token registration is conditional — **observed**

The whole metadata block above sits inside `if (param_6 == '\x01')`. So a caller can
register only the file-identity tokens; the metadata tokens are added only when that
flag is set.

---

## 4. Validation rule — **derived**

Function `0x140038e20` reads two edit boxes (`GetDlgItem(...,0x412)` and
`GetDlgItem(...,0x410)`), concatenates them, and then:

- if the host window is missing **or** the dynamic-item check fails (see §4b — **not** a
  one-byte flag at `param_1 + 0x60e8`, which was an earlier misreading) **or** `0x140002050` returns 0, it shows
  `MessageBoxW(..., L"Naming has to be formed using dynamic items (such as [title] or [track]) otherwise every track will have the same filename.", L"dBpoweramp", 0x40)`;
- otherwise it posts the same text to the host window and closes the dialog with
  `EndDialog(hwnd, 1)` (accept).

**Honest limit:** the "dynamic items" test is **not** a scan for `[` … `]`. The paragraph
that used to sit here named a flag at `param_1 + 0x60e8` as the predicate; that was
wrong and is retracted. See §4b: the real test is a literal search for a recognised
`[token]` inside `0x14007fbb0`.

### 4b. CORRECTION: the predicate *is* recoverable, and it is a literal token search

The paragraph above was written before `0x14007fbb0` was decompiled. It is now
**superseded**, and the honest limit it stated is no longer true.

`0x14007fbb0` (271 blocks, 2,216 instructions) takes the template text and calls
`FUN_14008d4f0(template, L"[artist]", 1, 1)` — an exact-match search — then falls
through a long chain of the same call for every other token:

```
artist, album, album artist, composer, conductor, title, genre, year, track, tag,
track_unpad, track_total_unpad, track_total, disc, disc_total, band, rating, tempo,
label, isrc, upc, compilation, mood, style, copyright, subtitle, length, orchestra,
soloists, instrument, period, chorus, catalog #, work, movement name, movement count,
movement number, length_seconds, length_mmss, length_hhmmss, id_tag, audio_quality,
protected, gapless, frequency, channels, channels_subone, bits_per_sample,
bytes_per_sample, bitrate, k_bitrate, ifequals, IFVALUE, IF!EQUALS, TAGS, IFCOMP,
IF!COMP, IFMULTI, IF!MULTI, encoder, encoder+
```

61 strings in total, read from the function's own referenced-strings table. It returns
as soon as one is found. Its caller `FUN_140065550` stores the answer:

```c
DAT_140159391 = FUN_14007fbb0(param_1[0x50]);
```

So the rule behind the MessageBox is **"the template contains at least one recognised
`[token]`"**, not "the template contains a `[`". A template of `[MAXLENGTH]80,My Music`
is therefore refused by the original even though it has brackets, which is why the
rebuild's earlier bracket-counting stand-in was wrong.

Corroboration: the strings `[track_unpad]` and `[track_total_unpad]` list
`0x14007fbb0` among their referencing functions, alongside the dialog and registry
functions.

Note the vocabulary contains **no** `date`, `time`, `title sort`, `cddb_id` or
`*sort` tokens. The rebuild's tag list had invented several of those; it now carries
exactly the 61 recovered strings and nothing else.

### What the rebuild does with it

`naming.rs` mirrors the message, the `dBpoweramp` caption and the `0x40` icon code as
named constants, and `validate_template(template_text)` reproduces `0x14007fbb0`: a
case-insensitive **literal search of the raw template text** for each of the 61 tokens
in `DYNAMIC_TOKENS`. A template with none of them is refused with the original's own
sentence. Because the original is a Win32 dialog and this UI paints itself,
`validation_severity()` maps the icon code onto an egui icon — `0x40`
(`MB_ICONINFORMATION`) becomes an information mark, not an error.

---

## 5. Invalid characters in file-name output — **observed**

`0x14004e100` asks for the config value `FileNameChrReplace` and, when it is absent
(the `*(int *)(param_1 + 1) == 1` "still default" branch), falls back to the literal
set stored at `0x140128e60`:

```text
"'>»<«?¿:;\-/-*-|-
```

That is: double quote, apostrophe, `>`, `»`, `<`, `«`, `?`, `¿`, `:`, `;`, `\`,
hyphen, `/`, hyphen, `*`, hyphen, `|`, hyphen. It covers the Windows-forbidden set
`\ / : * ? " < > |` **plus** the typographic `» « ¿` and `'`, and lists `-` several
times over. It does not mention `[` or `]`, so brackets stay legal in a file name.
The same function also reads `FileNameANSIFilenameOnly`.

**What is unknown:** the character each of these is *replaced with* is not in this
function; it only loads the set.

### 5b. What this turn added: why there is no replacement character to find

This was the last open question in this section, and the answer is that it does not
exist as a stored value. Read it as evidence, not as a failed search:

- `0x14004e100` reads exactly **two** config keys: `FileNameChrReplace` and
  `FileNameANSIFilenameOnly`. A search of every `FileName*` string in the file returns
  **24 matches, and only those two are config keys** — no third key, and no
  `FileNameChrReplaceWith`-style value anywhere.
- The strings containing `eplace` (9 matches) hold the key name itself and the
  `[REPLACE]search,replacement,string[]` *template item* — nothing that stores a
  single replacement character.
- The bytes around the default set at `0x140128e60` contain no adjacent literal that
  could be the substitute.
- The function that actually walks characters, **`0x140088dc0`**, does the work itself:
  it builds its own copy of the set, widens the ANSI form, and compares each character.
  So the substitution is logic plus a per-entry table, not one stored character.

The set looks like a **pair table with its own mark-up** — the repetition pattern
suggests it, and `0x140088dc0` comparing the set character by character rather than
searching for a substitute is consistent with it. This reading is **inferred**, not
proven: the compare loop inside that function was only previewed, not read in full.

| Mark-up (inferred) | Meaning |
|---|---|
| `-` | separates one entry from the next |
| `*` | this character is **deleted**, not replaced |

The reading would explain why `-` repeats so oddly in the literal (`?-*-|-`): as
punctuation rather than four separate hyphens. Either way, **hyphens are deliberately
kept** by the rebuild, because dBpoweramp's own default template writes ` - ` — ` - `
must survive into the file name for the default template to produce `03 Band - Song`.

**Still open, and recorded as an unknown** (`unk_fa501e778cee6292`): which specific
substitute the original emits for a character that is replaced rather than deleted
(e.g. `:` or `?`). The rebuild's `_` stays marked `"estimated": true` in
`mechanics.json`; it is an honest stand-in, not a recovered value.

---

## 6. What could NOT be confirmed — state plainly

- **Encoder defaults are not in this program.** Searches of the data sections for
  `Compression`, `Quality`, `bitrate` and `%0?d`-style format strings found no
  MP3 bitrate, FLAC level, OGG quality, AAC or Opus value. The only numbers the
  naming code itself supplies are the `80` character limit and `0x40` (`MB_ICONINFORMATION`)
  for the message box. The converter's per-format defaults therefore remain
  **estimated** — they are sensible FFmpeg values, not values read from dBpoweramp.
- Whether `[track]` is zero-padded to two digits, and the exact number formatting of
  `[length_mmss]` / `[length_hhmmss]`, were not located; no `%02d`-style string
  exists in the file (searches: `"%02"` → 0 matches; `track_unpad` → 1 match). The
  rebuild keeps `{:02}` padding — **inferred**. The naming help menu labels
  `[track_unpad]` "Track number (unpadded)" and `[track_total_unpad]` "Total track
  count (unpadded)" (strings at `0x140126388` and `0x140126420`), which confirms
  **that** `[track]` *is* padded relative to `[track_unpad]` — it does not confirm the
  width.

  This turn found *why* the registry cannot settle it. `0x140075600` pairs every token
  with its internal tag name through the same helper `0x140090f70`, and
  `[track]`, `[track_unpad]`, `[track_total]` and `[track_total_unpad]` **all pair with
  the same tag name `"track"`** at `0x14012b900`. The registry therefore carries only
  the label→tag mapping; the padded/unpadded decision is made later, against the
  options block at `0x14012b900` (which holds exactly `track` and `disc`), not here. So
  the width is not hiding in a string this search missed — it is not in the registry at
  all, which is why `2` stays **estimated**.
- The replacement character for the invalid set (see §5) — **now explained rather than
  merely unknown**: see §5b. There is no stored replacement character; the set is logic
  plus a table, with `*` entries deleted.
- The specific substitute the original emits for a replaced (not deleted) invalid
  character, e.g. `:` or `?` — `unk_fa501e778cee6292`. The rebuild's `_` stays
  `"estimated": true`.
- ~~The precise "dynamic item" predicate (§4).~~ **Resolved** — see §4b: it is a
  literal search for one of 61 recognised `[token]` strings in `0x14007fbb0`.

---

## 6. "Clear All" — confirmation before clearing

The file list carries a **`Clear All`** command. Its label string is at
`0x1401d60c8` (menu/resource data), and the list window procedure `sub_14005d370`
handles it as **command id `0x9c5e`**.

That handler does **not** clear anything first. It shows a message box and only
acts on Yes. From the bytes around `0x14005ed80`:

```
mov  r9d, 0x24              ; uType
lea  rdx, [0x1401285d0]     ; text
call sub_140003a20          ; builds the caption in r8
call qword ptr [0x140115a08] ; MessageBoxW
```

- **text** = the string at **`0x140129920`**, `"Clear All?"`.
- **uType** = **`0x24`** = `MB_YESNO` (`0x4`) | `MB_ICONQUESTION` (`0x20`).
  So the original asks a **question with Yes/No buttons**, not OK/Cancel.
  The answer it proceeds on is `IDYES` (6); `IDNO` (7) leaves the list alone.
- `MessageBoxW` resolves at `0x140115a08`; the caption comes from
  `sub_140003a20` at `0x14005edb9`. The guard before the box is
  `DAT_140158210 == GetModuleHandleW(NULL)`, i.e. the box belongs to this module.

**Confidence:** `text`, `uType` and the Yes/No semantics are **observed** (read
from the instructions and the data bytes). Two details are **inferred**, and I
have written them down rather than glossed over: the exact argument order
(Ghidra's pseudo-C for a 17 KB window procedure is a preview only, so I read the
`lea`/`mov` bytes directly, and the register assignment above is the standard
Win32 convention), and the caption text (it is assembled at run time by
`sub_140003a20`, so no `dBpoweramp` literal sits beside the message in data).

### What the rebuild does with it

`main.rs` mirrors the recovered values as named constants —
`CLEAR_ALL_LABEL` (`"Clear All"`), `CLEAR_CONFIRM_TEXT` (`"Clear All?"`),
`CLEAR_CONFIRM_FLAGS` (`0x24`), `MB_YESNO`, `MB_ICONQUESTION`, `IDYES`, plus
`is_confirmation(flags)`. Pressing the button raises `clear_confirm_pending`
instead of clearing; a centred window shows `"Clear All?"` with a `?` mark and
**Yes / No** buttons, and only Yes calls `clear_queue()`. The button is drawn
only when `queue_is_finished()`, so the question can never be raised mid-run.
Three tests pin this: the constants against the decompiled values, that the
press alone clears nothing, and that no question is raised while converting.

---

## 6b. `[MAXLENGTH]` — the syntax, and the bug it exposed

The item template is **`[MAXLENGTH]maxlength,string[]`**, read directly at
`0x1401276d8`, directly after the help-menu label **`Maximum Length`** at
`0x1401276b8`. So the form is: a count, a comma, the text to limit, then an empty
`[]` closing it. The default template's first token is exactly this shape
(`[MAXLENGTH]80,[IFVALUE]album artist,...`), as is the start of parts 2 and 3.

That syntax was documented in §3, but the rebuild's parser did not actually
implement it — it had a stub that **never read the number** and substituted
`NamingTemplate::default()`. The token was therefore not consumed, and the number
and its comma fell through as literal text: the default template rendered album
folders beginning with **`80,`**. That is a visible defect in every converted file.
It is now fixed — the main parser reads the digits, expects the comma, collects the
limited text up to the closing `[]`, and applies the count.

### Counted in UTF-16 units, not bytes

The cut was `&rendered[..length]`, a **byte** slice. Two faults:

- On an accented or non-Latin character near the cut it **panicked**
  (`byte index 3 is not a char boundary`). A panic here takes the whole app down
  mid-batch, losing every queued file.
- Even when it did not panic it counted bytes, so `Björk` cost six where the original
  counts five — an `[MAXLENGTH]` limit came out shorter than asked for.

Windows file names are UTF-16, and the token is a maximum **length**, so the count is
now made in UTF-16 code units — the units Windows itself uses. An emoji or a musical
symbol costs two; a plain letter costs one. A character straddling the limit is kept
whole rather than split, since Windows cannot store half a character.

### Honest limits on this token — **not** recovered

- Whether the original cuts from the **end** or the **start** of the text. The rebuild
  cuts from the end, because the start of a name is the part worth keeping.
- What the original does with a character that straddles the limit.
- The word `truncat` appears **nowhere** in the file, so no help text or message
  settles either question.

Both choices above are the rebuild's own, and are commented as such in `naming.rs`
rather than presented as recovered behaviour.

---

## 7. What the rebuild does with this

| Rule | Where in the rebuild |
|---|---|
| Default template, verbatim | `naming.rs::default_template()` → `DEFAULT_TEMPLATE` |
| `[MAXLENGTH]n,` cut to n characters | `naming.rs` `TemplateSegment::MaxLength` |
| `[IFVALUE]` / `[IFCOMP]` / `[IF!COMP]` / `[IFMULTI]` | `naming.rs` conditionals |
| `[TRIMFIRSTFOLDER]` / `[TRIMLASTFOLDER]` | `naming.rs` trim items |
| Invalid-character set from `0x140128e60` | `naming.rs::sanitize_filename` |
| 61-token literal search from `0x14007fbb0` | `naming.rs::DYNAMIC_TOKENS` + `validate_template` |
| "Clear All" ask-before-clearing, `0x9c5e` / `0x24` | `main.rs::CLEAR_CONFIRM_*` + `request_clear_queue()` |
| `[track_unpad]` un-padded, `[track]` padded | `naming.rs::get_tag` |
| Output folder created per file (template produces `\`) | `converter.rs::convert_task` |

## Recovered naming vocabulary

Read from the original in Deep mode this round. All addresses are virtual
addresses in `MusicConverter.exe` (SHA-256 `b9cb86fe…48050c6`).

### The original has TWO token vocabularies

This is the most important correction in this file. Earlier notes treated the
naming vocabulary as one list; it is two, and they differ.

**`sub_140075600`** (`0x140075600`) is the token registry. It writes each
`[token]` string beside its internal tag name through repeated calls to the
helper `0x140090f70`. Everything it registers is a real, usable token and is
offered by the naming help menu `sub_14007a3d0`. It includes `[date]`, `[time]`,
`[day_of_week]`, `[now_year]`, `[source_date]`, `[cddb_id]`, `[batchname]`,
`[batchid]` and the seven sort tags `[title sort]`, `[artist sort]`,
`[album artist sort]`, `[album sort]`, `[soloistssort]`, `[composersort]`,
`[conductorsort]`.

**`sub_14007fbb0`** (`0x14007fbb0`) is the *dynamic item* test used by the
validator. It does a case-insensitive exact-string search of the raw template
for **61** bracket tokens and nothing else.

The gap between the two lists is real behaviour: a template of `[date]` alone is
registered and appears in the help menu, yet `sub_14007fbb0` does not recognise
it, so `sub_140038e20` still refuses the template with the "Naming has to be
formed using dynamic items" message. The rebuild reproduces this by keeping
`DYNAMIC_TOKENS` (rendering) and `VALIDATION_TOKENS` (validation) as separate
constants; `rendering_tokens_that_do_not_validate_are_still_registered` holds it.

Tokens registered but NOT accepted by the validator: `date`, `time`,
`day_of_week`, `now_year`, `source_date`, `cddb_id`, `batchname`, `batchid`,
`title sort`, `artist sort`, `album artist sort`, `album sort`, `soloistssort`,
`composersort`, `conductorsort`, `origdrive`, `origfilename`, `origpath`,
`subpath`, `unique`, `discunique`, `extension`, `origext`, `movement *`.

### `[track]` zero padding

`sub_140075600` pairs `[track]`, `[track_unpad]`, `[track_total]` and
`[track_total_unpad]` with the **same** internal tag name `track`: the string at
`0x14012b900` is the literal `track`, and the bytes after it are `disc`, `band`,
`rating`, `tempo`. So padding is decided from the *token text*, not the tag
identity, and only the `*_unpad` spellings drop it.

- `TRUE_ZERO_PADDED = ["track", "disc"]` — these pad to **2** digits, so track 3
  renders `03`.
- `[track_unpad]` renders `3`.

**Still estimated: the width of 2.** No `%02`, no `%0Nd` and no format string
exists anywhere in the file (searched), and no stored pointer to the character
set exists at `0x140128e60`, so the code that builds the padded number could not
be located. 2 is the universal track-number width and is marked `estimated` in
`mechanics.json`. Padding itself is proven; its width is not.

### `[time]`, `[date]`, `[day_of_week]`, `[now_year]`

`sub_140081f30` (`0x140081f30`) registers these four and fills them from
`GetLocalTime` at conversion time, so they mean **now**, not the recording date.

- `[time]`: `GetTimeFormatW` with the literal format `hh':'mm':'ss tt`. The
  quotes make the colons literal; `tt` is the locale AM/PM designator. Rendered
  as `02:05:09 PM`.
- `[date]`: `GetDateFormatW(LOCALE_USER_DEFAULT, 0, …)` — **no `DATE_*` flags**,
  which makes it the user's short-date pattern. Rendering the OS locale needs
  platform calls Rust's standard formatting does not expose, so the rebuild uses
  `05/17/2024` and marks the exact pattern estimated.
- `[day_of_week]`: `wDayOfWeek`, 0 = Sunday.
- `[now_year]`: `wYear`.

### Invalid-character replacement — still no literal

`0x14004e100` reads only two config keys, `FileNameChrReplace` and
`FileNameANSIFilenameOnly`; all 24 `FileName*` strings confirm no third key
exists. The default set at `0x140128e60` is
`'>»<«?¿:;\-/-*-|-` — note the repeated `-`, because in that literal `-` is
the pair separator and `*` is a delete marker, which is why hyphens must not be
scrubbed. The character-level worker `0x140088dc0` performs the substitution in
code, and no stored pointer to the set (`60 8E 12 40 01 00 00 00`) exists in the
file, so which literal replaces `:` or `?` is not established. The rebuild keeps
`_` and marks it estimated.
