---
title: Try it
hide:
  - navigation
  - toc
---

# Try cecilia in your browser

This is cecilia itself, compiled to WebAssembly. Click **New Score** to start writing, or drop
a score on it. Click in it first, so that it gets your keys. The [desktop app](download.md) is
faster: it draws with your graphics card, which this version does not.

<iframe class="cc-app" src="app/" title="cecilia, running in this page" allow="autoplay; fullscreen"></iframe>

<p><a href="app/" target="_blank" rel="noopener">Open it in a tab of its own</a></p>

It is the same window interface as the desktop app, so the [key bindings](keymap.md) and
[commands](COMMANDS.md) work the same.

- Open a score by dropping a file on the page, or press `o` (or click the folder icon) and
  pick one. Guitar Pro, MusicXML, MIDI, GABC and cecilia files all open.
- Nothing leaves your computer: the file is read by the page and never uploaded.
- `?file=URL` opens a score served from the same site, for example in a link.

What is missing compared with the desktop app:

- Nothing is saved: there are no files, config or workspaces to keep. Reloading starts over.
- No soundfont download, so playback uses the built-in synth.
- Changing the playback speed also changes the pitch.
- No microphone, so the tuner does not work.

It needs a current Chrome, Firefox or Safari. For anything beyond a try-out, use the
[desktop app](download.md).
