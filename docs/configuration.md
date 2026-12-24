# Configuration

cecilia loads a TOML configuration file at startup and reloads it automatically when you save
changes.

| Platform | Path |
| -------- | ---- |
| Linux    | `~/.config/cecilia/config.toml` (or `$XDG_CONFIG_HOME/cecilia/`) |
| macOS    | `~/Library/Application Support/cecilia/config.toml` |
| Windows  | `%APPDATA%\cecilia\config\config.toml` |

Pass `--config FILE` to load a different file. Flatpak and Snap builds store their configuration
inside their sandbox (see [Linux install paths](INSTALL.md#linux)).

## Setting options

Every setting (except keymaps) is an *option* addressed by its dotted path, such as `ui.tab_width`:

- **In `config.toml`:** under its section table (`[ui]`, then `tab_width = 3`).
- **For the current session:** run `:set ui.tab_width 3` (`:get ui.tab_width` prints the value;
  `:set ui.tab_width default` resets it).
- **From the command line:** pass `-o ui.tab_width=3` (for example,
  `cecilia -o ui.tab_width=3 song.gp5`).

See [Options](OPTIONS.md) for every option's type, default, and description.

## Themes

cecilia includes 15 built-in themes, including `dark`, `light`, `nord`, `gruvbox`, Solarized,
Catppuccin, and the `cecilia` variants (`cecilia`, `cecilia-dark`, `cecilia-light`). Preview one
with `:set theme.preset nord`, and make it permanent by setting `preset = "nord"` under `[theme]`
in `config.toml`. You can override individual colors in the same table or point `theme.file` at a
separate theme file.

## Key bindings

Keymaps are configured per mode (`[keymap.normal]`, `[keymap.insert]`, and so on) and map key
sequences to commands. See [Key bindings](keymap.md) for defaults and overrides, and
[Commands](COMMANDS.md) for the full list of bindable commands.

## SoundFonts

Run `:soundfont-install` (or `cecilia soundfont install`) to download the MIT-licensed FluidR3_GM
General MIDI SoundFont (148 MB) into cecilia's data directory. To use a different `.sf2` file
(such as GeneralUser GS), set `audio.soundfont`—it always takes precedence. If neither is present,
cecilia checks standard system SoundFont directories before falling back to its built-in synth.

## Full example config

Below is `docs/config.example.toml` from the repository with every section and default value. Copy
only the settings you want to change.

```toml
--8<-- "docs/config.example.toml"
```
