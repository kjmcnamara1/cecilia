# Installing cecilia

Release binaries are published on the
[GitHub releases page](https://github.com/kjmcnamara1/cecilia/releases). For building from source,
see the [README](https://github.com/kjmcnamara1/cecilia#build-from-source).

| Platform | Method | Command |
| -------- | ------ | ------- |
| Linux / macOS | Install script | `curl -fsSL https://github.com/kjmcnamara1/cecilia/releases/latest/download/install.sh \| sh` |
| macOS | Disk image | Download `cecilia-vX.Y.Z-universal-apple-darwin.dmg` and drag to Applications |
| Linux | Flatpak | `flatpak install --user cecilia-vX.Y.Z.flatpak` (from the release) |
| Linux | AppImage | `chmod +x cecilia-vX.Y.Z-x86_64.AppImage && ./cecilia-vX.Y.Z-x86_64.AppImage` |
| Arch Linux | AUR | `yay -S cecilia` (source), `cecilia-bin` (binary), or `cecilia-git` |
| Debian / Ubuntu | `.deb` | `sudo apt install ./cecilia-editor_X.Y.Z_amd64.deb` |
| Fedora / openSUSE | `.rpm` | `sudo dnf install ./cecilia-editor-X.Y.Z-1.x86_64.rpm` |
| Nix / NixOS | Flake (source) | `nix profile add github:kjmcnamara1/cecilia` (see [Nix and NixOS](#nix-and-nixos)) |
| Windows | Installer / `.zip` | Run `cecilia-win-Setup.exe` or unzip the archive (see [Windows](#windows)) |
| Any | `cargo binstall` | `cargo binstall cecilia` |
| Any | `cargo install` | `cargo install --locked cecilia` |

Not available yet: Homebrew (cask/formula), Snap Store, Scoop, Winget, and Chocolatey.

Verify downloads against `SHA256SUMS` from the release. The macOS, Windows, Flatpak, and AppImage
packages are relatively new; please report issues on GitHub.

## Install script

```sh
curl -fsSL https://github.com/kjmcnamara1/cecilia/releases/latest/download/install.sh | sh
```

The script downloads the right build for your platform, verifies it against `SHA256SUMS`, and
installs without root:

- **Linux (x86_64):** installs the binary, desktop entry, icon, and MIME types under `~/.local`
  (override with `CECILIA_PREFIX`). Uninstall with `packaging/linux/uninstall.sh` from a source
  checkout or release archive.
- **macOS:** installs `Cecilia.app` in `~/Applications` (override with `CECILIA_APP_DIR`) and
  links `cecilia` into `~/.local/bin` (override with `CECILIA_BIN_DIR`). Because `curl` does not
  set a quarantine attribute, Gatekeeper will not block launch.
- **PATH setup:** if the `bin` directory is not on your `PATH`, the script appends one line
  (`# added by the cecilia installer`) to your shell startup file (`~/.zshrc`, `~/.bashrc` on
  Linux, `~/.bash_profile` on macOS, `~/.config/fish/conf.d/cecilia.fish`, or `~/.profile`). Set
  `CECILIA_NO_MODIFY_PATH=1` to skip this.
- **Pinning a version:** set `CECILIA_VERSION=0.46.0` to install a specific release.

Unsupported platforms are directed to `cargo binstall cecilia` or `cargo install`.

## macOS

Opening `Cecilia.app` launches the desktop window. The CLI binary inside it
(`Cecilia.app/Contents/MacOS/cecilia`, linked onto `PATH` by the install script) starts the
terminal UI unless you pass `--gui`. Open scores from the command line (`cecilia --gui song.gp5`)
or inside the app; double-clicking scores in Finder is not wired up yet.

The app is **unsigned and unnotarized**, so macOS Gatekeeper blocks `.dmg` downloads on first
launch. To allow it, either:

- right-click `Cecilia.app`, select **Open**, and confirm **Open**; or
- clear the quarantine flag: `xattr -dr com.apple.quarantine /Applications/Cecilia.app`.

The install script avoids this automatically. A Homebrew tap (`kjmcnamara1/cecilia`) is not
published yet.

When you first open the tuner, macOS prompts for microphone permission.

## Linux

- **Flatpak:** install `cecilia-vX.Y.Z.flatpak` from the release (app ID
  `io.github.kjmcnamara1.cecilia`). It can access your home directory, stores config in
  `~/.var/app/io.github.kjmcnamara1.cecilia/config/cecilia`, and downloads SoundFonts from
  `:soundfont-install` into `~/.var/app/io.github.kjmcnamara1.cecilia/data/cecilia/soundfonts`
  (custom SoundFonts must also live under your home directory). Flathub submission is planned.
- **Snap (not available yet):** `cecilia.gui` will launch the window and `cecilia` the terminal UI.
  Config will live in `~/snap/cecilia/current/.config/cecilia` and SoundFonts in
  `~/snap/cecilia/current/.local/share/cecilia/soundfonts`, with access limited to non-hidden files
  in your home directory.
- **AppImage:** runs directly without adding a menu entry (use an AppImage manager if you want
  one). Launching from a file manager opens the window; launching from a terminal without arguments
  opens the terminal UI.
- **Arch, Debian/Ubuntu, Fedora:** the AUR packages, `.deb`, and `.rpm` install the desktop entry,
  icon, and MIME types automatically.

The GUI loads Vulkan or OpenGL at runtime and falls back to the CPU renderer if no GPU driver is
available (see [Renderer selection](https://github.com/kjmcnamara1/cecilia#renderer-selection)).

## Nix and NixOS

The repository provides a Nix flake that builds cecilia from source (there is no binary cache, so
the first build takes a few minutes) and installs `cecilia`, `ceciliag`, the desktop entry, icon,
and MIME types. Enable flakes via `experimental-features = nix-command flakes` in
`~/.config/nix/nix.conf` (or `/etc/nix/nix.conf`), or pass
`--extra-experimental-features 'nix-command flakes'` on the command line.

Run without installing:

```sh
nix run github:kjmcnamara1/cecilia -- --gui song.gp5
```

### Non-NixOS Linux and macOS

```sh
nix profile add github:kjmcnamara1/cecilia            # latest main
nix profile add github:kjmcnamara1/cecilia/vX.Y.Z     # specific release tag
nix profile upgrade cecilia                           # update
nix profile remove cecilia
```

Older Nix versions use `nix profile install` instead of `add`.

Outside NixOS, Nix binaries cannot load host GPU drivers directly and fall back to nixpkgs' Mesa
(covering AMD, Intel, and software rendering). On proprietary NVIDIA drivers, wrap launch with
[nixGL](https://github.com/nix-community/nixGL) (`nixGL cecilia --gui`). For desktop menu
integration, ensure `~/.nix-profile/share` is in `XDG_DATA_DIRS`.

### NixOS

Add the flake input and install the package in your system configuration:

```nix
# flake.nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    cecilia.url = "github:kjmcnamara1/cecilia";   # or ".../cecilia/vX.Y.Z" for a release
    cecilia.inputs.nixpkgs.follows = "nixpkgs";   # build against your nixpkgs
  };

  outputs = { nixpkgs, cecilia, ... }: {
    nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        ./configuration.nix
        ({ pkgs, ... }: {
          environment.systemPackages = [
            cecilia.packages.${pkgs.stdenv.hostPlatform.system}.default
          ];
        })
      ];
    };
  };
}
```

Apply with `sudo nixos-rebuild switch`, and update with `nix flake update cecilia` followed by a
rebuild. The GUI requires `hardware.graphics.enable = true;` (enabled by default in desktop
environments), and audio uses ALSA (provided by PipeWire and PulseAudio).

For Home Manager, add the same package to `home.packages`.

### Development shell

Running `nix develop` in a checkout provides the Rust toolchain, clippy, rustfmt, mise, and all
system libraries needed for `cargo build`, `cargo test`, and `mise run ci`.

## Windows

- **Installer:** run `cecilia-win-Setup.exe` from the release for a per-user install that adds
  `cecilia` to your `PATH` and supports automatic updates.
- **Portable zip:** unzip the release archive and run `cecilia.exe --gui`.

Because the binaries are unsigned, Windows SmartScreen may warn on first run; click **More info**
and then **Run anyway**.

Scoop, Winget, and Chocolatey packages are not published yet (manifests live in `packaging/`). Use
Windows Terminal for the terminal UI.

## For maintainers

The release workflow builds all channels from a `vX.Y.Z` tag. See the "Releases" section of
`AGENTS.md` for required secrets and one-time channel setup (Homebrew tap, Snap Store registration,
Flathub).

A Flathub submission uses the manifest in `packaging/flatpak/` with the `dir` source replaced by:

```yaml
- type: git
  url: https://github.com/kjmcnamara1/cecilia.git
  tag: vX.Y.Z
  commit: <tag-commit-sha>
```

along with a `cargo-sources.json` generated via `flatpak-cargo-generator.py Cargo.lock`.
