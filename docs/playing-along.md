# Playing along

cecilia can play a score alongside a real audio recording so you can practice with the track instead
of MIDI alone. Sync the recording once, then loop passages, slow down, or transpose while keeping
both in lockstep.

![The waveform strip under a score, with sync points](assets/site/play-along.png)

## 1. Attach a recording

Open a score and attach an MP3, M4A/AAC, FLAC, OGG, or WAV file:

```text
:audio recording.mp3
```

If you omit the filename, cecilia picks the closest name match beside the score or in an adjacent
`mp3/` or `audio/` directory. Guitar Pro 7 and 8 files with embedded audio load their recording
automatically.

## 2. Sync it to the score

To keep playback aligned, cecilia needs to know where each bar starts in the recording. Press `S`
(or run `:sync`) to enter **Sync mode**, which opens the waveform pane with sync markers.

- **Tap beats in:** press `Space` to play and `Enter` on each beat as you hear it. The cursor
  advances after each tap; press `u` to undo the last tap.
- **Auto-detect beats:** tap the first downbeat, then run `:sync-detect` to fill in the rest with
  beat detection. You can adjust any point afterward.
- **Fine-tune:** press `[` or `]` to nudge the current sync point by 10 ms, or `{` and `}` for
  50 ms.

Press `Esc` to exit Sync mode. Sync points are saved with the score (per beat in `.ccc` / `.ccm`,
and per bar in Guitar Pro files).

## 3. Practice controls

| Keys / command        | Action                                                             |
| --------------------- | ------------------------------------------------------------------ |
| `Space Space`         | Play / pause                                                       |
| `Space l`             | Toggle loop on the selected bars (or the current bar)              |
| `:loop 9 16`          | Loop bars 9 through 16                                             |
| `Space -` / `Space =` | Decrease / increase speed by 5% without changing pitch             |
| `:trainer 60 100 5`   | Speed trainer: start at 60%, increase by 5% each loop up to 100%   |
| `:pitch -2`           | Shift the recording down two semitones without changing tempo      |
| `Space a`             | Cycle mix: recording + MIDI, recording only, or MIDI only          |
| `Space m`, `Space c`  | Toggle metronome or count-in                                       |
| `:volume audio 80`    | Set recording volume (also `midi`, `metronome`, `master`)          |

The [tracks panel](keymap.md) (`Space T`) includes a row for the recording with its own volume,
mute, and solo controls, so you can mute the MIDI part you are playing while keeping the rest.

## Chant recordings

Chant scores sync by syllable (or note) rather than by beat. Running `:sync-detect` on a chant
aligns the chant's notes to the sung pitches in the recording. See the [Chant guide](CHANT.md).

## Exporting mixed audio

To render the score mixed with its attached recording:

```sh
cecilia convert song.gp song.flac
```
