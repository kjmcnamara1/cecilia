# Gregorian chant

cecilia edits Gregorian chant directly in square notation and reads and writes standard `.gabc`
files (GregoBase / Gregorio). It can also convert between modern scores and chant.

## 1. Chant scores vs. modern scores

Every score in cecilia is either a **modern score** or a **chant score**, never a mix of both:

| | Modern score | Chant score |
| --- | --- | --- |
| Tracks | Any number of staff/tab tracks | One chant track |
| Source of truth | Measures and beats | The chant itself (syllables, neumes, clefs) |
| File formats | All supported formats | `.gabc`, `.ccc`, `.ccm` |

Open an existing `.gabc` file directly, or create a blank one with `:new chant`. The status line
shows a `MODERN` or `CHANT` chip, the tab shows a chant icon, and the pane title includes
`— chant`. Command completion, help, the editing palette, and the properties pane automatically
switch to chant tools, and `[keymap.normal-chant]` becomes active.

To move between the two kinds, use the conversion commands—each opens a new buffer and leaves the
original untouched:

- `:chant-to-modern` opens `[modern] <name>` with the chant transcribed into a pitched staff track,
  syllables preserved as lyrics, and audio sync carried over (this is also what
  `cecilia convert in.gabc out.gp5` produces).
- `:modern-to-chant` opens `[chant] <name>` from the current track's melody (see
  [Converting modern notation to chant](#6-converting-modern-notation-to-chant)).

To write an organ accompaniment for a chant, run `:chant-to-modern`, adjust the bars as needed,
and add a track with `:track-add piano`.

## 2. Pitch model and clefs

Chant notes are stored as staff positions matching GABC letters:

- `a` (position 0) sits below the bottom line.
- `d`, `f`, `h`, and `j` (positions 3, 5, 7, 9) are the four staff lines.
- Positions run up to `m` (12) and `n` (13).
- Uppercase letters represent the same positions drawn as a punctum inclinatum (diamond).

A clef (`c1`–`c4` for a do clef, `f1`–`f4` for a fa clef, or `cb1`–`cb4` / `fb1`–`fb4` with a flat)
fixes which staff position is **do** (C5, MIDI 72; on a fa clef, the clef line is F4). The scale is
the white-key diatonic scale, and B♭ (with its natural) is the only standard alteration. A flat
clef (`cb3`, for example) flattens every *ti* unless cancelled by a natural.

Alterations (`x` flat, `#` sharp, `y` natural) apply to that staff position until the end of the
word or the next division, matching GABC rules.

## 3. Editing chant

A chant track's internal measure layout is regenerated from the chant after every edit, so you edit
the chant directly—either on the staff or as GABC text in the **LYRICS** tab of the properties
pane.

### Cells and cursor movement

The cursor moves over **cells**: a note, an empty beat `()` ready for input, or a standalone
division `(:)`. Empty beats and standalone divisions carry no note duration during playback.

- `h` / `l` move to the previous or next cell (`w`, `e`, `b` jump between notes on the same staff
  position).
- `j` / `k` move the cursor down or up by staff position.
- `i`, `a`, `I`, `A` insert an empty beat and enter Insert mode; `o` / `O` open a new phrase
  (an empty beat closed by a division).
- In Insert mode, `<CR>` or `<Space>` places a punctum at the cursor's staff position and creates a
  following empty beat. Pressing `<Esc>` cleans up trailing empty beats you left unused.
- `R` enters Replace mode, moving existing notes to the cursor line without inserting empty beats.
- `<C-a>` / `<C-x>` shift a note up or down by one staff position (not by semitone); use
  `:accidental flat` (or `tb` / `x`) to add or remove a flat.
- `x`, `<BS>`, `<Del>`, and Visual `d` delete cells.

### Shapes, signs, divisions, and lyrics

- **Shapes and signs:** in Normal mode, `t`-prefix bindings (`tp`, `ti`, `tv`, `tq`, `tm`, `te`,
  `tt`, `tb`, `tn`, `td;`, `tc3`, etc.) set note heads, moras, episemata, ictus, accidentals,
  divisions, and clefs. In Insert mode, GABC modifier letters (`v`, `s`, `o`, `q`, `w`, `~`, `.`,
  `_`, `'`, `-`, `G`, `V`, `O`, `<`, `>`, `r`, `+`, `x`, `y`, `#`) work directly.
- **Divisions:** `,` (minima), `;` (minor), `:` (maior), and `::` (finalis). Typing a division on a
  note places it inside that syllable's group; typing it on an empty beat creates a standalone
  division cell.
- **Lyrics:** press `<A-i>` (`:lyric-mode`) to type the current syllable's text (`<Tab>` /
  `<S-Tab>` step between syllables), or press `<leader>g` to jump straight to the cursor note inside
  the GABC text area in the properties pane. Edits made in the GABC text preserve note IDs and
  audio sync points for untouched notes.

Modern-only operations (note durations, tuplets, rests, ties, guitar effects, dynamics, beams,
stems, bar insertion, and `:reflow`) are refused with `"not in chant"`. See the
[Chant section of Key bindings](keymap.md#chant) for the complete key table.

## 4. Playback and transcription

To support playback, audio sync, and export to modern formats, cecilia continuously transcribes the
chant into free-time phrases:

- **Rhythm (`:interpretation`):**
  - `equalist` (default): every note is an eighth note; a mora (`.`) makes it a quarter note.
  - `solesmes`: same as equalist, plus notes with an episema or immediately preceding a quilisma
    (without a mora) are lengthened to a dotted eighth.
- **Repeated heads:** strophae (`s`, `ss`, `sss`) and bivirgae/trivirgae (`vv`, `vvv`) play for
  their full number of pulses on the same pitch.
- **Repeated pitches:** a repeated pitch on a new syllable or stropha pulse is articulated (held for
  three quarters of its value), whereas adjacent identical pitches within a single syllable's neume
  (`gg`) are tied.
- **Phrases and breaths:** each division (other than a virgula) ends a phrase and adds a pause:
  ¼ punctum for a minima (`,`), ½ for a minor (`;`), 1 for a maior (`:`), and 2 for a finalis
  (`::`).

## 5. Audio sync

Chant sync points attach to individual notes (saved in `.ccc` and `.ccm` files), so editing the
chant does not drift existing sync points.

- Press `S` (or run `:sync`) to enter Sync mode and open the waveform pane.
- Press `<Space>` to play/pause and `<CR>` on each syllable (or each note with `:sync-unit note`)
  to place a sync point at the playhead. Points snap to the strongest nearby audio onset within
  `ui.sync_snap` ms (70 ms by default; set to `0` to disable).
- Press `u` to undo a tap, `x` to remove a point, and `[` `]` / `{` `}` to nudge by ±10 ms or
  ±50 ms.
- Run `:sync-detect` to track sung pitches in the recording and align the chant automatically, then
  adjust any points by hand.

Positions in a chant are written as `bar:syllable.note` (for example `:3:4.2`): a bar begins after
each division (`3:0` is the division itself), syllables count from `1`, and notes within a syllable
count from `.1`. In Sync mode, the waveform shows a fixed time ruler along the bottom and a
stretched score ruler along the top (configured via `ui.waveform_time_ticks`,
`ui.waveform_beat_ticks`, `ui.waveform_time_labels`, and `ui.waveform_beat_labels`).

## 6. Converting modern notation to chant

`:modern-to-chant` and `cecilia convert song.gp5 song.gabc` convert a single modern track into
square notation:

1. **Monophonic reduction:** reads voice 1 only. When a beat contains a chord, `ui.chant_chords`
   chooses `top` (highest note, default), `bottom`, or `error` (abort with the chord's bar and
   beat). Tied beats extend the previous note; rests become `,` or `:` divisions; double barlines
   become `:`; the end gets `::`.
2. **Syllables:** if the track has lyrics, each lyric syllable starts a chant syllable. Otherwise,
   notes are grouped by quarter-note beat.
3. **Transposition and clef fitting:** the melody is transposed into the diatonic scale (preferring
   minimal shift and B♭ over other accidentals) and fitted to a four-line clef (`c4`, `c3`, `f3`,
   `c2`, `f4`, or `c1`) so notes stay comfortably on the staff. Any remaining chromatic notes are
   rounded down to the nearest scale degree. The status message reports the transposition, rounded
   notes, and reduced chords.
4. **Signs and neumes:** notes at least 1.75× longer than the median note receive a mora (`.`).
   Accidentals are emitted following GABC's per-word / per-division scope. Three or more falling
   plain notes form a climacus; remaining runs are grouped into standard Gregorian neumes (pes,
   clivis, torculus, porrectus, scandicus, salicus, ancus, etc.) following Gregorio's rules,
   breaking on repeated pitches, intervals wider than five staff steps, or liquescent notes.

**What is lost:** exact rhythmic values (only moras survive), rests (converted to divisions),
chords, original concert pitch (if transposed or rounded), secondary voices, dynamics, and tab
fingerings. Drum tracks cannot be converted.

## 7. Settings and commands

| Setting / command | Description |
| --- | --- |
| `ui.chant_chords` | Which note of a chord `:modern-to-chant` and GABC export keep: `top` (default), `bottom`, or `error`. |
| `ui.chant_text_font` | Font for chant lyrics (`noto-serif` or `source-sans`). |
| `:clef c1`–`c4`, `f1`–`f4`, `cb3` | Set the chant clef (also editable in the properties pane). |
| `:interpretation equalist\|solesmes` | Set the rhythm interpretation for playback and transcription. |
| `:modern-to-chant` / `:chant-to-modern` | Convert between modern and chant scores in a new buffer. |
| `:gabc [TEXT]` | Show or replace the current syllable as GABC. |
| `:sync`, `:sync-tap`, `:sync-unit syllable\|note`, `:sync-undo`, `:sync-here`, `:sync-nudge MS`, `:sync-detect` | Sync a chant score with an audio recording. |
| `:chant-shape`, `:chant-division`, `:chant-clef`, `:chant-mora`, `:chant-episema`, `:chant-ictus`, `:chant-alter`, `:chant-liquescence`, `:chant-symbol`, `:chant-markup`, `:chant-mod`, `:chant-bar`, `:chant-sep`, `:chant-linebreak`, `:chant-custos`, `:chant-append`, `:chant-break`, `:chant-syllable`, `:chant-join`, `:chant-split` | Chant editing commands (bound in `[keymap.normal-chant]` and the editing palette). |
| `:score-kind` | Show whether the score is modern or chant and how to convert it. |
