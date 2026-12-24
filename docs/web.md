---
title: Try it
hide:
  - navigation
  - toc
---

# Try cecilia in your browser

This is the WebAssembly build of cecilia. Click **New Score** to start writing, or drop a score onto
the canvas. Click inside the frame to send keyboard input to it. For full speed, use the
[desktop app](download.md), which renders on the GPU instead of the CPU.

<iframe class="cc-app" src="app/" title="cecilia running in the browser" allow="autoplay; fullscreen"></iframe>

<p><a href="app/" target="_blank" rel="noopener">Open in a new tab</a></p>

The browser build uses the same GUI, [key bindings](keymap.md), and [commands](COMMANDS.md) as the
desktop app.

- **Opening scores:** drop a Guitar Pro, MusicXML, MIDI, GABC, or cecilia file onto the page, or
  press `o` (or click the folder icon). Files stay local in your browser and are never uploaded.
- **Saving scores:** `:w`, `:save-as`, `Ctrl-s`, or the Save button downloads the score (defaulting
  to `.ccm` / `.ccc`; pass a filename like `:w song.gp5` to pick a name and format).
- **Direct links:** pass `?file=URL` to load a score hosted on the same origin.

## Browser limitations

- **No local storage:** config and workspaces are not persisted, and unsaved changes are lost on
  reload (use `:w` to download your score).
- **Built-in synth only:** SoundFont downloads are disabled.
- **Pitch follows speed:** changing playback speed also shifts pitch.
- **No tuner:** microphone input is not available in the browser build.

Requires a current version of Chrome, Firefox, or Safari. For regular use, install the
[desktop app](download.md).
