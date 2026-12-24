# Options

Every setting in `config.toml` (except keymaps and `theme.cursor_border`) is an *option* with a
type, a default value, and a dotted name (for example, `ui.tab_width` refers to `tab_width` under
`[ui]`). For keymaps, see [Key bindings](keymap.md). For a complete annotated template, see
[Configuration](configuration.md).

## Types

| Type | Accepts | Notes |
|---|---|---|
| bool | `true`, `false`, `toggle` | `toggle` flips the current value (`:set` and `-o` only). |
| integer *min*–*max* | Whole number | `+N` / `-N` adjusts relative to the current value. |
| number *min*–*max* | Decimal number | `+N` / `-N` adjusts relative to the current value. |
| string | Any text | Empty string resets path and font options to unset. |
| choice | One of the listed keywords | Lowercase, exact match. |
| color | `#rgb`, `#rrggbb`, `#rrggbbaa`, or empty | Empty falls back to the theme preset (or mode color). |
| list of … | Comma-separated items | `+item` appends, `-item` removes (`:set ui.global_tools +tuner`); a plain list replaces it. |

Out-of-range values are rejected by `:set` and `-o`. In `config.toml`, out-of-range numbers are
clamped and invalid values fall back to defaults with a warning.

## Setting and reading options

**Config file** (`$XDG_CONFIG_HOME/cecilia/config.toml`, or `--config FILE`): place each key under
its TOML section. Edits apply automatically while cecilia is running (or reload with `:source`).

```toml
[ui]
tab_width = 4
global_tools = ["tracks", "waveform"]

[tabline.truncation]
max_width = 40
```

**Command line:** pass `-o NAME=VALUE` (repeatable, or list multiple pairs after one `-o`; place
`--` before filenames). Command-line values last for the session and override `config.toml`.

```sh
cecilia -o ui.tab_width=4 tabline.wrap=false -- song.gp5
```

**Inside cecilia:** `:set NAME VALUE` sets an option for the current session without modifying
`config.toml`. `:set NAME` or `:set NAME default` resets it, and `:get NAME` prints its current
value. Tab completes option names and choices, and typos suggest close matches.

```text
:set ui.follow_playback toggle
:set ui.tab_width +1
:set ui.global_tools +tuner
:get ui.tab_width
:set ui.tab_width default
```

You can also bind `:set` in keymaps, e.g. `"<leader>f" = "set ui.follow_playback toggle"`.

Options labeled *GUI* apply only to the desktop window, and *TUI* only to the terminal UI. Values
marked *preset* inherit from `theme.preset`.

## Option reference

### `[general]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `general.leader` | string | `<Space>` | The key `<leader>` stands for in keymaps. | `<Space>` |

### `[ui]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `ui.tab_width` | integer 1–8 | `2` | TUI: characters per sixteenth note in the tab view. | `:set ui.tab_width +1` |
| `ui.follow_playback` | bool | `true` | Scroll to keep the playhead in view while playing. | `:set ui.follow_playback toggle` |
| `ui.jk_moves_between_staves` | bool | `false` | Allow j/k to cross from the last row of one staff into the next. | `:set ui.jk_moves_between_staves toggle` |
| `ui.lyrics_select_cursor` | bool | `true` | Focus the current note when entering a chant score's lyrics editor. | `:set ui.lyrics_select_cursor toggle` |
| `ui.completion_ignore_case` | bool | `true` | Command-line Tab completion ignores letter case. | `:set ui.completion_ignore_case toggle` |
| `ui.completion_fuzzy` | bool | `true` | Command-line completion matches the typed letters in order anywhere. | `:set ui.completion_fuzzy toggle` |
| `ui.picker_position` | integer 0–100 | `25` | How far down the window (percent) the command palette and pickers sit. | `-o ui.picker_position=50` |
| `ui.picker_max_items` | integer 1–50 | `12` | Maximum candidates shown at once in the command palette and pickers. | `-o ui.picker_max_items=10` |
| `ui.frecency` | bool | `true` | Rank command completion and buffer, recent-file, and workspace pickers by frequency and recency. | `:set ui.frecency toggle` |
| `ui.command_history_size` | integer 0–10000 | `500` | Maximum entries kept in command history (0 disables history). | `-o ui.command_history_size=10` |
| `ui.command_history_time` | choice: `relative`, `absolute` | `relative` | Format command history timestamps as relative age or absolute date and time. | `:set ui.command_history_time absolute` |
| `ui.progress_bar` | bool | `true` | A progress bar along the bottom of every score pane. | `:set ui.progress_bar toggle` |
| `ui.scrollbar` | bool | `true` | A scrollbar on each score pane. | `:set ui.scrollbar toggle` |
| `ui.tracks_panel` | bool | `false` | Start with the tracks panel (tracks with mixer and bar overview) open. | `:set ui.tracks_panel toggle` |
| `ui.properties` | bool | `false` | Start with the properties pane (score, tracks and lyrics) open. | `:set ui.properties toggle` |
| `ui.palette` | bool | `false` | Start with the editing palette open. | `:set ui.palette toggle` |
| `ui.palette_wrap` | bool | `true` | The palette's keyboard motions wrap around at its edges. | `:set ui.palette_wrap toggle` |
| `ui.global_tools` | list of choices: `tracks`, `waveform`, `fretboard`, `piano`, `tuner` | `tracks,waveform,fretboard,piano,tuner` | Tool panes that dock at the full width of the view and follow the last score pane. | `:set ui.global_tools +tuner` |
| `ui.tracks_peek` | number 0–60 | `1` | Seconds to briefly display the tracks bar after switching tracks when the tracks pane is hidden (0 disables it). | `-o ui.tracks_peek=10` |
| `ui.auto_resize` | bool | `true` | Automatically size the tracks pane to fit its tracks until manually resized. | `:set ui.auto_resize toggle` |
| `ui.equalize_on_close` | bool | `true` | Closing a pane gives the remaining panes of its split equal weights. | `:set ui.equalize_on_close toggle` |
| `ui.keep_files_in_new_view` | bool | `true` | Populate new views with the current files instead of opening the dashboard. | `:set ui.keep_files_in_new_view toggle` |
| `ui.workspace_autosave_on_quit` | bool | `true` | Save the active workspace when quitting; :quit! never does. | `:set ui.workspace_autosave_on_quit toggle` |
| `ui.workspace_restore_last` | bool | `true` | Starting without arguments loads the last workspace. | `:set ui.workspace_restore_last toggle` |
| `ui.toolbar` | bool | `true` | Start with the toolbar of common commands at the top of the window. | `:set ui.toolbar toggle` |
| `ui.fretboard` | bool | `false` | Start with the fretboard panel open. | `:set ui.fretboard toggle` |
| `ui.piano` | bool | `false` | Start with the piano panel open. | `:set ui.piano toggle` |
| `ui.hide_cursor_while_following` | bool | `true` | While playing with follow on, hide the edit cursor. | `:set ui.hide_cursor_while_following toggle` |
| `ui.layout` | choice: `page`, `vertical`, `horizontal` | `vertical` | Default GUI score layout for new panes. | `:set ui.layout page` |
| `ui.zoom` | number 0.1–10 | `1` | Default GUI zoom factor at startup. | `:set ui.zoom 1.5` |
| `ui.chant_chords` | choice: `top`, `bottom`, `error` | `top` | Which note of a chord :modern-to-chant keeps. | `:set ui.chant_chords error` |
| `ui.bar_numbers` | choice: `system`, `every` | `system` | Bar numbers on the score: the first bar of each line, or every bar. | `:set ui.bar_numbers every` |
| `ui.tab_rhythm` | choice: `auto`, `on`, `off` | `auto` | Rhythm row under tab: always, never, or only when the track has no standard or slash staff. | `:set ui.tab_rhythm off` |
| `ui.highlight_incomplete_bars` | bool | `false` | Draw the staff lines of bars that don't hold their full count in red. | `:set ui.highlight_incomplete_bars toggle` |
| `ui.focus_ring_width` | number 0–8 | `4` | GUI: thickness in pixels of the border around the focused pane (0 disables it). | `-o ui.focus_ring_width=2` |
| `ui.focus_ring_color` | color | _unset_ | Color of the focus ring (empty uses the current mode's color). | `:set ui.focus_ring_color #fabe28` |
| `ui.lyrics_font` | string | `Source Sans 3` | GUI: the font family of the lyrics text area in the properties pane. | `-o "ui.lyrics_font=Noto Sans"` |
| `ui.lyrics_font_size` | number 4–96 | `12` | GUI: the lyrics text area's font size in points. | `-o ui.lyrics_font_size=10` |
| `ui.chant_text_font` | choice: `noto-serif`, `source-sans` | `noto-serif` | The font of the lyrics of a chant score. | `:set ui.chant_text_font source-sans` |
| `ui.mark_labels` | choice: `exact`, `above`, `off` | `exact` | Where the marks are drawn on the score while ' waits for a letter: on the exact position, above the staff, or not at all. | `:set ui.mark_labels off` |
| `ui.renderer` | choice: `auto`, `gpu`, `software`, `cpu` | `auto` | GUI: renderer backend. auto tries GPU, software, then CPU; cpu uses no graphics API (slower). Takes effect on restart (overridden by CECILIA_RENDERER). | `-o ui.renderer=software` |
| `ui.auto_update` | choice: `on`, `ask`, `notify`, `off` | `notify` | Check for updates at most once per day at startup: on downloads and installs on exit, ask prompts first, notify only informs you, off disables checks. Only the Windows installer self-updates; other installs treat on and ask as notify. | `:set ui.auto_update off` |
| `ui.waveform_time_ticks` | choice: `all`, `major`, `off` | `all` | GUI: which ticks of the waveform's time ruler are drawn. | `:set ui.waveform_time_ticks off` |
| `ui.waveform_beat_ticks` | choice: `all`, `major`, `off` | `all` | GUI: which ticks of the waveform's score ruler are drawn. | `:set ui.waveform_beat_ticks off` |
| `ui.waveform_time_labels` | bool | `true` | GUI: label the major ticks of the time ruler. | `:set ui.waveform_time_labels toggle` |
| `ui.waveform_beat_labels` | bool | `true` | GUI: label the ticks of the score ruler. | `:set ui.waveform_beat_labels toggle` |
| `ui.sync_snap` | number 0–200 | `70` | Sync mode: maximum milliseconds to snap a sync point to the nearest audio onset (0 disables snapping). | `-o ui.sync_snap=10` |

### `[tabline]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `tabline.new_view` | choice: `copy`, `current`, `empty` | `copy` | What a new view starts with: the current buffers, the current buffer or nothing. | `:set tabline.new_view empty` |
| `tabline.icons` | choice: `auto`, `nerd`, `unicode`, `none` | `auto` | File-type icons in the terminal UI (auto: Nerd Font if detected, else Unicode, else ASCII). | `:set tabline.icons none` |
| `tabline.hide_single_view` | bool | `true` | Hide the views on the right of the tabline while there is only one. | `:set tabline.hide_single_view toggle` |
| `tabline.wrap` | bool | `true` | Buffer next/prev wrap around at the ends of the tabline. | `:set tabline.wrap toggle` |

### `[tabline.truncation]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `tabline.truncation.max_width` | integer 1–200 | `28` | Longest file name (characters) a tab shows before truncating. | `-o tabline.truncation.max_width=10` |
| `tabline.truncation.prefix_width` | integer 0–200 | `14` | Characters kept from the start of a truncated tab name. | `-o tabline.truncation.prefix_width=10` |
| `tabline.truncation.suffix_width` | integer 0–200 | `10` | Characters kept from the end of a truncated tab name. | `-o tabline.truncation.suffix_width=10` |

### `[audio]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `audio.soundfont` | string | _unset_ | Path to a SoundFont (.sf2) for MIDI playback. When empty, searches standard directories (:soundfont-install downloads FluidR3_GM) or falls back to the built-in synth. | `audio.soundfont = "~/sf/GeneralUser-GS.sf2"` |
| `audio.speed` | number 0.1–4 | `1` | Playback speed multiplier (1.0 = written tempo). | `:set audio.speed 0.75` |
| `audio.tuner_a4` | number 380–500 | `440` | The tuner's reference pitch for A4, in Hz. | `:set audio.tuner_a4 442` |

### `[swap]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `swap.enabled` | bool | `true` | Write swap files (recovery copies of unsaved buffers). | `:set swap.enabled toggle` |
| `swap.interval` | number 0.1–3600 | `5` | Seconds after the last change before the swap file is written. | `-o swap.interval=10` |
| `swap.auto_recover` | bool | `true` | Opening a file with a newer swap file restores it as unsaved changes. | `:set swap.auto_recover toggle` |
| `swap.dir` | string | _unset_ | Directory for swap files (empty uses the XDG state directory). | `swap.dir = "~/.cache/cecilia/swap"` |

### `[notifications]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `notifications.anchor` | choice: `top_left`, `top`, `top_right`, `right`, `bottom_right`, `bottom`, `bottom_left`, `left` | `top_right` | The corner or side notification cards stack against. | `:set notifications.anchor top_left` |
| `notifications.area` | choice: `scores`, `window` | `scores` | What the cards sit in: the area of the score panes, or the whole window. | `:set notifications.area window` |
| `notifications.info_timeout` | number 0–3600 | `4` | Seconds before info notifications auto-dismiss (0 keeps them until dismissed). | `-o notifications.info_timeout=10` |
| `notifications.error_timeout` | number 0–3600 | `8` | Seconds before error notifications auto-dismiss (0 keeps them until dismissed). | `-o notifications.error_timeout=10` |
| `notifications.max_visible` | integer 1–20 | `5` | Maximum notification cards shown at once (overflow appears as "+N more"). | `-o notifications.max_visible=10` |
| `notifications.history_size` | integer 0–10000 | `500` | Maximum notifications kept in history (0 disables history). | `-o notifications.history_size=10` |
| `notifications.history_time` | choice: `relative`, `absolute` | `relative` | Format notification history timestamps as relative age or absolute date and time. | `:set notifications.history_time absolute` |

### `[popups]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `popups.opacity` | number 0–100 | `85` | GUI: opacity percentage for pickers, palette, and notifications (100 is solid). | `-o popups.opacity=10` |
| `popups.blur` | number 0–100 | `20` | GUI: backdrop blur radius in pixels behind popups (0 disables blur). | `-o popups.blur=10` |
| `popups.shadow_opacity` | number 0–100 | `45` | GUI: shadow opacity percentage under popups (0 disables shadows). | `-o popups.shadow_opacity=10` |
| `popups.shadow_blur` | number 0–80 | `15` | GUI: shadow blur radius in pixels under popups. | `-o popups.shadow_blur=10` |
| `popups.shadow_offset` | number 0–40 | `7` | GUI: vertical shadow offset in pixels under popups. | `-o popups.shadow_offset=10` |

### `[theme]`

Individual theme colors are listed under [Theme colors](#theme-colors).

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `theme.preset` | string | `dark` | Color theme name: a built-in preset or a file in the config directory's themes folder. | `:set theme.preset nord` |
| `theme.file` | string | _unset_ | A theme file with the same keys, applied under the colors set here. | `theme.file = "themes/mine.toml"` |
| `theme.track_colors` | list of colors | _unset_ | Custom colors for tracks 1, 2, ... (empty uses the built-in palette). | `:set theme.track_colors #e05050,#4090e0` |
| `theme.voice_colors` | list of colors | _unset_ | Custom colors for voices 1, 2, ... (empty uses the built-in palette). | `:set theme.voice_colors +#aa64d2` |
| `theme.selection_opacity` | number 0–100 | _preset_ | Visual-mode selection opacity percentage (defaults to the theme preset). | `:set theme.selection_opacity 35` |
| `theme.cursor_opacity` | number 0–100 | _preset_ | Edit cursor shade opacity percentage (defaults to the theme preset). | `:set theme.cursor_opacity 60` |

### `[toolbar]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `toolbar.items` | list of strings | `new,open,write,\|,undo,redo,\|,play-toggle,stop,set ui.follow_playback toggle,loop-toggle,metronome,count-in,\|,tracks,properties,waveform,piano,fretboard,tuner,split,vsplit,\|,command-mode,pick-keymap` | The toolbar's buttons: command lines in order, "\|" between groups. | `:set toolbar.items +split` |

### `[statusline]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `statusline.separators` | choice: `arrow`, `round`, `none` | `arrow` | TUI: how the status line separates its sections. | `:set statusline.separators none` |

### `[score]`

| Option | Type | Default | Description | Example |
|---|---|---|---|---|
| `score.clef` | choice: `treble`, `bass`, `grand` | `treble` | Clef of a standard staff added without one. | `:set score.clef grand` |

### Theme colors

Each entry below is a *color* option (`theme.NAME`). When unset, it inherits from the active
preset; the values shown are from `dark`. Setting a color overrides the preset (for example,
`:set theme.accent #ff8800`).

| Option | Default (`dark`) |
|---|---|
| `theme.paper` | `#e8e9ec` |
| `theme.page` | `#ffffff` |
| `theme.ink` | `#000000` |
| `theme.chrome` | `#282a30` |
| `theme.chrome_text` | `#e1e1e6` |
| `theme.dim` | `#9698a0` |
| `theme.accent` | `#fabe28` |
| `theme.playhead` | `#e12828` |
| `theme.selection` | `#965adc` |
| `theme.tab` | `#34373f` |
| `theme.tab_hover` | `#484b56` |
| `theme.status_b` | `#3c3f49` |
| `theme.toolbar` | `#2e3037` |
| `theme.button_hover` | `#484b56` |
| `theme.capo` | `#e1e1e6` |
| `theme.panel` | `#1e2025` |
| `theme.empty_bar` | `#373a42` |
| `theme.incomplete_bar` | `#d62828` |
| `theme.popover` | `#24262c` |
| `theme.error` | `#ff6e64` |
| `theme.lyrics` | `#6ec882` |
| `theme.marker` | `#5abed2` |
| `theme.lyrics_text` | `#e1e1e6` |
| `theme.lyrics_text_dim` | `#9698a0` |
| `theme.lyrics_gabc` | `#f0f0f4` |
| `theme.lyrics_label` | `#64a0f0` |
| `theme.lyrics_anchor` | `#f05a5a` |
| `theme.lyrics_clef` | `#be82e6` |
| `theme.lyrics_division` | `#f05a5a` |
| `theme.lyrics_note` | `#64a0f0` |
| `theme.lyrics_shape` | `#e6c85a` |
| `theme.lyrics_attach` | `#5ac8d2` |
| `theme.lyrics_space` | `#828690` |
| `theme.lyrics_markup` | `#6ec882` |
| `theme.waveform` | `#6eaae6` |
| `theme.loop_region` | `#3cbe6e32` |
| `theme.sync_point` | `#fabe28` |
| `theme.mode_normal` | `#5a96e6` |
| `theme.mode_insert` | `#64be78` |
| `theme.mode_visual` | `#be78dc` |
| `theme.mode_command` | `#f0b43c` |
| `theme.mode_picker` | `#50bec8` |
| `theme.mode_tracks` | `#e67850` |
| `theme.icon_guitar_pro` | `#f08c32` |
| `theme.icon_musicxml` | `#5096e6` |
| `theme.icon_midi` | `#5abe6e` |
| `theme.icon_chant` | `#b46ed2` |
| `theme.icon_cecilia` | `#3cbebe` |
| `theme.score_modern` | `#d68c50` |

`theme.cursor_border` (the outline of the edit cursor; defaults to `#141418` or a color contrasting
with the page) can only be set in `config.toml` or a theme file, not via `:set`, `:get`, or `-o`.
