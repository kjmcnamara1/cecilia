# Key bindings

All default bindings can be overridden in `config.toml` under `[keymap.<mode>]` (see
[Configuration](configuration.md) and [Commands](COMMANDS.md)). `<leader>` defaults to `<Space>`.

## Key notation

Keys follow Vim notation: plain characters are written directly (`gg`, `Q`), while special keys and
modified keys go in angle brackets (`<Space>`, `<CR>`, `<Esc>`, `<Tab>`, `<F5>`, `<Up>`, `<lt>`,
`<leader>`). Modifier prefixes are case-insensitive and combine (for example, `<C-A-S-q>`):

| Prefix | Modifier | Aliases |
| --- | --- | --- |
| `C-` | Ctrl | `Ctrl-` |
| `A-` | Alt | `M-`, `Alt-`, `Meta-` |
| `S-` | Shift | `Shift-` |
| `D-` | Super (Windows / Cmd) | `Super-`, `Win-`, `Cmd-` |

Keys are displayed in canonical modifier order (`C-A-S-D-`) in which-key and the keymap picker.

**Shift rules:**

- On printable characters without other modifiers, Shift is part of the character (`Q` and `<S-q>`
  are identical).
- Combined with Ctrl, Alt, or Super, Shift is a separate modifier: `<C-S-q>` is distinct from
  `<C-q>`, and `<A-S-j>` equals `<A-J>`. Ctrl letters are lowercase (`<C-W>` equals `<C-w>`; write
  `<C-S-w>` for Ctrl+Shift+W).
- On non-character keys, Shift is preserved (`<S-F5>`, `<S-Up>`, `<S-Home>`, `<C-S-Tab>`,
  `<S-Tab>`). Bare Shift on `<Esc>`, `<CR>`, or `<BS>` is ignored.

The GUI supports all modifier combinations. In the terminal UI, Ctrl+Shift+letter, Super, and Shift
on special keys require the kitty keyboard protocol (supported by kitty, WezTerm, foot, Ghostty,
Alacritty, and others); cecilia enables it automatically when supported and restores terminal state
on exit. On older terminals, `<C-S-q>` is indistinguishable from `<C-q>` and `<D-…>` bindings do
not fire.

## Normal mode

### Cursor movement

| Keys | Action |
| --- | --- |
| `h` / `l` | Previous / next beat on the same string or staff line |
| `j` / `k` | Next / previous string or staff line (with four ledger-line rows above and below). Set `ui.jk_moves_between_staves = true` to cross into adjacent staves (`:string-down`, `:string-up`) |
| `<A-j>` / `<A-k>` | Move to the next / previous staff of the track at the same beat (`:staff-next`, `:staff-prev`) |
| `w` | Next untied note on the current string or staff line; on slash or chant staves, next beat with a note (`:note-row-next`) |
| `e` | End of the current tie (or end of the next note's tie on this row; `:note-row-end`) |
| `b` | Start of the current tie (or start of the previous note's tie on this row; `:note-row-prev`) |
| `W` / `B` | Next / previous beat with a note on any string or line (`:note-next`, `:note-prev`) |
| `}` / `{` | Next / previous bar |
| `^` / `$`, `gh` / `gl` | First / last beat with a note in the bar, or first / last beat if empty (`:bar-first-note`, `:bar-last-note`) |
| `0` `<Home>` / `<End>` | First / last beat of the bar (`:bar-start`, `:bar-end`) |
| `gg` / `G` | First bar / last beat of the last bar (`[count]G` jumps to bar *count*) |
| `J` / `K` | Next / previous track |
| `]v` / `[v` (Insert: `<A-v>` / `<A-V>`) | Next / previous voice in the bar (`:voice-next`, `:voice-prev`) |
| `<A-F1>`…`<A-F4>` (Normal & Insert) | Switch to voice 1–4 at the same time position (`:voice N`), creating it empty if needed |
| `]s` / `[s` | Next / previous section (`[count]` sections away; `''` jumps back) |
| `<leader>S` | Open the sections picker (`:sections`) |
| `` `{a-z} `` / `` `{A-Z} `` | Set a buffer-local mark (`a-z`) or global mark (`A-Z`) |
| `'{mark}` | Jump to a mark (opens a mark overlay; global marks reopen closed files). `''` returns to the previous jump; `'<` / `'>` jump to the last Visual selection; `'^` to the last Insert position |
| `zz` / `zt` / `zb` | Scroll the cursor to the center, top, or bottom of the pane (left/right in horizontal layout) without moving it (`:scroll-center`, `:scroll-top`, `:scroll-bottom`) |
| `<C-d>` / `<C-u>`, `<PageDown>` / `<PageUp>` | Scroll half a screen down / up, keeping relative position in the bar and staff |

### Voices

Modern tracks support up to four independent voices per bar (matching Guitar Pro), sharing the
track's instrument, tuning, and mixer controls. When a bar has multiple voices or you edit a voice
other than voice 1, the status line shows `V2`, `V3`, or `V4` (click it to cycle voices).

- Beat edits (`d`, `c`, `y`, `p`, durations, ties, `cc`) affect only the active voice; track-wide
  commands (`:transpose`, `:tuning`) affect all voices.
- Staves draw voices 1 and 3 with stems up and voices 2 and 4 with stems down, offsetting rests and
  colliding tab frets. The editing palette includes voice switcher buttons colored by
  `theme.voice_colors`.
- The terminal tab view overlays all voices on a shared time grid, dimming inactive voices.
- `.gp`, `.gpx`, `.ccc` / `.ccm`, and MusicXML preserve all four voices. `.gp5` preserves two
  voices per bar (with a warning if voices 3–4 contain notes).

### Playback and view layout

| Keys | Action |
| --- | --- |
| `<leader><leader>` | Play / pause from the cursor |
| `<leader>s` | Stop playback |
| `<leader>f` | Toggle following playback (`:set ui.follow_playback toggle`). When off, the cursor stays free while the red playhead advances |
| `<leader>l` | Toggle looping on the selected bars (or current bar) |
| `<leader>c` | Toggle count-in |
| `<leader>m` | Toggle metronome |
| `<leader>-` / `<leader>=` | Decrease / increase playback speed by 5% |
| `<leader>a` | Cycle audio mix: recording + MIDI, recording only, or MIDI only |
| `<leader>t` | Place a sync point at the current playhead time |
| `<leader>w` | Toggle the audio waveform pane (`:waveform`) |
| `<leader>v` | Cycle the pane's score layout (`vertical`, `page`, `horizontal`) |
| `<leader>d` | Toggle page design mode (see [Design mode](#design-mode)) |
| `<C-=>` (`<C-+>`) / `<C-->` / `<C-0>` | Zoom in / out / reset to 100% (GUI; Ctrl+scroll also zooms) |

### Design mode

`:design on` (`<leader>d`) enables manual engraving tweaks in the `page` layout (the status line
shows `design`). Every adjustment is a single undo step and is saved in `.ccc` / `.ccm` files
(ignored by other formats).

While active, `[keymap.design]` takes precedence over Normal mode (so `+` and `-` adjust bars per
line instead of beat duration):

| Keys | Action | Command |
| --- | --- | --- |
| `+` / `-` | Add / remove one bar on the current system | `:bars-per-line +1` / `-1` |
| `<A-=>` | Reset the current system to automatic bar count | `:bars-per-line auto` |
| `>` / `<` | Widen / narrow the current bar by 10% | `:bar-width +10` / `-10` |
| `=` | Reset the current bar to automatic width | `:bar-width auto` |
| `<A-l>` / `<A-h>` | Nudge the current beat right / left by 0.2 staff space | `:beat-nudge +2` / `-2` |
| `<A-0>` | Reset the current beat's horizontal offset | `:beat-nudge reset` |
| `\|` / `_` | Force a system break at this bar / join it to the previous system | `:line-break` / `:line-join` |
| `<A-s>` | Toggle stretching the final system to the right margin | `:last-line-stretch` |
| `<leader>d` | Exit design mode | `:design off` |

**Mouse and terminal controls:**

- **GUI:** drag barlines left or right to trade width between neighboring bars; click the `+` / `-`
  buttons at the right end of a system to pull or push bars; drag the dots beneath the current
  bar's beats to nudge them. The page reflows live while dragging.
- **Terminal:** the page layout matches the GUI's system breaks and draws each page in a framed
  box. Each system shows clickable `+` / `-` buttons at the right edge, `↵` marks manual line
  breaks in the left margin, and barlines can be dragged coarsely (use `>` / `<` and
  `<A-l>` / `<A-h>` for fine control).

**Limits:** design overrides apply only to `page` layout on modern tracks (vertical, horizontal,
and chant ignore them). Cross-staff attached lyrics do not follow nudged beats. Overrides follow
bar insertions and deletions, while beat nudges stay pinned by beat index.

### Buffers, panes, and views

A **buffer** is an open file, a **pane** displays a buffer or tool, a **view** holds a pane layout
and its own buffer tabs (left side of the tabline), and a **workspace** persists all views. View
tabs appear on the right of the tabline once more than one view exists (or always if
`tabline.hide_single_view = false`). A file open in multiple views shares one buffer, including
edits and undo history.

Buffer tabs show a file-type icon, truncated filename (`tabline.truncation.*`), an unsaved dot
(`●`), and a close button (`×`) on hover. Click a tab to switch, drag to reorder, and click `×` or
middle-click to close. Closing a tab removes it from the view and unloads the buffer once no view
references it (prompting `y`/`n` if unsaved; `:bdelete!` discards changes).

| Keys | Action |
| --- | --- |
| `<leader>b` | Buffer picker |
| `<leader>V` | View picker |
| `<leader>W` | Workspace picker |
| `<leader>nh` | Notification history picker |
| `<leader>nd` | Dismiss visible notifications |
| `L` / `H` | Next / previous buffer tab |
| `<leader>'` | Switch to the previously shown buffer in this pane (`:buffer-alternate`) |
| `<leader>x` | Close the current buffer tab |
| `gt` / `gT` | Next / previous view |
| `<C-w>s` / `<C-w>v` | Split horizontally / vertically |
| `<C-w>h` / `j` / `k` / `l` | Focus neighboring pane left / down / up / right |
| `<C-w>w` / `<C-w>W` | Cycle focus to next / previous pane (`:focus-next`, `:focus-prev`; `<C-w><C-w>` too) |
| `<C-w>p` | Toggle focus with the previously focused pane (`:focus-last`; `<C-w><C-p>` too) |
| `<C-w>q` / `<C-w>c` | Close the focused pane (closes the view if it is the last score pane) |
| `<C-w>+` / `<C-w>-` | Increase / decrease pane height by 5% (`:resize`) |
| `<C-w>>` / `<C-w><lt>` | Increase / decrease pane width by 5% (`:vertical-resize`) |
| `<C-w>=` | Equalize all pane sizes (`:resize-equal`) |
| `<C-w>H` / `J` / `K` / `L` | Move pane to the far left / bottom / top / right edge of the view |
| `<C-w>x` | Swap pane with the next one in its split (`:pane-exchange`) |
| `<C-w>r` / `<C-w>R` | Rotate panes forward / backward in the split (`:pane-rotate`, `:pane-rotate-back`) |
| `<leader>>` / `<leader><` | Move the current buffer tab right / left (`:buffer-move-next`, `:buffer-move-prev`) |
| `<A-m>` / `<C-w>z` | Toggle maximizing the focused pane (`:maximize`) |

**Tool panes** (`:tracks`, `:waveform`, `:piano`, `:fretboard`, `:tuner`) participate in the same
pane tree, so `<C-w>` focus, move, swap, resize, maximize, and close commands all work on them.
Tools listed in `ui.global_tools` (all five by default) dock full-width at the bottom and follow
whichever score pane was last focused; unlisted tools dock beneath a single score pane and close
with it. Press `<Esc>` in any tool pane to return to the active score pane.

Drag pane borders to resize them, or drag the top edge of a waveform strip (`:tracks-resize N` and
`:waveform-resize N` resize from the command line). Over the tracks pane, scroll vertically for
tracks and horizontally (or Shift+scroll) for bars; over a waveform, scroll moves along the
timeline and Ctrl+scroll zooms.

**Pickers** filter candidates incrementally (fuzzy and case-insensitive by default). Navigate with
`<Down>` / `<Tab>` / `<A-j>` / `<C-n>` and `<Up>` / `<S-Tab>` / `<A-k>` / `<C-p>`, confirm with
`<Enter>`, cancel with `<Esc>`, clear with `<C-u>`, and paste with `<C-v>`. Buffer and view pickers
stay usable during playback.

| Command | Action |
| --- | --- |
| `:open {file}` | Open a file in the focused pane |
| `:open` (`:open-dialog`, `<C-o>`) | Open one or more files via the system file picker |
| `<leader>?` (`:keymaps`, `:pick-keymap`) | Search all key bindings by key, command, or description (`<Enter>` runs Normal bindings) |
| `:pick-buffer`, `:pick-view`, `:pick-workspace` | Shortcuts for `:pick buffer\|view\|workspace\|recent\|mark\|macro\|history` |
| `:marks` / `:macros` (`:registers`) | Pick a mark to jump to or a macro to run |
| `:mark x` (`:k x`), `:delmarks xyz`, `:delmarks!` | Set marks, delete specific marks, or clear all lowercase marks |
| `:goto-mark x` / `:run-macro r` | Jump to a mark or run a macro (useful in custom bindings) |
| `:bnext`, `:bprev`, `:buffer N` | Switch buffer tabs |
| `:bdelete [N]` / `:bdelete! [N]` | Close a buffer tab (`!` discards unsaved changes) |
| `:view-new [file]` | Create a new view (initial buffers controlled by `tabline.new_view` and `ui.keep_files_in_new_view`) |
| `:view-close` / `:view-close!` | Close the view (closing the only view returns to the [dashboard](#dashboard)) |
| `:view N`, `:view-next`, `:view-prev`, `:view-rename [name]` | Switch or rename views |

### Editing

Editing follows Vim's operator-motion grammar: `d`, `c`, and `y` act on beats over a motion (`h`,
`l`, `w`, `e`, `b`, `^`, `$`, …) or on whole bars when doubled (`dd`, `cc`, `yy`). Counts apply to
motions and edits (`3dd`, `2o`, `4x`), and `.` repeats the last edit or palette action. Every edit
(and every complete Insert session) is one undo step.

| Keys | Action |
| --- | --- |
| `i` / `a` | Insert a new rest beat before / after the cursor and enter Insert mode (`:insert`, `:append`) |
| `I` / `A` | Same, at the start / end of the current bar (`:insert-bar-start`, `:append-bar-end`) |
| `o` / `O` | Insert `[count]` new bars after / before the current bar and enter Insert mode (`:bar-open-after`, `:bar-open-before`) |
| `gi` | Re-enter Insert mode at its last position without inserting a beat (`:insert-last`) |
| `:reflow` | Redraw barlines in the active voice to fit time signatures (splits and ties beats straddling barlines; acts on selection in Visual mode) |
| `x` | Delete the note under the cursor (`[count]x`); on a slash staff, deletes the beat's slash |
| `d{motion}` / `dd` | Delete beats or `[count]` bars (`dl` deletes the cursor beat; `dh` the preceding beat) |
| `y{motion}` / `yy`, `p` / `P` | Yank beats or bars (without lyrics) / paste after or before the cursor |
| `Y{motion}` / `YY` | Yank notes together with their lyrics (`:yank-lyrics`; `d` and `c` also keep lyrics) |
| `c{motion}` / `cc` | Replace beats with rests of the same durations and enter Insert mode (`cc` clears the active track's bar) |
| `"{reg}` | Select register for the next yank, delete, or paste |
| `.` | Repeat the last edit, Insert session, or palette action at the cursor |
| `u` / `U` / `g-` / `g+` | Undo, redo, and step backward / forward across undo branches |
| `q{reg}` … `q`, `[count]@{reg}`, `@@` | Record, play, and replay macros (`q{A-Z}` appends to a lowercase register) |
| `v` / `V` | Enter Visual mode by beats / by bars |
| `gv` | Reselect the previous Visual selection (or swap selections while in Visual mode; `:visual-reselect`) |
| `+` / `-` | Lengthen / shorten beat duration |
| `<C-a>` / `<C-x>` | Raise / lower pitch by one semitone (moving strings if out of fret range) |
| `r` | Turn the current beat into a rest |
| `t.` / `t3` | Toggle dot / triplet |
| `ZZ` / `ZQ` | Save all changed files and quit / quit without saving (`:write-quit`, `:quit!`) |

**Operator notes:** with `d` and `c`, `e` and `$` are inclusive while `w`, `b`, `^`, `h`, and `l`
are exclusive (as in Vim). `dl`, `cl`, and `yl` on the final beat of the score still act on that
beat. `cc` clears only the active track, whereas `dd` and `yy` operate on shared bars across all
tracks.

**Technique prefixes (`t`):** mapped per notation layer (`[keymap.normal-tab]`,
`[keymap.normal-standard]`, `[keymap.normal-slash]`, `[keymap.normal-chant]`):

| Notation | Keys |
| --- | --- |
| Tab | `th` hammer/pull, `tb` bend, `ts` slide, `tv` vibrato, `tx` dead, `tm` palm mute, `tl` let ring, `tg` ghost, `ta` accent, `tn` harmonic, `tt` tie |
| Standard | `th` hammer/pull, `ts` slide, `tv` vibrato, `tx` dead, `tg` ghost, `ta` accent, `tt` tie, `t#` sharp, `t&` flat, `t=` natural |
| Slash | `ta` accent, `tt` tie |
| Chant | Separate chant bindings under `[keymap.normal-chant]` (see [Chant](#chant)) |

**Visual mode** (`v` for beats, `V` for bars; motions extend the selection, and `d`, `y`, `Y`, `c`,
`x` operate on it):

| Keys | Action |
| --- | --- |
| `+` / `-` | Lengthen / shorten every selected beat by one note value (`:duration-longer`, `:duration-shorter`) |
| `t…` or palette tools | Apply techniques, dynamics, beams, stems, or bar tools across the selection (selection stays active until `<Esc>`) |
| `o` | Jump cursor to the opposite end of the selection (`:visual-other-end`) |
| `i` / `a` | Exit Visual mode, insert a beat before / after the selection, and enter Insert mode (`:visual-insert`, `:visual-append`) |

**Mouse selection (GUI and terminal):** click and drag across beats to enter Visual mode and select
a range (in the GUI, dragging near pane edges auto-scrolls). `Shift`+click extends the selection;
`Ctrl`+click or `Alt`+click selects whole bars (as does double-clicking a bar). A plain click exits
Visual mode to Normal mode.

### Other Normal bindings

| Keys | Action |
| --- | --- |
| `:` | Open the command line |
| `<F1>` | Toggle key help for the current mode (`<F1>` or `<Esc>` closes it; overridable in Normal mode) |
| `<leader>?` | Search all key bindings (keymaps picker) |
| `<C-q>` | Quit cecilia (`:quit`, prompting if there are unsaved changes) |

## Status line

The status line displays:

- **Left:** active mode, score-kind chip (`MODERN` or `CHANT`—click to view conversion commands),
  pane layout (click to cycle), active workspace (click to switch), and filename (`●` if modified).
- **Right:** tempo, elapsed time, play-along status (click the mix icon to cycle; click speed or
  zoom to reset to 100%), macro recording indicator, insert duration, zoom, scroll position (`Top` /
  `NN%` / `Bot`), and `bar:beat`.

The GUI renders status sections as rounded chips; the terminal uses `[statusline] separators`
(`arrow`, `round`, or `none`). Fretted track tuning and capo appear under the track name at the top
of the score (and in the pane title in the terminal and horizontal layout).

## Pane display options

- **Scrollbars (`ui.scrollbar`, default `true`):** shown along the right and bottom when the score
  overflows the pane. Click or drag to scroll.
- **Progress bar (`ui.progress_bar`, default `true`):** displays sections, playhead/cursor marker,
  and time along the bottom of each score pane. Click to jump to a bar.
- **Incomplete bars (`ui.highlight_incomplete_bars`, default `false`):** draws staff lines in red
  (`theme.incomplete_bar`) for any voice whose duration does not match the time signature (empty
  bars, free-time bars, and pickup first bars are excluded).
- **Bar numbers (`ui.bar_numbers`):** `system` (default, first bar of each system) or `every`
  (GUI; the terminal tab view always numbers every bar).
- **Tab rhythm (`ui.tab_rhythm`):** `auto` (default: draws stems and beams under tab only when no
  standard or slash staff is present), `on`, or `off`.

## Toolbar

The top toolbar provides clickable buttons for common actions (file operations, undo/redo,
transport, tool panels, splits, command line, and keymap search). Toggle it with `<leader>B` or
`:toolbar [on|off]`, set the startup default with `ui.toolbar`, and customize buttons via
`[toolbar] items` (any command string, with `"|"` as a group separator). Hovering a button shows
its description and bound key.

## Themes

Configure themes under `[theme]` in `config.toml`: choose a built-in `preset` (`dark`, `light`,
`nord`, `nord-dark`, `nord-light`, `gruvbox`, `solarized-dark`, `solarized-light`,
`catppuccin-latte`, `catppuccin-frappe`, `catppuccin-macchiato`, `catppuccin-mocha`,
`cecilia-dark`, `cecilia`, `cecilia-light`), load a custom `<name>.toml` from your config
directory's `themes/` folder, point `file` at any theme file, or override individual color keys
(such as `page` and `ink` for dark-mode engraving). See [Options](OPTIONS.md#theme-colors) and
[Configuration](configuration.md) for all keys.

## Fretboard and piano

Toggle the fretboard with `<leader>F` (`:fretboard [on|off]`) and the 88-key piano with `<leader>K`
(`:piano [on|off]`). Both highlight notes at the edit cursor (or under the playhead during
playback). Clicking a fret places or removes that note on the cursor beat; clicking a piano key
adds the pitch on an available string (or toggles that drum on a drum track).

## Tuner

Toggle the tuner with `<leader>u` (`:tuner [on|off]`). While open, it listens to the default audio
input and shows the detected pitch, cents deviation (−50 to +50, green within 3 cents), frequency,
and nearest open string for the active track's tuning and capo. Set the reference pitch with
`audio.tuner_a4` (default `440` Hz).

## Tracks panel

Toggle the tracks panel with `<leader>T` (startup default: `ui.tracks_panel`). When hidden,
switching tracks briefly peeks the tracks bar for `ui.tracks_peek` seconds (`0` disables).

Each track row displays its number, volume slider, **S**olo and **M**ute toggles, name, instrument,
and a bar-by-bar activity strip with the cursor dot and red playhead. Click a bar to jump there,
click **S** or **M** to toggle, drag sliders to adjust volume, or double-click a track name or
instrument to edit it. Below the tracks appear the **audio track** (when attached) and **synth
master** (with section markers).

Press `<C-w>t` to focus the tracks pane (uses `[keymap.tracks]`):

| Keys | Action |
| --- | --- |
| `j` `k` / `<Down>` `<Up>` | Select next / previous row (tracks, audio, master) |
| `<CR>` | Switch the score pane to the selected track |
| `h` `l` / `<Left>` `<Right>`, `gg` `G` | Move by bar / jump to first or last bar |
| `s` / `m` | Solo / mute the selected row |
| `+` (`=`) / `-` | Adjust selected row volume by ±5% |
| `c` | Cycle track color |
| `t` | Rename selected track inline (`<CR>` confirms, `<Esc>` cancels) |
| `i` | Open instrument picker for selected track |
| `<Esc>` `q` | Return to the score pane |
| `<leader><leader>` `<leader>s` `<leader>f` `:` | Play/pause, stop, follow, command line |

| Command | Action |
| --- | --- |
| `:tracks [on\|off]` / `:tracks-focus` | Toggle / focus the tracks pane |
| `:track-rename NAME [n]` | Rename track `n` (defaults to current track) |
| `:track-instrument [PROGRAM\|drums] [n]` | Set General MIDI program 1–128 or `drums` (opens picker if omitted) |
| `:track-volume 80` (`+10`, `-10`), `:track-volume-up`, `:track-volume-down` | Set or adjust track volume |
| `:track-color [#rrggbb\|off]` | Set, clear, or cycle track color |
| `:mute [n\|audio\|master]` / `:solo [n\|audio\|master]` | Toggle mute or solo on a track, the recording, or synth master |

## Properties pane

Toggle the properties pane with `<leader>p` (docked full-height on the right; startup default:
`ui.properties`). It contains three tabs with collapsible sections:

- **SCORE:** metadata (title, subtitle, artist, album, words, music, copyright, tab author,
  instructions) and page settings (GP5 page dimensions/margins). On **chant** scores, shows GABC
  headers (`name`, `office-part`, `mode`, `annotation`, `book`, `transcriber`, `commentary`,
  `user-notes`, plus custom headers), interpretation (`equalist` / `solesmes`), and staff line
  count (2–5).
- **TRACK:** name, color, tuning, fret count, capo, staves (reorderable by dragging), and sound
  controls (instrument, MIDI channel, bank, volume, pan, mute, solo). On **chant** scores, shows
  name, color, initial clef, and basic sound controls.
- **LYRICS:** full-pane Vim-style editor for the track's lyrics text (or GABC body on chant
  scores). See [Lyrics](LYRICS.md) for the complete syntax and editor bindings.

Press `<leader>P` to focus the properties pane (uses `[keymap.properties]`):

| Keys | Action |
| --- | --- |
| `j` `<Down>` `<Tab>` / `k` `<Up>` `<S-Tab>` | Select next / previous row |
| `gg` / `G` | Jump to first / last row |
| `zz` | Center the selected row (`:properties-center`) |
| `L` `<C-Tab>` / `H` `<C-S-Tab>`, `1` `2` `3` | Switch between SCORE, TRACK, and LYRICS tabs |
| `<CR>` `i` `a` | Edit the selected text field, open a picker (color, tuning, instrument, staff), toggle a switch, or fold a section header |
| `<A-h>` / `<A-l>` | Step a switch, choice, or numeric field down / up |
| `c` / `d` / `x` | Clear and edit (`c`), or clear/remove (`d` / `x`) |
| `l` `<Right>` / `h` `<Left>` | On staff rows, select the clef box / notation box |
| `<A-j>` / `<A-k>` | Move the selected staff down / up |
| `za` `zc` `zo` | Toggle / close / open section fold |
| `/` and `n` / `N` | Incremental smart-case search across property keys and values |
| `<Esc>` `q` | Return to the score pane |

**Pickers and editing details:**

- Color opens a named swatch picker (or type `#rrggbb` / `rgb(r,g,b)`).
- Tuning opens a searchable preset picker (including 7-string guitar and 5-string bass) or accepts
  explicit notes (`D2 A2 D3 G3 B3 E4`, 1–10 strings), refingering the track when string count
  changes.
- Inside the LYRICS text area, Vim Normal, Visual, and Insert keys take over (see
  [Lyrics editor bindings](LYRICS.md#5-the-lyrics-tab-of-the-properties-pane)). Clipboard shortcuts
  (`<C-c>`, `<C-x>`, `<C-v>`) use the system clipboard (`wl-copy`/`wl-paste`, `xclip`, `xsel`,
  `pbcopy`/`pbpaste`, or PowerShell).

| Command | Action |
| --- | --- |
| `:properties [on\|off]` / `:properties-focus` | Toggle / focus the properties pane |
| `:properties-tab [score\|track\|lyrics]` | Switch tab (omit to cycle) |
| `:properties-first` / `:properties-last` | Select first / last property |
| `:properties-fold [open\|close]` | Open, close, or toggle the selected section |

## Editing palette

Toggle the editing palette with `<leader>e` (docked on the left; startup default: `ui.palette`).
It arranges collapsible grids of icon buttons that run ordinary commands (`:duration 8`,
`:toggle palm-mute`, `:dynamic mf`, etc.):

- **Modern sections:** Duration, Pitch, Dynamics, Articulation, Effects, Slides, Strokes,
  Beams & stems, Bar, and Repeats. Buttons ending with `…` (clef, key, time signature, section,
  endings, directions) open the command line prefilled with completion.
- **Chant sections:** Clef, Divisions, Shapes, Liquescence, Rhythm, Alteration, Pitch, and Text.

The palette filters automatically to tools valid for the current staff and mode, tints active
states at the cursor, dims unavailable tools with `"(unavailable)"`, and displays each button's
bound Insert-mode shortcut in its tooltip and label. Selecting a duration in the palette also sets
the default duration for new beats in Insert mode.

Press `<leader>E` to focus the palette (uses `[keymap.palette]`):

| Keys | Action |
| --- | --- |
| `h` `l` `<Left>` `<Right>` | Previous / next button (wraps across rows when `ui.palette_wrap = true`) |
| `j` `<Down>` `<Tab>` / `k` `<Up>` `<S-Tab>` | Button below / above |
| `gg` / `G` | Jump to first / last visible row (`:palette-first`, `:palette-last`) |
| `<CR>` `<Space>` | Apply the selected button (or fold/unfold a section header) |
| `za` `zc` `zo` | Toggle / close / open section fold |
| `/` and `n` / `N` | Incremental smart-case search across visible tool names, tooltips, and commands |
| `<Esc>` `q` | Return to the score pane |

**Visual selection behavior:** focusing the palette (`<leader>E`) preserves an active Visual
selection so you can apply tools across the range in one undo step:

- **Techniques:** turn off if every beat/note has the technique; otherwise apply to all missing it.
- **Hairpins:** crescendo/decrescendo span the selection as a single wedge.
- **Dynamics:** `ppp`–`fff` set all notes in the selection (preserving the following beat's
  dynamic); `<A-+>` / `<A-->` (`:dynamic-step +1` / `-1`) shift dynamics relatively.
- **Legato / slides / ties:** legato and slide link each beat to the next (leaving the last beat
  unlinked unless single); ties join to the preceding note on the same string/pitch.
- **Durations / pitch / beams / stems:** apply across all selected beats (`+` / `-` step note
  values; notes that cannot move further on the neck stay put and are reported).
- **Bar selections (`V`):** repeat-start, section, key, and time apply to the first bar;
  repeat-end, double bar, and direction to the last bar; free time and endings to all selected
  bars.

Pressing `.` in Normal mode repeats the last palette action (or Visual-mode range tool) at the
cursor.

| Command | Action |
| --- | --- |
| `:palette [on\|off]` / `:palette-focus` | Toggle / focus the palette |
| `:palette-down`, `:palette-up`, `:palette-first`, `:palette-last`, `:palette-left`, `:palette-right`, `:palette-activate`, `:palette-fold [open\|close]` | Navigate, apply, and fold |
| `:dynamic ppp\|pp\|p\|mp\|mf\|f\|ff\|fff` | Set note dynamic (velocity 15–127) |

## Playback behavior

Playback is not a separate mode: Normal, Visual, Insert, and command mode all remain usable while a
score plays, and edits take effect immediately. One file plays at a time, marked by `▶` (or `⏸`
when paused) on its buffer tab.

| Keys | Action |
| --- | --- |
| `<leader><leader>` | Play from the cursor or pause. Resuming continues from the pause point unless you moved the cursor; invoking in another buffer stops the first and plays the new one |
| `<leader>s` | Stop playback and return the playhead (and cursor, if following) to where playback started |
| `<leader>f` | Toggle follow playback. When **on**, the view follows the red playhead (hiding the edit cursor unless `ui.hide_cursor_while_following = false`) and moving the cursor seeks playback. When **off**, the playhead and cursor move independently |
| `<leader>l`, `<leader>m`, `<leader>-`, `<leader>=`, `<leader>a`, `<leader>t` | Loop, metronome, speed −/+5%, audio mix, sync tap |

## Insert mode

Insert-mode keys are resolved first from the staff's notation layer (`[keymap.insert-tab]`,
`[keymap.insert-standard]`, `[keymap.insert-slash]`, `[keymap.insert-chant]`), then from the
shared `[keymap.insert]` layer.

In every mode, the status line shows the cursor position (`string 3`, `G4`, `slash`, or chant
solfège) and the current bar's fill in quarter-note beats (for example `3.0/4.0`, colored red when
short or overfull; free-time and pickup bars omit it).

### Shared Insert keys

| Keys | Action |
| --- | --- |
| `<Space>` | Advance to the next beat, appending one (or moving to the next bar) at the end |
| `<Left>` `<Right>` / `<Up>` `<Down>` | Move by beat / row without adding beats (works on drum tracks too) |
| `h` `l` / `j` `k` | Same as arrows (on drum tracks, `h` and `k` toggle hi-hat and kick) |
| `<CR>` | Confirm the beat (tab keeps typed fret or rests if empty; standard inserts a note on the cursor line; slash inserts a slash) and advance using the current insert duration |
| `<A-CR>` | Insert a new beat after the cursor without advancing (`:beat-new`) |
| `<A-v>` / `<A-V>`, `<A-F1>`…`<A-F4>` | Cycle voices / jump to voice 1–4 |
| `<BS>` | Delete the note under the cursor |
| `<Del>` | Delete the entire beat (`:delete-beat`; on chant, deletes the note) |
| `r` / `.` / `<C-t>` | Rest / dot / triplet |
| `+` / `-` / `<A-1>`…`<A-7>` | Longer / shorter / whole through 64th note |
| `<C-a>` / `<C-x>` | Raise / lower cursor note by one semitone (or staff position in chant) |
| `<Esc>` | Return to Normal mode (the whole Insert session is one undo step) |

### Tab and drum staves

| Keys | Action |
| --- | --- |
| `0`–`9` | Enter fret on the current string (type two digits quickly for frets 10+) |
| `H` `b` `s` `~` `x` `m` `L` `g` `a` `n` `t` | Toggle hammer/pull, bend, slide, vibrato, dead, palm mute, let ring, ghost, accent, harmonic, tie |

On **drum tracks**, letters toggle instruments on the current beat: `k` kick, `s` snare, `h` closed
hi-hat, `o` open hi-hat, `p` pedal hi-hat, `c` crash, `d` ride, `t` high tom, `m` mid tom, `f`
floor tom (`r` rest, `g` ghost, `a` accent).

### Standard and slash staves

On a **standard** staff, `<Up>` / `<Down>` move by staff line or space:

| Keys | Action |
| --- | --- |
| `a`–`g` | Place note `a`–`g` (in the current key) nearest the cursor (`:note-letter`); replaces the note on the cursor or adds to the chord |
| `#` / `&` / `=` | Sharp / flat / natural (`:accidental`) |
| `t` `H` `s` `~` `>` `(` `x` | Tie, hammer/pull, slide, vibrato, accent, ghost, dead |

On a **slash** staff, `/` (or `<CR>`) places a slash (`:slash`); `t` toggles a tie and `>` toggles
an accent.

### Chant editing keys

On a chant score, the cursor moves over **cells** (notes, empty beats `()`, or standalone divisions
`(:)`). Every edit updates the underlying chant directly and regenerates the playback
transcription.

| Keys | Action |
| --- | --- |
| `h` `l` / `j` `k` | Previous / next cell; cursor down / up by staff position (in Insert mode, `h` / `l` preserve the chosen staff line) |
| `w` `e` `b` | Next note / end of note / previous note on the current staff position |
| `i` `a`, `I` `A` | Insert an empty beat `()` before / after the cursor, or at the start / end of the phrase, and enter Insert mode (`<Esc>` removes unused empty beats) |
| `o` / `O` | Open a new phrase `() (:)` after / before the current phrase (copying the surrounding division) and enter Insert mode |
| `yy` `YY` `dd`, Visual-bar `y` `Y` `d` | Yank or delete whole phrases; `p` / `P` paste after / before the current phrase |
| `<CR>` `<Space>` (Insert) | Place a punctum on the cursor's staff position and append an empty beat (`<Esc>` drops the unused trailing empty beat). On an existing note, moves it to the cursor line or repeats the pitch if already on that line (`(g)` -> `(gg)`) |
| `R` (`:replace-mode`) | Replace mode (modern and chant): edit notes in place without inserting empty beats; on chant, `<CR>` / `<Space>` move a note or repeat its pitch |
| `<A-CR>` (Insert) | Insert an empty beat after the cursor cell (`:beat-new`) |
| `/` `!` | Toggle neume separator `/` or `!` after the cursor note (`:chant-sep`) |
| `<A-i>` (`:lyric-mode`) | Type text directly into the current syllable (`<Tab>` / `<S-Tab>` step syllables, `<Esc>` or `<CR>` exits) |
| `<S-Del>` (`:lyrics-delete`) | Delete syllable text on the cursor/selection while keeping the notes |
| `:lyrics-shift N` | Shift notes forward or backward by `N` syllables while keeping lyrics fixed |
| `:chant-markup TAG` | Toggle `<TAG>…</TAG>` (`i`, `b`, `ul`, `sc`, `c`, `tt`, `e`, `alt`) around the syllable text |
| `<A-J>` / `<A-S>` (`:chant-join` / `:chant-split`) | Join selected/adjacent syllables (`foo(e) bar(d)` -> `foo(ed) bar()`) or split after the cursor note (`foo(ed)` -> `foo(e) (d)`) |
| `<C-a>` `<C-x>` | Move note up / down one staff position (`:octave-up` / `:octave-down` move seven) |
| `v` `s` `o` `q` `w` `~` (Insert) | Toggle virga, stropha, oriscus, quadratum, quilisma, liquescent (`:chant-mod`) |
| `G` `V` `O` `<` `>` `r` `+` `x` `y` `#` (Insert) | Toggle inclinatum (`G`), virga reversa (`V`), stemmed oriscus (`O`), ascending/descending liquescent (`<`/`>`), cavum (`r`), custos (`+`), flat (`x`), natural (`y`), sharp (`#`) |
| `z` `Z` (Insert) | Toggle forced line break (`z` stretches line, `Z` leaves unjustified; `:chant-linebreak`) |
| `.` `_` `'` `-` | Toggle mora, episema, ictus, initio debilis (`+` / `-` in Normal mode also set / clear episema) |
| `,` `;` `:` | Set or toggle division (`:chant-bar`): inside the note's group on a note, or standalone `(:)` on an empty beat (`:` cycles `:`, `::`, none) |
| `x` `<BS>` `<Del>`, Visual `d` | Delete the cell (or selected cells) |
| `<leader>g` (`:lyrics-select`) | Jump to the current note's pitch letter in the properties pane's GABC editor |

Modern-only edits (durations, tuplets, rests, ties, guitar techniques, dynamics, beams, stems,
`:note-letter`, double accidentals, bar insert/delete, `:reflow`, fret digits) are refused with
`"not in chant"`.

## Command mode

Press `:` to open the **command palette**. As you type, matching commands and arguments appear
below the input (fuzzy and case-insensitive by default; ranked by frecency when `ui.frecency =
true`).

- `<Tab>` completes a unique match or common prefix; `<Tab>` / `<S-Tab>` or `<Down>` / `<Up>`
  (`<A-j>` / `<A-k>`) step through candidates.
- Pressing `<Up>` from the typed line opens **command history** above the input, filtered by what
  you typed (stored in `commands.jsonl` in the state directory; `:pick history` also opens it).
- `<Enter>` runs the command, `<Esc>` closes the palette, `<C-u>` clears the line, and `<C-v>`
  pastes from the system clipboard (newlines become spaces).
- Configure palette placement and matching via `ui.picker_position`, `ui.picker_max_items`,
  `ui.completion_fuzzy`, and `ui.completion_ignore_case` (you can toggle the last two on the fly
  by binding them under `[keymap.command]`).

### Options: `:set` and `:get`

Every setting in `config.toml` (except keymaps and `theme.cursor_border`) is an *option* addressed
by its dotted path (`ui.tab_width`, `tabline.wrap`, `theme.preset`). Options can be set in
`config.toml`, on the CLI (`-o NAME=VALUE`), or for the current session via `:set NAME [VALUE]`
(`:get NAME` displays the current value; `<Tab>` completes names and values).

- Omit `VALUE` or pass `default` to reset an option (`:set` and `-o` persist across config reloads).
- **Booleans:** `true`, `false`, or `toggle`.
- **Numbers:** `N` sets; `+N` / `-N` adjusts relative to the current value.
- **Strings / colors / choices:** rest of the line verbatim (empty color uses the mode/preset color).
- **Lists:** comma-separated with no spaces (`tracks,tuner`), or `+item` / `-item` to add/remove.

Invalid or out-of-range values are rejected by `:set` and `-o` with an error listing valid choices;
in `config.toml` they are clamped or reset to default with a warning. See [Options](OPTIONS.md).

### Common commands

For the complete command list, see [Commands](COMMANDS.md).

| Command | Action |
| --- | --- |
| `:open {file}`, `:w [file]`, `:q`, `:wq`, `:q!` | Open, save (format by extension), quit, save all and quit, force quit |
| `:save-as [file]` (`:saveas`) | Save to a new path (opens save dialog if omitted; plain `:w` on an unnamed buffer runs this too) |
| `:wa` (`:wall`), `:pane-close` | Save all modified buffers / close the focused pane (closing the last pane of the last view is refused; close its buffers to reach the [dashboard](#dashboard)) |
| `:split`, `:vsplit`, `:track {n}`, `:bar {n}` (`:{n}`) | Split panes, jump to track or bar |
| `:set NAME [VALUE]`, `:get NAME`, `:source` | Change or inspect an [option](#options-set-and-get), or reload `config.toml` |
| `:time 3/4`, `:key -2\|Bb\|F#m`, `:tempo 96` | Set time signature, key signature, or tempo at the cursor bar |
| `:repeat-start`, `:repeat-end [n]`, `:section NAME`, `:text TEXT` | Bar repeats, sections, and beat text |
| `:free-time`, `:double-bar`, `:bar-repeat 1\|2\|off` | Toggle free time, double barline, or 1-/2-bar simile repeat (`%`) |
| `:ending 1 2` (`1-3`, `none`), `:direction NAME` | Alternate endings and navigation directions (`da-capo`, `dal-segno-al-fine`, `coda`, …) |
| `:double-dot`, `:beams auto\|force\|break\|break-secondary`, `:stems auto\|up\|down` | Double dot, beaming, and stem direction overrides |
| `:accidental sharp\|flat\|natural\|double-sharp\|double-flat` | Set accidental spelling on a standard staff |
| `:toggle {technique}` | Toggle a technique on the current note/beat (`accent`, `heavy-accent`, `staccato`, `fermata`, `let-ring`, `palm-mute`, `hammer`, `bend`, `half-bend`, `vibrato`, `vibrato-wide`, `harmonic`, `artificial-harmonic`, `pinch-harmonic`, `tremolo`, `tap`, `left-hand-tap`, `slap`, `pop`, `slide`, `slide-legato`, `slide-in-above`, `slide-in-below`, `slide-out-down`, `slide-out-up`, `grace-before`, `grace-on`, `stroke-down`, `stroke-up`, `arpeggio-down`, `arpeggio-up`, `rasgueado`, `pick-down`, `pick-up`, `crescendo`, `decrescendo`, `fade-in`, `fade-out`, `volume-swell`, `tie`, `dead`, `ghost`) |
| `:note C#4`, `:voice 2` | Set pitch or switch to voice 1–4 |
| `:tuning drop-d` (or explicit notes), `:capo 2`, `:refinger`, `:transpose 2` | Retune, set capo, refinger, or transpose the track |
| `:track-add [kind]`, `:track-delete`, `:new [modern\|chant]` | Add/delete tracks or create a new score |
| `:staff-add [notation…]`, `:notation {notation}`, `:clef {clef}`, `:staff-remove [n]`, `:staff-move {n\|+N\|-N}` | Add, change, reorder, or remove staves and clefs (`treble`, `bass`, `grand [split]`, `neutral`, or chant `c1`–`c4` / `f1`–`f4` / `cb3`) |
| `:lyrics TEXT`, `:lyrics-clear [verse]`, `:lyrics-attach {above\|below} [track]\|none` | Edit, clear, or attach lyrics ([Lyrics commands](LYRICS.md#6-commands)) |
| `:speed 75` | Set playback speed in percent |

In the GUI, placing the cursor on a note highlights the matching note across all other staves of
the same track in the active mode's color.

### Dashboard

When a view has no open buffers (after closing the last buffer or view, or starting an empty
workspace), cecilia displays the dashboard with **Open Recent** (`:pick recent`), **Select
Workspace** (`:pick workspace`), **New Score** (`:new`), and **Open Score** (`:open`).

Navigate buttons with `j` / `k` / `<Down>` / `<Up>` / `<Tab>` / `<S-Tab>` (`<Home>` / `<End>` for
first/last) and activate with `<Enter>`, `<Space>`, or a click. Normal-mode navigation and window
commands (`<C-q>`, `:`, `gt`/`gT`, `:view-new`, `:open`, `:new`, `<F1>`) continue to work. Open
Recent stores up to 20 recently closed files in `recent-files` inside cecilia's data directory.

### Workspaces

Workspaces save all views, pane layouts, buffer tabs, cursor positions, scroll/layout/zoom state,
marks (for saved files), and recorded macros to `~/.local/share/cecilia/workspaces/NAME.toml`. They
auto-save when switching workspaces and on quit (`ui.workspace_autosave_on_quit = true`; `:quit!`
skips saving).

- `cecilia` with no arguments restores the last workspace (or creates `default`; set
  `ui.workspace_restore_last = false` to open the dashboard instead).
- `cecilia --workspace NAME` opens or creates a specific workspace.
- `cecilia FILE…` opens files outside any workspace so one-off edits do not alter saved workspaces
  (run `:workspace-save NAME` if you want to keep the session).

| Command | Action |
| --- | --- |
| `:workspace-open [name]` / `:workspace-open! [name]` | Save current workspace and switch to `name` (opens picker if omitted; `!` discards unsaved changes) |
| `:workspace-save [name]` / `:workspace-save! [name]` | Save session as `name` and make it active (`!` overwrites existing) |
| `:workspace-delete [name]` / `:workspace-delete! [name]` | Delete a workspace file (`!` skips confirmation; deleting `default` allows it to regenerate next run) |

### Swap files and notifications

While a buffer has unsaved changes, cecilia periodically writes a recovery swap file under
`$XDG_STATE_HOME/cecilia/swap` (configurable under `[swap]`) and removes it on save, close, or
clean quit. Reopening a file with a newer unlocked swap file restores unsaved changes automatically
(`swap.auto_recover = true`), leaving the file on disk untouched until `:w`.

| Command | Action |
| --- | --- |
| `:recover [swapfile]` / `:recover!` | Restore from a swap file (`!` overrides another running instance's lock; on an unnamed buffer, opens the newest orphaned unnamed swap) |
| `:swap-discard` | Delete the buffer's swap file |
| `:notifications`, `:notify-dismiss` | Open notification history (`:pick notification`; `<Enter>` opens a copyable detail popup) / dismiss visible cards |
| `:notify [-s SUBJECT] [-t SECONDS] [-u info\|error] [-i ICON] MESSAGE` | Show a custom notification (`-t 0` stays until dismissed; icons: `info`, `error`, `success`, `command`, `workspace`, `file`, `option`, `audio`) |

### Chant

Commands are scoped to **both**, **modern**, or **chant** scores. Tab completion, `<F1>` help,
keymaps picker, and which-key automatically filter to the active score kind. On chant scores,
`[keymap.normal-chant]` (alias `[keymap.chant]`) is active before `[keymap.normal]`:

| Keys | Action |
| --- | --- |
| `tp` `ti` `tv` `tV` `ts` `tq` `to` `tu` | Head shape: punctum, inclinatum, virga, bivirga, stropha, quilisma, oriscus, quadratum (`:chant-shape`) |
| `t~` `t<` `t>` | Liquescence: deminutus, auctus ascendens, auctus descendens |
| `tm` (`t.`) `te` `tt` | Mora, horizontal episema, ictus |
| `tb` `tn` | Flat / natural before the note |
| `t*` `t+` | Toggle `*` or `+` in syllable text |
| `td,` `td;` `td:` `tD` | Division `,`, `;`, `:`, `::` after the syllable |
| `tc1`–`tc4` `tcb` `tF1`–`tF4` | Initial clef: do 1–4, flat do, fa 1–4 |
| `<leader>yh`, `<leader>yu` | Audio sync: set cursor note at playhead (`:sync-here`), undo last tap (`:sync-undo`) |
| `<leader>y[`, `<leader>y]`, `<leader>y{`, `<leader>y}` | Nudge current sync point by −10, +10, −50, or +50 ms (`:sync-nudge`) |
| `<leader>yy`, `<leader>yn` | Set sync unit to syllable or note (`:sync-unit`) |

| Command | Action |
| --- | --- |
| `:gabc [TEXT]` | Show the current syllable as GABC, or replace its notes/text |
| `:interpretation [equalist\|solesmes]` | Set rhythm interpretation for playback and transcription |
| `:clef c3` / `:chant-clef NAME` | Set chant clef (`c1`–`c4`, `f1`–`f4`, `cb1`–`cb4`, `fb1`–`fb4`); notes keep their staff positions |
| `:chant-shape NAME` | Toggle head shape (`punctum`, `inclinatum`, `virga`, `virga-reversa`, `bivirga`, `trivirga`, `stropha`, `bistropha`, `tristropha`, `quilisma`, `oriscus`, `oriscus-stem`, `quadratum`) |
| `:chant-division TOKEN` | Toggle division (`,`, `;`, `:`, `::`, `;1`…`;6`) after the syllable |
| `:chant-mora`, `:chant-episema`, `:chant-ictus` | Toggle mora, horizontal episema, or ictus |
| `:chant-alter flat\|natural` | Toggle flat or natural before the note |
| `:chant-liquescence deminutus\|ascendens\|descendens` | Toggle liquescence |
| `:chant-symbol SYMBOL` | Toggle `*`, `+`, `†`, `℣`, `℟`, or `Ⱥ` in syllable text |
| `:score-kind` | Show score kind and conversion command |
| `:modern-to-chant` / `:chant-to-modern` | Convert between modern and chant scores in a new buffer |

### Sync mode and play-along

Press `S` (or run `:sync`) to enter **Sync mode** (status line shows `SYNC`; `:sync` or `<Esc>`
exits). Sync mode opens the waveform pane and overlays yellow sync markers and time/score rulers.
Sync points attach to stable beat IDs (modern) or note IDs (chant) and persist in `.ccc` / `.ccm`
files (Guitar Pro files store derived bar points).

**Sync-mode keys (`[keymap.sync]`, plus Normal-mode motions):**

- `<Space>` plays/pauses from the cursor; `<CR>` places a sync point at the playhead (snapping to
  the strongest onset within `ui.sync_snap` ms) and advances by one beat (or syllable/note on chant).
- `u` / `<BS>` undoes the last tap; `x` (`:sync-remove`) deletes the cursor's or selection's sync
  point.
- `[` `]` / `{` `}` nudge the cursor's (or selection's) sync point(s) by ±10 ms / ±50 ms.
- `d{motion}`, `dd`, `c{motion}` (and Visual `d` / `c`) clear sync points over a range without
  modifying notes.
- `y` / `n` switch chant sync unit between syllable and note.
- On the waveform in Sync mode, click to add or grab a sync point (holds playback while dragging);
  outside Sync mode, dragging scrolls the waveform. `:zoom-in` / `:zoom-out` / `:zoom-reset` zoom
  the waveform timeline when it is focused.

| Command | Action |
| --- | --- |
| `:audio [file]` / `:audio off` | Attach a recording (MP3, M4A/AAC, FLAC, OGG, WAV; best filename match if omitted) or detach |
| `:sync`, `:sync-tap`, `:sync-clear` | Toggle Sync mode, place a sync point, or clear all sync points |
| `:sync-unit syllable\|note` | Set chant sync unit (defaults to `syllable`) |
| `:sync-here`, `:sync-nudge MS`, `:sync-undo`, `:sync-remove` | Place, shift, undo, or remove sync points |
| `:sync-detect` | Modern: beat detection from the last sync point. Chant: pitch-tracking alignment |
| `:mix [both\|audio\|midi]` | Choose playback mix (omit to cycle) |
| `:volume midi\|audio\|metronome\|master {percent}` | Set source or master volume |
| `:mute` / `:solo [n\|audio\|master]` | Toggle mute or solo |
| `:loop [a b]` / `:loop-toggle` | Loop bars `a`–`b` (1-based) or toggle looping the selection/current bar |
| `:trainer start target step` | Speed trainer: step from `start`% by `step`% per loop up to `target`% |
| `:pitch {semitones}` | Shift recording pitch (−12 to +12) without changing tempo |
| `:metronome`, `:count-in`, `:waveform-strip`, `:waveform [on\|off]` | Toggle metronome, count-in, waveform strip, or waveform pane |
| `:design [on\|off\|toggle]`, `:bar-width`, `:bars-per-line`, `:line-break`, `:line-join`, `:beat-nudge`, `:last-line-stretch`, `:design-reset` | Page-layout design overrides (see [Design mode](#design-mode)) |
| `:layout [page\|vertical\|horizontal]` | Set or cycle GUI score layout |
