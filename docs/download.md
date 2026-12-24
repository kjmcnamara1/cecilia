---
title: Download
hide:
  - toc
---

# Download cecilia

<p class="cc-release-line">
  Latest release: <strong>cecilia <span data-release="version">(see GitHub)</span></strong>,
  published <span data-release="date">recently</span>.
  <a data-release="notes" href="https://github.com/kjmcnamara1/cecilia/releases/latest">Release notes</a>
</p>

<div class="cc-quick">
  <p>On Linux and macOS, the install script downloads the right build, checks its SHA-256 sum, and installs without root:</p>
</div>

```sh
curl -fsSL https://github.com/kjmcnamara1/cecilia/releases/latest/download/install.sh | sh
```

Release binaries are unsigned, so macOS Gatekeeper and Windows SmartScreen will show a warning on
first launch. See [Install](INSTALL.md) for how to allow them.

<div class="cc-systems" markdown>

<section class="cc-system cc-system--linux" markdown>

## Linux

<table class="cc-files">
  <tbody>
    <tr data-asset-row><td><a data-asset="appimage" href="https://github.com/kjmcnamara1/cecilia/releases/latest">AppImage</a></td><td>Self-contained x86_64 binary: mark executable and run.</td><td data-asset-size="appimage"></td></tr>
    <tr data-asset-row><td><a data-asset="deb" href="https://github.com/kjmcnamara1/cecilia/releases/latest">.deb</a></td><td>Debian, Ubuntu, Mint: <code>sudo apt install ./cecilia-editor_*.deb</code></td><td data-asset-size="deb"></td></tr>
    <tr data-asset-row><td><a data-asset="rpm" href="https://github.com/kjmcnamara1/cecilia/releases/latest">.rpm</a></td><td>Fedora, openSUSE: <code>sudo dnf install ./cecilia-editor-*.rpm</code></td><td data-asset-size="rpm"></td></tr>
    <tr data-asset-row><td><a data-asset="flatpak" href="https://github.com/kjmcnamara1/cecilia/releases/latest">Flatpak</a></td><td><code>flatpak install --user cecilia-*.flatpak</code></td><td data-asset-size="flatpak"></td></tr>
    <tr data-asset-row><td><a data-asset="linux-tar" href="https://github.com/kjmcnamara1/cecilia/releases/latest">.tar.gz</a></td><td>Plain x86_64 binary archive.</td><td data-asset-size="linux-tar"></td></tr>
  </tbody>
</table>

| Package manager | Command |
| --------------- | ------- |
| Arch (AUR)      | `yay -S cecilia-bin` (or `cecilia` to build from source) |
| Nix             | `nix profile add github:kjmcnamara1/cecilia` |

</section>

<section class="cc-system cc-system--macos" markdown>

## macOS

<table class="cc-files">
  <tbody>
    <tr data-asset-row><td><a data-asset="dmg" href="https://github.com/kjmcnamara1/cecilia/releases/latest">Disk image (.dmg)</a></td><td>Universal build (Apple silicon and Intel): drag Cecilia to Applications.</td><td data-asset-size="dmg"></td></tr>
    <tr data-asset-row><td><a data-asset="mac-arm-tar" href="https://github.com/kjmcnamara1/cecilia/releases/latest">.tar.gz (Apple silicon)</a></td><td>Command-line binary only.</td><td data-asset-size="mac-arm-tar"></td></tr>
    <tr data-asset-row><td><a data-asset="mac-x64-tar" href="https://github.com/kjmcnamara1/cecilia/releases/latest">.tar.gz (Intel)</a></td><td>Command-line binary only.</td><td data-asset-size="mac-x64-tar"></td></tr>
  </tbody>
</table>

The install script above puts `Cecilia.app` in `~/Applications` and links `cecilia` onto your
`PATH`, avoiding the Gatekeeper warning.

</section>

<section class="cc-system cc-system--windows" markdown>

## Windows

<table class="cc-files">
  <tbody>
    <tr data-asset-row><td><a data-asset="win-setup" href="https://github.com/kjmcnamara1/cecilia/releases/latest">Installer (.exe)</a></td><td>Per-user installer with automatic updates.</td><td data-asset-size="win-setup"></td></tr>
    <tr data-asset-row><td><a data-asset="win-zip" href="https://github.com/kjmcnamara1/cecilia/releases/latest">.zip</a></td><td>Portable archive: unzip and run <code>cecilia.exe --gui</code>.</td><td data-asset-size="win-zip"></td></tr>
  </tbody>
</table>

Use Windows Terminal for the terminal UI.

</section>

</div>

## Cargo (any platform)

```sh
cargo binstall cecilia           # prebuilt release binary
cargo install --locked cecilia   # build from source
```

## Verify downloads

Checksums for every release file are published in
<a data-asset="sums" href="https://github.com/kjmcnamara1/cecilia/releases/latest">SHA256SUMS</a>.
On Linux, verify files in your download directory with
`sha256sum --check --ignore-missing SHA256SUMS`. Older releases are archived on the
[GitHub releases page](https://github.com/kjmcnamara1/cecilia/releases).
