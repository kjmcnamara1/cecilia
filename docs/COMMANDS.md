# Commands

Every action in cecilia is a command shared by the `:` command line, keymaps (`[keymap.<mode>]` in
`config.toml`, see [Key bindings](keymap.md)), the toolbar, and `:source`.

Conventions:

- Run `:name ARG` on the command line, or bind `"name ARG"` in a keymap (a leading `:` is optional).
- `[ARG]` is optional, `a|b` denotes a choice, and `N` is a number. Omitting `on|off` toggles.
- *Aliases* appear after the primary name, separated by commas.
- A trailing `!` forces the action (discards unsaved changes, overwrites files, or skips
  confirmation).
- **Scope:** unmarked commands work on all scores. *(modern)* commands only apply to modern scores,
  and *(chant)* commands only apply to chant scores; tab completion filters accordingly.
- A bare number (`:12`) jumps to bar 12, and `:5:3.5` jumps to bar 5, beat 3.5.
- Many commands accept a count in Normal mode (e.g. `3` before a key) and operate on the Visual
  selection when active.

## Files, buffers, and quitting

| Command | Description |
| --- | --- |
| `new [modern\|chant]`, `enew` | Create a new empty score (modern by default). |
| `open [FILE]` | Open a file, or launch the system file picker when no path is given. |
| `open-dialog` | Open the system file picker. |
| `write [FILE]`, `w`, `write! FILE`, `w! FILE` | Save the buffer, or save as `FILE` (format inferred from extension; switches the buffer to that path). Overwriting another existing file requires `!`. |
| `save-as [FILE]`, `saveas`, `save-as! FILE`, `saveas! FILE` | Save to a new path (or open the save dialog if omitted) and switch the buffer to it. Overwriting an existing file requires `!`. |
| `wall`, `wa` | Save all modified buffers. |
| `write-quit`, `wq`, `x`, `wqall`, `wqa`, `xall`, `xa` | Save all modified buffers and quit. |
| `quit`, `q`, `quitall`, `qa` | Quit (refuses if any buffer has unsaved changes). |
| `quit!`, `q!`, `quitall!`, `qa!` | Quit and discard unsaved changes. |
| `recover [SWAP]`, `recover!` | Restore a buffer from its swap file (`!` overrides an active lock). On an unnamed buffer, opens the newest swap file from a crashed unnamed session. |
| `swap-discard` | Delete the current buffer's swap file. |
| `buffer N`, `b N` | Switch to buffer tab `N`. |
| `buffer-next`, `bnext`, `bn` / `buffer-prev`, `bprevious`, `bprev`, `bp` | Switch to the next / previous buffer tab. |
| `buffer-alternate`, `balternate`, `balt` | Switch back to the buffer previously shown in this pane. |
| `buffer-close [N]`, `bdelete`, `bd` | Close buffer tab `N` (defaults to the focused buffer). |
| `buffer-close! [N]`, `bdelete!`, `bd!` | Close the buffer tab, discarding unsaved changes. |
| `buffer-move N\|+N\|-N`, `tab-move` | Move the current buffer tab to position `N` or by offset `±N`. |
| `buffer-move-next` / `buffer-move-prev` | Move the current buffer tab one position right / left. |
| `source`, `so` | Reload `config.toml`. |

## Views, panes, and layout

| Command | Description |
| --- | --- |
| `view N` | Switch to view `N`. |
| `view-next` / `view-prev` | Switch to the next / previous view. |
| `view-new [FILE]` | Create a new view, optionally opening `FILE`. |
| `view-close`, `view-close!` | Close the current view (`!` discards changes in buffers only open here). |
| `view-rename [NAME]` | Rename the current view (omit `NAME` to reset to its number). |
| `split`, `sp` / `vsplit`, `vs` | Split the pane horizontally (stacked) / vertically (side by side). |
| `pane-close`, `close`, `clo` | Close the focused pane. |
| `focus-left`, `focus-down`, `focus-up`, `focus-right` | Focus the neighboring pane in that direction. |
| `focus-next` / `focus-prev` | Focus the next / previous pane in layout order. |
| `focus-last` | Focus the previously focused pane. |
| `pane-move-left`, `pane-move-down`, `pane-move-up`, `pane-move-right` | Move the pane to the far edge of the view. |
| `pane-exchange` | Swap the pane with the next pane in its split. |
| `pane-rotate` / `pane-rotate-back` | Rotate panes forward / backward within the split. |
| `resize N\|+N\|-N`, `res` | Set or adjust pane height as a percentage of its split. |
| `vertical-resize N\|+N\|-N`, `vresize` | Set or adjust pane width as a percentage of its split. |
| `resize-equal` | Give all panes in the view equal sizes. |
| `maximize`, `max` | Toggle maximizing the focused pane. |
| `tracks-resize N\|+N\|-N` | Set or adjust the height of the tracks panel in rows. |
| `waveform-resize N\|+N\|-N` | Set or adjust waveform height in pixels. |
| `layout [page\|vertical\|horizontal]` | Set the pane's score layout (omit to cycle). |
| `scroll-center`, `scroll-top`, `scroll-bottom` | Scroll the cursor to the center, top, or bottom of the pane. |
| `zoom-in`, `zoom-out`, `zoom-reset` | Zoom the focused pane in, out, or reset to 100%. |
| `page-down`, `page-up` | Scroll down / up by half a page. |

### Tool panes and toolbar

Omitting `on|off` toggles visibility.

| Command | Description |
| --- | --- |
| `tracks [on\|off]` | Toggle the tracks panel (mixer and bar overview). |
| `properties [on\|off]` | Toggle the properties pane. |
| `palette [on\|off]` | Toggle the editing palette. |
| `fretboard [on\|off]`, `piano [on\|off]` | Toggle the fretboard or piano panel. |
| `tuner [on\|off]` | Toggle the tuner (listens to the default audio input while open). |
| `toolbar [on\|off]` | Toggle the top toolbar. |
| `waveform [on\|off\|toggle]` | Toggle the audio waveform pane. |
| `waveform-strip` | Toggle the waveform strip on the focused score pane. |

Keymap commands for driving focused tool panes:

- **Tracks panel:** `tracks-focus`, `tracks-down`, `tracks-up`, `tracks-open`.
- **Properties pane:** `properties-focus`, `properties-down`, `properties-up`, `properties-first`,
  `properties-center`, `properties-last`, `properties-tab [score|track|lyrics]`,
  `properties-tab-prev`, `properties-edit`, `properties-change`, `properties-clear`,
  `properties-fold [open|close]`, `properties-step +1|-1`, `properties-box +1|-1`,
  `properties-staff-move +1|-1`, `properties-search`, `properties-search-next`,
  `properties-search-prev`.
- **Palette:** `palette-focus`, `palette-down`, `palette-up`, `palette-first`, `palette-last`,
  `palette-left`, `palette-right`, `palette-activate`, `palette-fold [open|close]`,
  `palette-search`, `palette-search-next`, `palette-search-prev`.

## Options, help, and notifications

| Command | Description |
| --- | --- |
| `set OPTION [VALUE]` | Set an option for this session; omit `VALUE` or pass `default` to reset it. |
| `get OPTION` | Display an option's current value (see [Options](OPTIONS.md)). |
| `help`, `h` | Toggle the key help overlay for the current mode. |
| `pick KIND` | Open a picker: `buffer`, `view`, `workspace`, `recent`, `mark`, `macro`, `keymap`, `section`, `notification`, or `history`. |
| `pick-buffer`, `pick-view`, `pick-workspace`, `pick-recent`, `pick-keymap`, `pick-section` | Shortcuts for `pick KIND`. |
| `keymaps`, `maps` | Open the keymaps picker. |
| `sections` | Open the sections picker. |
| `notify [-s SUBJECT] [-t SECONDS] [-u info\|error] [-i ICON] MESSAGE` | Display a notification (`-t 0` persists until dismissed). Long flags: `--subject`, `--timeout`, `--urgency` (`info`, `error`, `normal`, `low`, `critical`), `--icon`. |
| `notify-dismiss` | Dismiss visible notification cards. |
| `notifications` | Open the notification history picker. |
| `update` | Check for a newer release immediately, regardless of `ui.auto_update`. Windows installer builds download and install on exit; other installations report how to update. |
| `command-mode` | Open the command line. |
| `normal` | Return to Normal mode. |
| `nop` | Do nothing (used to unbind a default key). |

## Workspaces

| Command | Description |
| --- | --- |
| `workspace-save [NAME]`, `workspace-save!` | Save the session as a workspace (defaults to the active workspace; `!` overwrites an existing one). |
| `workspace-open [NAME]`, `workspace-open!` | Save the current workspace and switch to `NAME` (created if new; opens picker if omitted). `!` discards unsaved changes. |
| `workspace-delete [NAME]`, `workspace-delete!` | Delete a workspace file (defaults to the active one; `!` skips confirmation). Refuses non-workspace paths. |

## Moving the cursor

| Command | Description |
| --- | --- |
| `beat-next` / `beat-prev` | Next / previous beat. |
| `string-down` / `string-up` _(modern)_ | Move down / up one string or staff line. |
| `staff-next` / `staff-prev` _(modern)_ | Move to the next / previous staff of the track at the same beat. |
| `note-next` / `note-prev` | Next / previous beat containing a note on any string or line. |
| `note-row-next`, `note-row-end`, `note-row-prev` | Along the current string or staff line: next untied note (`w`), end of tie (`e`), or start of tie (`b`). |
| `bar-next` / `bar-prev` | Next / previous bar. |
| `bar-start` / `bar-end` | First / last beat of the bar. |
| `bar-first-note` / `bar-last-note` | First / last beat with a note in the bar. |
| `goto-bar N`, `bar N` | Jump to bar `N` (shorthand: `:N`). |
| `goto-first`, `goto-last` | Jump to the first bar or the last beat of the last bar (or bar `count`). |
| `track-next` / `track-prev` _(modern)_ | Next / previous track. |
| `track N` _(modern)_ | Switch to track `N`. |
| `voice N` / `voice-next` / `voice-prev` _(modern)_ | Switch to voice `N` (1–4) or cycle voices (creating an empty voice past the last). |
| `section-next` / `section-prev` | Next / previous section start. |
| `set-mark`, `jump-mark` | Wait for a letter to set a mark or jump to one. |
| `mark L`, `k L` | Set mark `L` (`a-z` buffer-local, `A-Z` global) at the cursor. |
| `goto-mark L` | Jump to mark `L`. |
| `delmarks LETTERS`, `delm` / `delmarks!`, `delm!` | Delete specific marks, or clear all lowercase marks in the file. |
| `marks` | Open the marks picker. |

## Modes and editing

| Command | Description |
| --- | --- |
| `insert` / `append` | Insert a new rest beat before / after the cursor and enter Insert mode. |
| `insert-bar-start` / `append-bar-end` | Same, at the start / end of the current bar. |
| `insert-last` | Re-enter Insert mode at its last position. |
| `insert-enter` | Insert mode: confirm the beat at the cursor and advance. |
| `insert-next` | Insert mode: advance to the next beat (appending at bar end). |
| `beat-new` | Insert a new beat after the cursor without advancing. |
| `visual`, `visual-bar` | Enter Visual mode by beats / by bars. |
| `visual-reselect` / `visual-other-end` | Reselect the previous Visual selection / move cursor to its other end. |
| `visual-insert` / `visual-append` | Visual mode: insert a new beat before / after the selection and enter Insert mode. |
| `replace-mode` | Enter Replace mode (edits existing notes in place without inserting beats). |
| `lyric-mode` _(chant)_ | Type text directly into the current chant syllable (`<Esc>` or `<CR>` exits). |
| `delete`, `yank`, `change` | Operators over a motion or selection (`yank` copies notes without lyrics). |
| `yank-lyrics` | Yank operator that includes lyrics. |
| `put` / `put-before` | Paste after / before the cursor. |
| `delete-note`, `delete-beat` | Delete the note under the cursor / delete the entire beat. |
| `undo`, `u` / `redo`, `red` | Undo / redo. |
| `undo-older`, `earlier` / `undo-newer`, `later` | Step backward / forward chronologically across undo branches. |
| `repeat` | Repeat the last edit or palette tool. |
| `record-macro`, `play-macro`, `register` | Record a macro, play a macro, or select a register. |
| `run-macro R` | Run the macro stored in register `R`. |
| `macros`, `registers`, `reg` | Open the macros picker. |

## Notes and beats

All commands below are *(modern)* except `pitch-up`, `pitch-down`, `octave-up`, and `octave-down`,
which work on both modern and chant scores.

| Command | Description |
| --- | --- |
| `note PITCH` | Set the current note's pitch (e.g. `C#4` or a MIDI note number). |
| `note-letter L` | On a standard staff, place note `a`–`g` nearest the cursor. |
| `accidental sharp\|flat\|natural\|double-sharp\|double-flat` | Set the accidental on the current note (also `#`, `b`, `=`, `##`, `bb`). |
| `pitch-up` / `pitch-down`, `octave-up` / `octave-down` | Shift pitch by a semitone (or staff position in chant) / by an octave. |
| `rest` | Turn the current beat into a rest. |
| `slash` | Place a slash on the current beat (slash staff). |
| `duration N` | Set beat duration (`1`, `2`, `4`, …, `128`). |
| `duration-longer` / `duration-shorter` | Step to the next longer / shorter note value. |
| `dot`, `double-dot` | Toggle single / double dot. |
| `tuplet [N]` | Toggle an `N`-tuplet (defaults to `3`). |
| `toggle TECHNIQUE` | Toggle a playing technique (`hammer`, `slide`, `bend`, `palm-mute`, etc.). |
| `dynamic ppp\|pp\|p\|mp\|mf\|f\|ff\|fff` | Set the dynamic on the current note (or selection). |
| `dynamic-step +1\|-1` | Step dynamics louder / softer (preserving relative levels over a selection). |
| `beams auto\|force\|break\|break-secondary` | Override beaming on the current beat (or selection). |
| `stems auto\|up\|down` | Override stem direction. |
| `refinger` | Recompute string and fret assignments to minimize hand movement. |
| `transpose SEMITONES` | Transpose the entire track by `SEMITONES`. |
| `tuning TUNING` | Set track tuning (preset like `drop-d`, or explicit pitches like `D2 A2 D3 G3 B3 E4`). |
| `capo FRET` | Set the capo fret. |
| `reflow` | Redraw barlines in the active voice to match time signatures (full track or selection). |

## Bars and structure

All commands below are *(modern)* except `tempo`, which works on all scores.

| Command | Description |
| --- | --- |
| `bar-insert-before` / `bar-insert-after` | Insert an empty bar before / after the current bar. |
| `bar-open-before` / `bar-open-after` | Insert a bar before / after the current bar and enter Insert mode. |
| `bar-delete` | Delete the current bar. |
| `time N/D` | Set the time signature starting at the current bar. |
| `key KEY` | Set the key signature by sharps (`1`..`7`), flats (`-1`..`-7`), or name (`G`, `Bb`, `Am`). |
| `tempo BPM` | Set tempo at the current bar. |
| `free-time` | Toggle free time on the current bar. |
| `double-bar` | Toggle a double barline at the end of the current bar. |
| `bar-repeat 1\|2\|off` | Mark the bar as a 1-bar or 2-bar simile repeat (`%`). |
| `repeat-start`, `repeat-end [N]` | Toggle a repeat start or repeat end (`N` sets play count). |
| `ending N…\|none` | Set or clear alternate endings on the current bar. |
| `direction NAME` | Toggle a navigation direction (`da-capo`, `dal-segno`, `fine`, `coda`, etc.). |
| `section [NAME]` | Name (or clear) a section starting at the current bar. |
| `text [TEXT]` | Set or clear text annotation above the current beat. |

## Tracks and staves

All commands below are *(modern)* except `track-instrument`, `track-rename`, `track-rename-start`,
`track-volume*`, `track-color`, `lyrics`, and `clef`, which work on all scores.

| Command | Description |
| --- | --- |
| `track-add [KIND]` | Add a track: `guitar` (default), `bass`, `drums`, `piano`, or `voice`. |
| `track-delete` | Delete the current track. |
| `track-rename NAME [N]` | Rename track `N` (defaults to the current track). |
| `track-rename-start` | Rename the selected track inline. |
| `track-instrument [PROGRAM\|drums] [N]` | Set General MIDI program 1–128 (or `drums`) for track `N`; opens a picker if omitted. |
| `track-volume PERCENT\|+N\|-N`, `track-volume-up`, `track-volume-down` | Set or adjust track volume. |
| `track-color [#rrggbb\|off]` | Set or clear track color (omit to cycle theme palette colors). |
| `notation standard [clef]\|tab\|slash`, `staff` | Change the current staff's notation type. |
| `staff-add [NOTATION]` | Add a staff to the current track. |
| `staff-remove [N]` | Remove staff `N` (`1` = top; defaults to the current staff). |
| `staff-move N\|+N\|-N` | Reorder the current staff to position `N` or by offset `±N`. |
| `clef NAME` | Set clef: `treble`, `bass`, `grand [split]`, `neutral` (standard), or `c1`–`c4`, `cb3`, `f1`–`f4` (chant). |
| `lyrics-attach above\|below [TRACK]\|none` | Attach lyrics from `TRACK` above or below the current staff, or detach with `none`. |
| `lyrics TEXT` | Insert lyrics starting at the cursor (`\n` inserts a line break). On chant, sets the current syllable's text. |
| `lyrics-clear [VERSE]` | Clear a single verse row, or all lyrics if omitted. |
| `modern-to-chant` | Convert the current track's melody to a chant score in a new buffer. |

## Chant

These commands apply to chant scores (see [Chant](CHANT.md)).

| Command | Description |
| --- | --- |
| `gabc [TEXT]` _(chant)_ | Show the current syllable as GABC, or replace it (`Glo(fg)` or bare notes). |
| `interpretation [equalist\|solesmes]` _(chant)_ | Set or display the chant rhythm interpretation. |
| `chant-append` / `chant-break` | Insert a note after the cursor in the same neume / starting a new neume. |
| `chant-syllable` | Insert a new syllable after the current syllable. |
| `chant-join` / `chant-split` | Join adjacent/selected syllables, or split the syllable after the current note. |
| `chant-mod MOD` | Toggle a GABC modifier (`v`, `s`, `o`, `q`, `w`, `~`, `.`, `_`, `'`, `-`). |
| `chant-bar , ; : ::` | Set or cycle a division after the current syllable. |
| `chant-division DIV` | Toggle any division token (such as `;3`); repeating the same token removes it. |
| `chant-sep /\|!` | Toggle a neume separator (`/` or `!`) after the current note. |
| `chant-linebreak z\|Z` | Toggle a forced line break (`Z` leaves the line unjustified). |
| `chant-custos` | Convert the note into a custos. |
| `chant-shape NAME` | Set note head shape: `punctum`, `inclinatum`, `virga`, `virga-reversa`, `bivirga`, `trivirga`, `stropha`, `bistropha`, `tristropha`, `quilisma`, `oriscus`, `oriscus-stem`, or `quadratum`. |
| `chant-alter flat\|natural\|sharp` | Toggle an alteration before the current note. |
| `chant-liquescence deminutus\|ascendens\|descendens` | Toggle liquescence on the current note. |
| `chant-mora`, `chant-episema`, `chant-ictus` | Toggle mora, horizontal episema, or ictus. |
| `chant-markup i\|b\|ul\|sc\|c\|tt\|e\|alt` | Toggle `<tag>` markup around the current syllable's text. |
| `chant-symbol SYMBOL` | Toggle `*`, `+`, `†`, `℣`, `℟`, or `Ⱥ` in the current syllable's text. |
| `chant-clef c1-c4\|cb1-cb4\|f1-f4\|fb1-fb4` | Set the chant's initial clef (`b` adds a flat). |
| `chant-to-modern` | Convert the chant score into a modern score in a new buffer. |
| `lyrics-delete` | Delete the text of the current/selected syllable(s) while keeping the notes. |
| `lyrics-shift N` | Shift notes forward or backward by `N` syllables while keeping lyrics fixed. |
| `lyrics-select` | Jump to the current note in the properties pane's GABC editor. |
| `score-kind` | Display whether the score is modern or chant and which command converts it. |

## Playback and play-along

| Command | Description |
| --- | --- |
| `play`, `pause`, `stop`, `play-toggle` | Start, pause, stop, or toggle playback. |
| `speed PERCENT` / `speed-up` / `speed-down` | Set playback speed or step by ±5%. |
| `loop [A [B]\|off]` | Loop bars `A`–`B`, or toggle looping the selection/current bar if omitted. |
| `loop-toggle` | Toggle looping on the selection or current bar. |
| `trainer [START TARGET [STEP]\|off]` | Configure the speed trainer in percent (`STEP` defaults to 5%). |
| `metronome` | Toggle the metronome. |
| `count-in`, `countin` | Toggle playback count-in. |
| `volume midi\|audio\|metronome\|master PERCENT` | Set mixer level from 0 to 150 (`click` aliases `metronome`). |
| `mute [N\|audio\|master]`, `solo [N\|audio\|master]` | Toggle mute or solo on track `N` (defaults to current track), the recording, or synth master. |
| `audio [FILE\|off]` | Attach a recording inside the score's folder or subfolders (defaults to the best filename match; score must be saved). |
| `mix [both\|audio\|midi]` | Choose playback mix (omit to cycle). |
| `pitch SEMITONES` | Pitch-shift the attached recording (clamped to ±12 semitones). |
| `sync` | Enter or exit Sync mode. |
| `sync-tap`, `sync-clear`, `sync-detect` | Place a sync point at the playhead, clear all sync points, or auto-detect sync points. |
| `sync-unit syllable\|note` _(chant)_ | Choose whether each sync tap advances by syllable or by note. |
| `sync-undo` | Undo the last sync tap. |
| `sync-remove` | Remove the sync point at the cursor or over the selection. |
| `sync-here` | Set the sync point for the current beat (or chant note) to the playhead. |
| `sync-nudge MS` | Shift the current sync point by `MS` milliseconds. |
| `soundfont-install`, `soundfont-install!` | Download FluidR3_GM (148 MB, MIT) in the background into cecilia's soundfonts folder (`audio.soundfont` still takes precedence; `!` forces re-download). |

## Page design

Design mode lets you adjust page engraving by hand (applies to `page` layout only).

| Command | Description |
| --- | --- |
| `design [on\|off\|toggle]` | Toggle page design mode. |
| `bar-width N\|+N\|-N\|auto` | Set or adjust the current bar's width percentage. |
| `bars-per-line N\|+N\|-N\|auto` | Pin or adjust the number of bars on the current system. |
| `beat-nudge N\|+N\|-N\|reset` | Nudge the current beat horizontally (in tenths of a staff space). |
| `last-line-stretch [on\|off\|toggle]` | Stretch the final system across the full page width. |
| `line-break` / `line-join` | Force a system break before the bar / join it back to the previous system. |
| `design-reset` | Clear all manual layout overrides in the score. |
