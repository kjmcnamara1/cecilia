# Command line

By default, `cecilia` launches the terminal UI; pass `--gui` for the desktop window. Subcommands
also let you convert, engrave, inspect, and play scores from the shell.

## Opening files

```sh
cecilia song.gp5               # open in the terminal UI
cecilia --gui song.gp5         # open in the desktop window
cecilia                        # reopen the last workspace
cecilia -W practice a.gp5 b.gp # open files in the "practice" workspace (created if new)
```

| Option | Description |
| ------ | ----------- |
| `--gui` | Open in a desktop window instead of the terminal |
| `-W`, `--workspace NAME` | Use a workspace by name or `.toml` path (created if it does not exist) |
| `--config FILE` | Load an alternate config file |
| `-o`, `--option NAME=VALUE` | Override an [option](OPTIONS.md) for this run (e.g. `-o ui.tab_width=4`); place `--` before any filenames that follow |
| `-V`, `--version` | Print the version and exit |

Workspaces save your open files, views, and pane splits between sessions.

## `cecilia convert`

Convert between score, engraving, and audio formats. The output extension determines the format.

```sh
cecilia convert in.gpx out.musicxml                         # Guitar Pro to MusicXML
cecilia convert song.gp5 song.pdf --track 2 --layout page   # engrave track 2 to PDF
cecilia convert song.gp5 song.svg                           # engrave to SVG (or PNG)
cecilia convert song.gp song.flac                           # render MIDI + recording to FLAC
cecilia convert hymn.gp5 hymn.gabc                          # convert melody and lyrics to chant
cecilia convert chant.gabc chant.pdf                        # engrave square notation
```

| Option | Description |
| ------ | ----------- |
| `--track N` | Track to engrave (`.pdf`, `.svg`, `.png`) or convert to chant (`.gabc`); defaults to `1` |
| `--layout KIND` | Engraving layout: `page` (default), `vertical`, or `horizontal` |
| `--scale N` | Pixels per point for `.png` output (defaults to `2`) |

- **Inputs:** Guitar Pro 3–8 (`.gp3`, `.gp4`, `.gp5`, `.gpx`, `.gp`), MusicXML, MIDI, GABC, and
  native `.ccc` / `.ccm`.
- **Outputs:** GP5, GPX, GP7/8, MusicXML, MIDI, GABC, `.ccc` / `.ccm`, PDF, SVG, PNG, WAV, and
  FLAC.

Converting a modern score to `.gabc` keeps only the melody and lyrics.

## `cecilia info`

```sh
cecilia info song.gp5          # print title, tempo, length, tracks, and tunings
cecilia info song.gp5 --json   # dump the full score model as JSON
```

## `cecilia play`

Play a score directly from the terminal without opening the UI. Pass `--speed 0.75` to play at 75%
speed.

## `cecilia soundfont install`

Download the FluidR3_GM SoundFont (148 MB) into cecilia's data directory. Playback uses it
automatically unless `audio.soundfont` is set to another file.
