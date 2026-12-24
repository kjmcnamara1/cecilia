# Lyrics

How lyrics are written, aligned to notes, rendered, edited, and imported/exported in cecilia. See
[Key bindings](keymap.md) for the broader editor shortcuts.

1. [Overview](#1-overview)
2. [Lyrics syntax](#2-lyrics-syntax)
3. [How syllables align to notes](#3-how-syllables-align-to-notes)
4. [Rendering](#4-rendering)
5. [The LYRICS tab of the properties pane](#5-the-lyrics-tab-of-the-properties-pane)
6. [Commands](#6-commands)
7. [Configuration](#7-configuration)
8. [Limitations](#8-limitations)

## 1. Overview

### One text source per track

On a modern track, lyrics live in a single text block written in the syntax described in
[section 2](#2-lyrics-syntax). Whenever you edit the score or the lyrics text, cecilia automatically
re-aligns the text onto the track's notes in sung order ([section 3](#3-how-syllables-align-to-notes)).

Each beat then holds one syllable per *verse row* (lines stacked under the staff), with hyphenated
syllables keeping a trailing `-` (like `mor-`). Because those per-beat syllables are derived from
the track's text, any direct change to them (such as pasting bars that carry lyrics) is overwritten
by the track's text on the next layout pass.

Only voice 1 carries lyrics; syllables on other voices are cleared during layout.

### Modern tracks vs. chant tracks

- **Modern tracks** (guitar, voice, piano, etc.) store plain lyrics text in the syntax below.
- **Chant tracks** (`.gabc` or created via `:modern-to-chant`) use their GABC body as their lyrics.
  The properties pane displays and edits the GABC body directly (headers like `name:` stay on the
  SCORE tab), re-parsing and re-transcribing the chant as you type. On a chant track,
  `:lyrics TEXT` sets the current syllable's text; `:lyrics-clear` and `:lyrics-attach` apply to
  modern tracks only.

Converting a chant to a modern score (`:chant-to-modern`) converts its syllables into modern lyrics
text (for example, `Al(fg)le(h)` becomes `Al- _ le`, skipping the second note of "Al"). See
[Chant](CHANT.md).

### File format support

| Format | Reading | Writing |
| --- | --- | --- |
| `.ccc` / `.ccm` (and legacy `.cc`) | Loads the saved lyrics text and re-lays it out. Legacy files without a lyrics text generate one from their per-beat syllables. | Preserves the exact lyrics text and per-beat syllables. |
| Guitar Pro 3–5 (`.gp3`, `.gp4`, `.gp5`) | Translates the lyric track's up to five lines into cecilia's syntax, keeping line breaks, converting `[comments]` to `[labels]`, empty beats to `_`, and adding anchors where bar order differs from sung order. | GP5 translates the text back into Guitar Pro's lyric lines (one per verse row, up to five; lyrics on other tracks are omitted). |
| Guitar Pro 6–8 (`.gpx`, `.gp`) | Builds lyrics text from the per-beat syllables (one line per verse row). | Writes per-beat syllables per verse row; dash and skip words produce empty beats. |
| MusicXML (`.musicxml`, `.mxl`) | Builds lyrics text from `<lyric number="n">` elements (`begin` / `middle` get trailing hyphens). | Writes `<lyric number>` per note and verse row (`begin` for hyphenated syllables, `single` otherwise). |
| MIDI | Not supported. | Not supported. |
| GABC | Opens as a chant track whose lyrics are the GABC body. | Exports the chant track (`cecilia convert song.gp5 song.gabc` or `:modern-to-chant` converts a modern track's first verse row). |
| PDF, SVG, PNG | — | Rendered as shown in the GUI ([section 4](#4-rendering)). |

**Guitar Pro 3–5 export notes:**

- Each verse row becomes one Guitar Pro lyric line (starting at the bar of its first syllable). Rows
  beyond the fifth are dropped with a warning on `:w`.
- Line breaks, words, hyphens, and `+` joiners are preserved.
- A skip word of *n* underscores (`__`) becomes *n* empty beats. A dash word of *n* dashes (`--`)
  keeps the hyphen on the preceding syllable and leaves *n* empty beats (Guitar Pro cannot span a
  dash across beats, so the dash itself is lost). Forward anchors leave empty beats to match.
- Labels become `[comments]`; markup tags and `*` are stripped (text inside tags is kept).

**What only `.ccc` / `.ccm` preserve:** labels (beyond GP3–5 comments), markup styles (`<i>`,
`<b>`, etc.), and the `*` flex/asterisk mark (✻) have no equivalent in Guitar Pro, MusicXML, or
MIDI.

## 2. Lyrics syntax

Lyrics are parsed word by word. Spaces and line breaks only separate words; a line break does not
start a new bar or verse (though line breaks are preserved in the text and in GP3–5 exports). Each
syllable maps to one beat.

### Quick reference

| Syntax | Beats | Meaning |
| --- | --- | --- |
| `someone` | 1 | Single syllable |
| `some one` | 2 | Two words |
| `some_one` | 2 | Underscore inside a word separates words like a space |
| `some-one` | 2 | Two hyphenated syllables (the hyphen takes no beat) |
| `some--one` | 2 | Same: hyphens inside a word only join syllables |
| `some- one`, `some -one` | 2 | Trailing or leading hyphen joins adjacent words |
| `some - one` | 3 | Standalone dash spans one beat under the hyphen (`some`, dash, `one`) |
| `some -- one` | 4 | Standalone dashes span *n* beats (`some`, two beats under dash, `one`) |
| `some _ one` | 3 | Standalone underscore skips one beat (nothing drawn) |
| `some __ one` | 4 | Standalone underscores skip *n* beats |
| `a+b` | 1 | `+` joins words onto one beat, displayed as `a b` |
| `*` | 0 | Standalone `*` draws a red ✻ after the previous syllable |
| `[1.]` | 0 | Label printed before the next syllable (verse numbers, "Refrain") |
| `(5:3.5)` | 0 | Anchor: following syllables start at bar 5, beat 3.5 (`bar:beat.fraction`) |
| `<i>si</i>-lence` | 2 | Markup tags style enclosed text (see below) |

### Rules and edge cases

- **Hyphens:** a hyphenated syllable keeps a trailing `-` and draws a hyphen to the next syllable.
  A leading hyphen or standalone dash word connects back to the nearest preceding syllable,
  skipping over labels and `*` (but not skips or anchors).
- **Underscores:** a word made purely of `_` skips beats; an `_` inside a word acts as a space.
- **Asterisk (`*`):** only a standalone `*` draws ✻. It attaches after the previous syllable—or
  before the next syllable if it appears at the start of the text, after a skip/dash word, or past
  the last note. `**` and `a*` are plain text.
- **Labels (`[…]`):** take no beat and appear before the next syllable; consecutive labels join
  with a space. A label splits any word it touches (`Ky[x]rie` becomes `Ky`, label `x`, `rie`).
- **Anchors (`(bar:beat)` or `(bar:beat.fraction)`):** 1-based positions matching the status line
  (see [Positions](#positions)). Syllables after an anchor start at the first note at or after that
  position on the first pass through that bar (a beat past the bar's end advances to the next sung
  bar). Jumping **backward** to an already-sung beat starts the next verse row; jumping forward
  leaves intermediate beats empty. An anchor past the end of the score places following syllables
  past the last note. Non-position parentheses like `(sigh)` or `(0:1)` stay plain text. GABC
  parenthetical notes like `Ky(f)ri(g)e` are not used in modern lyrics.
- **Unclosed delimiters:** an unclosed `[` or unknown/unclosed tag is rendered literally as text.

### Markup tags

Modern lyrics support GABC-style inline tags:

| Tag | Style |
| --- | --- |
| `<i>…</i>` | Italic |
| `<b>…</b>` | Bold |
| `<ul>…</ul>` | Underlined (continues under hyphens between consecutive underlined syllables) |
| `<sc>…</sc>` | Small capitals |
| `<c>…</c>` | Red (rubric color) |

- Tags take no beat, can span multiple syllables or lines, and can nest (`<b><i>A</i>men</b>`). A
  tag styles a syllable if it covers any of its letters (`<i>si</i>-lence` styles only `si-`).
- Unknown, unclosed, or chant-only GABC tags (`<v>`, `<alt>`, `<e>`, `<nlba>`, `<pr>`, `<clear>`)
  render literally as text.
- `<sp>…</sp>` inserts special characters: `<sp>V/</sp>` (℣), `<sp>R/</sp>` (℟), `<sp>A/</sp>`
  (Ⱥ), `<sp>'ae</sp>` (ǽ), `<sp>'oe</sp>` (œ́), `<sp>ae</sp>` (æ), `<sp>oe</sp>` (œ), `<sp>+</sp>`
  (†), `<sp>*</sp>` (✱).
- Bold takes precedence if both bold and italic are active. The terminal UI strips tags and styles.

### Examples

On a 4/4 bar of four quarter notes:

| Input | Beat 1 | Beat 2 | Beat 3 | Beat 4 |
| --- | --- | --- | --- | --- |
| `someone` | someone | | | |
| `some one` / `some_one` | some | one | | |
| `some-one` (`some--one`, `some- one`, `some -one`) | some- | one | | |
| `some - one` | some- | *(dash)* | one | |
| `some -- one` | some- | *(dash)* | *(dash)* | one |
| `some _ one` | some | | one | |
| `some __ one` | some | | | one |

*(dash)* beats hold no text; cecilia centers a single hyphen between `some` and `one`.

A two-verse hymn:

```text
(1:1) [1.] Let all mor-tal flesh keep _ si-lence,
And with fear and trem-bling _ stand;

[2.] Rank on rank the host of _ hea-ven
Spreads its van-guard on the _ way,
```

On five 4/4 bars where bar 1 starts with a quarter rest (followed by three quarters), bars 2–4
have four quarters, bar 5 has two half notes, and bars 1–5 repeat once:

| Beat | 1:1 | 1:2 | 1:3 | 1:4 | 2:1 | 2:2 | 2:3 | 2:4 | 3:1 | 3:2 | 3:3 | 3:4 | 4:1 | 4:2 | 4:3 | 4:4 | 5:1 | 5:2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Row 1 | rest | 1. Let | all | mor- | tal | flesh | keep | | si- | lence, | And | with | fear | and | trem- | bling | | stand; |
| Row 2 | rest | 2. Rank | on | rank | the | host | of | | hea- | ven | Spreads | its | van- | guard | on | the | | way, |

Because `1:1` is a rest, `1. Let` lands on the first note (`1:2`), with `Let` centered on the note
and `1.` to its left. Verse 2 flows automatically onto row 2 on the second pass of the repeat.
Without a repeat, prefix verse 2 with `(1:1)` so the backward anchor stacks it onto row 2.

More examples on the same bars (first pass):

| Input | Placement |
| --- | --- |
| `Ky-ri-e * e-le-i-son` | `Ky-` 1:2, `ri-` 1:3, `e` 1:4 (followed by ✻), `e-` 2:1, `le-` 2:2, `i-` 2:3, `son` 2:4 |
| `<i>A</i>-men` | *A*- 1:2 (italic), `men` 1:3 |
| `la (3:2) lo` | `la` 1:2, `lo` 3:2 (beats between stay empty) |
| `la (3:2.5) lo` | `lo` on the second eighth of beat 2 in bar 3 |
| `la lo (1:1) li` | `la` 1:2, `lo` 1:3, `li` 1:2 on row 2 (backward anchor) |

## 3. How syllables align to notes

### Eligible beats

Every voice-1 beat that has a note receives a syllable, including tied notes and dead notes (matching
Guitar Pro). Rests and empty beats are skipped. Without a leading anchor, lyrics begin on the first
note of the track, including pickup bars.

### Sung order

Syllables follow the playback order of the score:

- **Repeats:** repeated sections receive a fresh pass of syllables on each repeat.
- **Alternate endings:** ending 1 is sung on pass 1, ending 2 on pass 2, and so on.
- **D.C. and D.S. jumps** (`D.C.`, `D.C. al Fine`, `al Coda`, `al Double Coda`, `D.S.`, `D.S.S.`):
  after the jump bar completes its passes, lyrics jump back once. After the jump, inner repeats are
  skipped and only the final alternate ending is used. *al Fine* stops at `Fine`; *al Coda* jumps
  from `To Coda` to `Coda`. Jumps missing their target are ignored.
- **Unreachable bars** (such as an orphaned alternate ending) are appended at the end in bar order
  so their lyrics are not lost.

Note that audio playback follows repeats and endings, but does not yet follow D.C./D.S. jumps.

### Verse rows

A syllable's verse row is determined by how many times its bar has been sung (pass 1 on row 1,
pass 2 on row 2, etc.), incremented by one for each backward anchor encountered earlier in the
text.

### Live reflow on score edits

Because lyrics re-align after every score edit:

- Deleting a note or turning it into a rest shifts subsequent syllables forward onto later notes.
- Adding notes pulls subsequent syllables back onto them.
- Syllables beyond the final note remain saved in the text (with a status notice) and reappear as
  soon as you add more notes.
- Anchors stay fixed to their `bar:beat` coordinates.

Every text edit and every score edit with its reflowed lyrics is a single undo step.

## 4. Rendering

### GUI, PDF, SVG, and PNG

- By default, a track's lyrics sit beneath its top staff (below dynamics and hairpins), one line
  per verse row. Use `:lyrics-attach` to place them above or below another staff instead.
- Syllables are centered under their notes in the text font (Source Sans 3).
- A single hyphen is centered between hyphenated syllables when space permits, or placed right
  after the syllable at the end of a system. Dash words (`some -- one`) draw one centered hyphen
  rather than an extender line.
- Labels sit just before their syllable without shifting the syllable off-center.
- Inline tags render in italic, bold, underline, small caps, or red; `*` draws a six-pointed ✻
  after its syllable (or a plain `*` if placed before a syllable).
- Lyrics attached from another track align by beat position in the bar and nudge apart to avoid
  collisions.

### Terminal UI

- Tab view displays up to five verse rows under the tab in `theme.lyrics`, widening columns to fit.
- Labels, styles, ✻, and cross-staff attached lyrics are not shown in the terminal tab view.
- Chant tracks show syllables with hyphens and extenders under the neumes.

## 5. The LYRICS tab of the properties pane

Press `<leader>p` to toggle the properties pane, `<leader>P` to focus it, and `3` (or `H`/`L`, or
`:properties-tab lyrics`) to switch to the **LYRICS** tab. The tab contains a single borderless
text editor for the current track:

- **Modern tracks:** edits the lyrics text directly, reflowing the score on every keystroke.
- **Chant tracks:** edits the GABC body directly, re-parsing on every keystroke. While the GABC is
  temporarily incomplete (for example, an unclosed `(`), the engraved chant stays at the last valid
  state while your text is kept intact. Re-entering the tab formats the GABC cleanly.

### Syntax highlighting

| Element | Modern track | Chant track |
| --- | --- | --- |
| Words | `lyrics_text` | `lyrics_text` |
| `[labels]` | `lyrics_label` (bold) | `lyrics_label` (bold) |
| `(bar:beat)` anchors | `lyrics_anchor` (red) | — |
| GABC clefs / divisions / notes | — | `lyrics_clef` / `lyrics_division` / `lyrics_note` |
| GABC shape / attachment / space modifiers | — | `lyrics_shape` / `lyrics_attach` / `lyrics_space` |
| GABC group parentheses | — | `lyrics_text_dim` |
| Markup tags (`<b>`, `</i>`, …) | `lyrics_markup` (green) | `lyrics_markup` (green) |

The caret and selection use `mode_normal`. In the GUI, the font is controlled by `ui.lyrics_font`
and `ui.lyrics_font_size`. Text wraps at spaces to fit the pane.

### Entering and leaving the editor

Focusing the LYRICS tab (via `<leader>P`, `G`, or clicking inside the text) places a block caret
in the text area in Vim-style **Normal mode** (status line shows `NORMAL`). While the text area has
focus, it captures all keys—press `<Esc>` to leave the text area and return to the score.

### Normal mode

| Keys | Action |
| --- | --- |
| `h` `l` `<Left>` `<Right>` | Character left / right |
| `j` `k` `<Down>` `<Up>` | Visual line down / up (respecting wrap) |
| `w` `b` `e`, `W` `B` `E`, `<C-Left>` `<C-Right>` | Word motions (`W` `B` `E` delimit on spaces only) |
| `0` `^` `$` `<Home>` `<End>` | Start of line, first non-space, end of line |
| `gg` / `G` | First line / last line |
| `d` `c` `y` + motion | Delete, change, or yank over a motion (`dw`, `cw`, `d$`, `dj`, `dG`, …) |
| `dd` `cc` `yy`, `D` `C` `S` `Y`, `x` `X` `s` | Line and character operators |
| `d` `c` `y` + `i`/`a` + text object | Supports `w`, `W`, `p`, `(` / `b`, `[`, `{` / `B`, `<`, `"`, `'`, `` ` `` (e.g. `diw`, `dap`, `ci"`) |
| `r` + char, `~` | Replace character, toggle case |
| `i` `a` `I` `A` `o` `O`, `<CR>` | Enter Insert mode (`<CR>` acts like `i`) |
| `v` / `V` | Character-wise / line-wise Visual mode |
| `u` / `<C-r>` | Undo / redo (uses the score's undo history) |
| `/`, `n` `N` | Incremental search; next / previous match |
| `p` `P` | Paste after / before caret |
| `<C-a>` `<C-c>` `<C-x>` `<C-v>` | Select all, copy, cut, paste (system clipboard) |
| `H` `L` | Previous / next properties tab |
| `:` or bound Ctrl/Alt shortcuts | Open command line or run global shortcuts (e.g. `<C-s>`) |
| Focus keys (`<C-h>`, `<C-j>`, …) | Move focus to another pane (restores caret when you return) |
| `<Esc>` | Cancel pending operator/selection, or exit back to the score |

Deleted and changed text is copied to the yank buffer. Numeric counts are not supported in the
lyrics editor.

### Visual mode

`v` selects characters and `V` selects whole lines. All motions and text objects extend the
selection; `o` jumps to the other end; `v` / `V` toggle kind or exit.

| Keys | Action |
| --- | --- |
| `d` `x` `<Del>` `<BS>`, `c` `s` | Delete or change selection |
| `D` `X`, `C` `S` `R` | Delete or change whole lines |
| `y` `<C-c>`, `Y` | Copy selection / whole lines |
| `p` `P`, `<C-v>` | Replace selection from clipboard |
| `~` `u` `U` | Toggle case, lowercase, uppercase |
| `<Esc>` | Exit Visual mode |

### Insert mode

| Keys | Action |
| --- | --- |
| Characters, `<CR>` | Insert text / newline |
| `<BS>` `<Del>` | Delete character before / at caret (or delete selection) |
| `<C-BS>` / `<C-Del>` | Delete to start / end of word |
| `<C-Left>` `<C-Right>` | Jump word left / right |
| `<Left>` `<Right>` `<Up>` `<Down>` `<Home>` `<End>` | Move caret (by wrapped lines vertically) |
| `<C-u>` | Clear all text |
| `<C-a>` `<C-c>` `<C-x>` `<C-v>` | Select all, copy, cut, paste |
| `<Esc>` | Return to Normal mode |

Typing `(` automatically inserts a matching `)` with the caret between them (unless immediately
before a letter), typing `)` steps over an existing closing parenthesis, and `<BS>` inside an empty
`()` deletes both. An entire Insert session (`i` to `<Esc>`) is one undo step.

### Mouse and search

- **Mouse:** click to enter Normal mode at the pointer, drag to select, double-click to enter
  Insert mode (from Normal) or select a word (in Insert), and scroll with the wheel.
- **Search:** press `/` in Normal mode to search incrementally (smart-case: case-insensitive unless
  uppercase is typed). `<CR>` confirms and stores the pattern for `n` / `N` (wrapping around);
  `<Esc>` restores the starting position; `<C-u>` clears the query.
- **Clearing:** run `:properties-clear` (or `:lyrics-clear`), or press `<C-a>` then `d` in Normal
  mode (`<C-u>` in Insert mode).

## 6. Commands

| Command | Action |
| --- | --- |
| `:lyrics TEXT` | Insert `(bar:beat) TEXT` at the cursor's beat in voice 1 (`\n` inserts a newline). If existing lyrics already extend past the cursor, the backward anchor starts a new verse row; otherwise it continues the current row. Reports placed syllables and any overflow past the last note. On a chant track, replaces the current syllable's text with `TEXT`. |
| `:lyrics-clear` | Remove all lyrics from the current modern track. |
| `:lyrics-clear N` | Remove verse row `N` (including its labels, ✻, dashes, and skips) and shift later rows up. Modern tracks only. |
| `:lyrics-attach above\|below [TRACK]` | Display lyrics from `TRACK` (defaults to the current track) above or below the current staff, aligned by bar position. Once any staff has attached lyrics, only attached staves render lyrics. |
| `:lyrics-attach none` | Remove attached lyrics from the current staff. |
| `:properties-tab lyrics` | Switch the properties pane to the LYRICS tab (`3` inside the pane). |
| `:properties-clear` | Clear all lyrics when the LYRICS tab is selected. |
| `:modern-to-chant` | Convert the current track (with verse 1 syllables) into a chant score in a new buffer. |
| `:chant-to-modern` | Convert a chant score into a modern score in a new buffer, keeping syllables as lyrics text. |

Example: running `:lyrics Let all mor-tal flesh` at bar 1, beat 1 writes
`(1:1) Let all mor-tal flesh`; `:lyrics Hel-lo\nworld` writes two lines.

## 7. Configuration

### Theme colors

All built-in themes set sensible defaults under `[theme]` (or in custom theme files):

| Key | Element |
| --- | --- |
| `lyrics_text` | Words in the lyrics editor |
| `lyrics_text_dim` | GABC group parentheses (chant) |
| `lyrics_gabc` | Other characters inside a GABC group |
| `lyrics_label` | `[labels]` (bold) |
| `lyrics_anchor` | `(bar:beat)` anchors |
| `lyrics_clef`, `lyrics_division`, `lyrics_note`, `lyrics_shape`, `lyrics_attach`, `lyrics_space`, `lyrics_markup` | GABC tokens and inline markup tags |
| `lyrics` | Lyrics rendered in the terminal score views |

Engraved lyrics on the page use `theme.ink`.

### GUI editor font (`[ui]`)

| Option | Default | Description |
| --- | --- | --- |
| `lyrics_font` | `"Source Sans 3"` | Font family for the lyrics editor. Matches `.ttf` / `.otf` files in system font directories (`$XDG_DATA_HOME/fonts`, `~/.local/share/fonts`, `~/.fonts`, `/usr/share/fonts`, `/usr/local/share/fonts`, and standard macOS/Windows font folders). Missing glyphs or unknown families fall back to the built-in text font. |
| `lyrics_font_size` | `12.0` | Font size in points (4–96, at 96 DPI). |

```toml
[ui]
lyrics_font = "Source Sans 3"
lyrics_font_size = 12.0

[theme]
preset = "nord"
lyrics_text = "#e5e9f0"
lyrics_text_dim = "#7b88a1"
lyrics_gabc = "#eceff4"
lyrics_label = "#81a1c1"
lyrics_anchor = "#bf616a"
```

## 8. Limitations

- Terminal score views do not render labels, markup styles, ✻, or cross-staff attached lyrics.
- For Guitar Pro 6–8 files, cecilia reads per-beat syllables and ignores legacy GP3–5 track-level
  lyric lines if present.
- Labels, inline styles, and ✻ are preserved only in `.ccc` / `.ccm` (GP3–5 keeps labels as
  comments and drops spanning dashes).
- Audio playback does not yet follow D.C. / D.S. jumps, though lyrics alignment does.

## Positions

Score positions throughout cecilia use `bar:beat.fraction`, both 1-based, where the beat unit comes
from the time signature (quarters in 4/4, eighths in 6/8). For example, the upbeat of beat 3 in
bar 5 is `5:3.5`, and an overfull 4/4 bar's sixth quarter is `2:6.0`. The status line, marks,
`:5:3.5`, `:lyrics`, and lyric anchors all use this format (anchors may omit `.0`, as in `(2:6)`).
