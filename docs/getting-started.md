# Getting started

!!! warning "Pre-1.0 software"
    Until 1.0.0, key bindings, commands, options, and native file formats (`.ccc`, `.ccm`) may
    change between releases. Keep copies of important scores in a standard format (Guitar Pro,
    MusicXML, or GABC) and check the [changelog](changelog.md) before upgrading.

## 1. Install

On Linux and macOS, run the install script:

```sh
curl -fsSL https://github.com/kjmcnamara1/cecilia/releases/latest/download/install.sh | sh
```

It detects your platform, verifies the checksum, and installs without root. See
[Download](download.md) for standalone installers (including Windows) and [Install](INSTALL.md) for
package managers and building from source.

## 2. Open a score

cecilia has both a desktop GUI and a terminal UI, sharing the same key bindings:

```sh
cecilia --gui song.gp5      # desktop window
cecilia song.gp5            # terminal UI
cecilia                     # reopen the last workspace
```

On macOS, launch `Cecilia.app` for the desktop window.

Supported input formats include Guitar Pro 3–8 (`.gp3`, `.gp4`, `.gp5`, `.gpx`, `.gp`), MusicXML,
MIDI, and GABC chant. Inside cecilia, run `:open song.gp5` or press `Ctrl-o` to open the system
file picker.

## 3. Set up SoundFont audio

To use sampled instruments instead of the built-in synth, download FluidR3_GM (148 MB) once:

```text
:soundfont-install
```

Before you do, cecilia uses any SoundFont found in standard system directories, falling back to its
built-in synth.

## 4. Navigate and play

`Space` is the *leader* key used as a prefix for many shortcuts.

| Keys                            | Action                                                              |
| ------------------------------- | ------------------------------------------------------------------- |
| `h` `j` `k` `l`                 | Move by beat and string (`j` / `k` move by staff line in notation)  |
| `w` `b`, `{` `}`                | Next / previous note; previous / next bar                           |
| `J` `K`                         | Next / previous track                                               |
| `Space Space`, `Space s`        | Play / pause, stop                                                  |
| `Space v`                       | Cycle page, vertical, and horizontal layouts                        |
| `Space T`, `Space F`, `Space K` | Toggle tracks panel, fretboard, or piano                            |
| `Ctrl-=` `Ctrl--`               | Zoom in / out                                                       |
| `<C-w>s` `<C-w>v`               | Split the pane horizontally / vertically                            |
| `F1` or `Space ?`               | Search all key bindings                                             |

In the GUI, you can also click anywhere on the score to move the cursor.

## 5. Edit and save

| Keys     | Action                                                |
| -------- | ----------------------------------------------------- |
| `i`      | Enter Insert mode (type fret numbers; `Esc` to exit)  |
| `u`, `U` | Undo / redo (`g-` and `g+` traverse the undo tree)    |
| `:`      | Open the command line (e.g. `:w song.gp5`, `:q`)      |

Saving to `.gp5`, `.gpx`, or `.gp` exports Guitar Pro; `.musicxml`, `.mid`, and `.gabc` are also
supported.

## Next steps

- [Playing along](playing-along.md): sync recordings, loop passages, and adjust tempo or pitch.
- [Chant](CHANT.md): edit Gregorian chant in square notation.
- [Key bindings](keymap.md) and [Commands](COMMANDS.md): full editor reference.
- [Configuration](configuration.md): themes, options, and custom keymaps.
