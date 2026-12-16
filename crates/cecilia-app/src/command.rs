//! Commands: the single vocabulary shared by keymaps, the `:` command line and frontends.

use std::path::PathBuf;

/// A size given as `N` (to N) or `+N` / `-N` (by N).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amount {
    To(u32),
    By(i32),
}

impl Amount {
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_end_matches('%');
        if let Some(d) = s.strip_prefix('+') {
            return d.parse().ok().map(Amount::By);
        }
        if s.starts_with('-') {
            return s.parse().ok().map(Amount::By);
        }
        s.parse().ok().map(Amount::To)
    }

    /// The new size from the current one.
    pub fn apply(self, now: i64) -> i64 {
        match self {
            Amount::To(n) => n as i64,
            Amount::By(d) => now + d as i64,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Down,
    Up,
    Right,
}

/// Operators that act on a motion or selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operator {
    Delete,
    /// Yanks the notes only: lyrics are left behind.
    Yank,
    /// Yanks the notes and their lyrics.
    YankLyrics,
    Change,
}

impl Operator {
    pub fn is_yank(self) -> bool {
        matches!(self, Self::Yank | Self::YankLyrics)
    }
}

/// Where `i`, `a`, `I` and `A` put the beat they start typing into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeatAt {
    /// Before the cursor beat.
    Before,
    /// After the cursor beat.
    After,
    /// At the start of the bar.
    BarStart,
    /// At the end of the bar.
    BarEnd,
}

/// What `:notify` gives: the message, and optionally a subject, a timeout in seconds (0: stays),
/// whether it is an error, and an icon.
#[derive(Debug, Clone, PartialEq)]
pub struct NotifyArgs {
    pub message: String,
    pub subject: Option<String>,
    pub timeout: Option<f64>,
    pub error: Option<bool>,
    pub icon: Option<crate::notify::NoticeIcon>,
}

/// Splits `:notify`'s arguments into words; quotes (`"` or `'`) group words with spaces.
fn split_words(s: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut any = false;
    for c in s.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"' | '\'') => {
                quote = Some(c);
                any = true;
            }
            (None, c) if c.is_whitespace() => {
                if any || !cur.is_empty() {
                    words.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if quote.is_some() {
        return Err("notify: unclosed quote".into());
    }
    if any || !cur.is_empty() {
        words.push(cur);
    }
    Ok(words)
}

/// `notify [-s SUBJECT] [-t SECONDS] [-u info|error] [-i ICON] MESSAGE...`
fn parse_notify(arg: Option<&str>) -> Result<Command, String> {
    let usage = "notify: expected [-s SUBJECT] [-t SECONDS] [-u info|error] [-i ICON] MESSAGE";
    let words = split_words(arg.ok_or(usage)?)?;
    let mut a = NotifyArgs {
        message: String::new(),
        subject: None,
        timeout: None,
        error: None,
        icon: None,
    };
    let mut i = 0;
    while i < words.len() {
        let flag = words[i].as_str();
        if !matches!(
            flag,
            "-s" | "--subject" | "-t" | "--timeout" | "-u" | "--urgency" | "-i" | "--icon"
        ) {
            break;
        }
        let v = words
            .get(i + 1)
            .ok_or(format!("notify: {flag} needs a value"))?;
        if matches!(flag, "-s" | "--subject") {
            a.subject = Some(v.clone());
        } else if matches!(flag, "-t" | "--timeout") {
            a.timeout = Some(
                v.parse::<f64>()
                    .ok()
                    .filter(|t| t.is_finite() && *t >= 0.0)
                    .ok_or(format!("notify: '{v}' is not a number of seconds"))?,
            );
        } else if matches!(flag, "-u" | "--urgency") {
            if !matches!(v.as_str(), "info" | "normal" | "low" | "error" | "critical") {
                return Err(format!("notify: urgency is info or error, not '{v}'"));
            }
            a.error = Some(matches!(v.as_str(), "error" | "critical"));
        } else {
            a.icon = Some(crate::notify::NoticeIcon::parse(v).ok_or(format!(
                "notify: icon is one of {}",
                crate::notify::NoticeIcon::NAMES.join(", ")
            ))?);
        }
        i += 2;
    }
    a.message = words[i..].join(" ");
    if a.message.is_empty() {
        return Err(usage.into());
    }
    Ok(Command::Notify(a))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    // Editing
    /// Insert mode where Insert mode was last left (`gi`).
    InsertLast,
    /// Reselect the last Visual selection (`gv`).
    VisualReselect,
    /// In Visual mode: the cursor goes to the other end of the selection (`o`).
    VisualOtherEnd,
    /// A new rest beat at the place, then insert mode.
    InsertBeat(BeatAt),
    /// Visual mode: a beat before / after the selection, then insert mode.
    VisualInsert {
        after: bool,
    },
    /// Insert mode: put a note at the cursor (a fret is already in) and move to the next beat.
    InsertEnter,
    DeleteNote,
    /// Delete the whole beat under the cursor (no rest left behind).
    DeleteBeat,
    /// Redraws the barlines of the cursor voice to match the time signatures: notes move
    /// between bars (the whole score, or the Visual selection), splitting and tying where needed.
    Reflow,
    Operator(Operator),
    Put {
        before: bool,
    },
    Undo,
    Redo,
    UndoOlder,
    UndoNewer,
    Repeat,
    RecordMacro,
    PlayMacro,
    Register,
    Visual {
        bars: bool,
    },
    BarInsert {
        after: bool,
    },
    /// A new bar before / after the cursor bar, then insert mode (`O`, `o`).
    BarOpen {
        after: bool,
    },
    BarDelete,
    DurationLonger,
    DurationShorter,
    /// Note value by denominator (1 = whole ... 64).
    Duration(u32),
    Dot,
    Tuplet(u8),
    PitchUp,
    PitchDown,
    OctaveUp,
    OctaveDown,
    Rest,
    Toggle(String),
    /// Insert mode: next beat, appending one at the end of the bar.
    InsertNext,
    /// Insert a new beat after the cursor.
    BeatNew,
    /// Set the cursor note's pitch ("C#4" or a MIDI number).
    Note(String),
    Time(u8, u8),
    /// Key signature from the cursor bar: sharps (positive) or flats (negative), and whether
    /// it is minor (`None` keeps the bar's mode).
    Key(i8, Option<bool>),
    /// Toggle free time on the cursor bar.
    FreeTime,
    /// Toggle a double bar line at the end of the cursor bar.
    DoubleBar,
    /// Repeat the previous bar (`Some(1)`) or two bars (`Some(2)`) with a repeat sign, or
    /// (`None`) turn the sign off.
    BarRepeat(Option<u8>),
    /// The alternate endings (bit mask, bit 0 = 1st ending) the cursor bar belongs to; 0 clears.
    Ending(u8),
    /// Toggle a direction (D.C., D.S., Fine, Coda …) over the cursor bar.
    DirectionMark(cecilia_core::Direction),
    /// Louder (`+N`) or softer (`-N`) by dynamic steps: the cursor note, or every note of the
    /// Visual selection.
    DynamicStep(i32),
    /// A double dot on the cursor beat (toggles).
    DoubleDot,
    /// Beaming override of the cursor beat or the selection.
    Beams(cecilia_core::BeamMode),
    /// Stem direction of the cursor beat or the selection.
    Stems(cecilia_core::StemDir),
    Tempo(u32),
    RepeatStart,
    RepeatEnd(Option<u8>),
    Section(Option<String>),
    /// Move to the next / previous bar that starts a section (`]s`, `[s`).
    SectionNext,
    SectionPrev,
    Text(Option<String>),
    Tuning(String),
    Capo(u8),
    Refinger,
    Transpose(i32),
    TrackAdd(String),
    TrackDelete,
    /// Show the cursor's staff in another notation: `standard [clef]`, `tab` or `slash`. The
    /// notes stay the same.
    Notation(String),
    /// Add a staff at the bottom of the cursor's track (standard when not given).
    StaffAdd(Option<String>),
    /// Remove a staff of the cursor's track (1 = top; the cursor's when not given).
    StaffRemove(Option<usize>),
    /// Move the cursor's staff to a position (1 = top) or by `+N` / `-N`.
    StaffMove(String),
    /// On a standard staff: the note of this letter (`c` … `b`) nearest the cursor.
    NoteLetter(char),
    /// On a standard staff: the cursor note sharp (+1), flat (-1) or natural (0).
    Accidental(i32),
    /// On a slash staff: a slash at the cursor beat.
    Slash,
    /// On chant: toggles a GABC modifier of the cursor note (`v`, `s`, `~`, `.`, `_`, `'`, `-` …).
    ChantMod(String),
    /// On chant: a division (`,` `;` `:`; `:` again makes `::`) after the cursor syllable.
    ChantBar(String),
    /// On chant: a new note after the cursor note, in the same neume.
    ChantAppend,
    /// On chant: a new note after the cursor note, starting a new neume.
    ChantBreak,
    /// On chant: a new syllable after the cursor syllable.
    ChantSyllable,
    /// On chant: the selected syllables (the cursor one and the next without a selection)
    /// become one, with the notes in the first.
    ChantJoin,
    /// On chant: the syllable splits after the cursor note (after each selected note).
    ChantSplit,
    /// On chant: the separator (`/` or `!`) after the cursor note goes in or out.
    ChantSeparator(String),
    /// On chant: the cursor note becomes a custos.
    ChantCustos,
    /// On chant: the text of the syllables of the Visual selection (else the cursor syllable)
    /// is deleted; the notes stay.
    LyricsDelete,
    /// On chant: the notes move this many syllables on (back when negative) among the syllables
    /// of the Visual selection (else from the cursor syllable to the end), the lyrics staying.
    LyricsShift(isize),
    /// On chant: `<tag>` markup (i b ul sc c tt e alt) around the cursor syllable's text goes
    /// in or out.
    ChantMarkup(String),
    /// On chant: a forced line break (`z`) or one that does not stretch the line (`Z`) after the
    /// cursor syllable goes in or out.
    ChantLineBreak(String),
    /// On chant: gives the cursor note a head by name (`virga`, `quilisma` …); again takes it off.
    ChantShape(String),
    /// On chant: a division after the cursor syllable (`,` `;` `:` `::` `;3` …); again takes it off.
    ChantDivision(String),
    /// On chant: a flat or natural before the cursor note; again takes it off.
    ChantAlter(String),
    /// On chant: a liquescence (`deminutus`, `ascendens`, `descendens`) on the cursor note.
    ChantLiquescence(String),
    /// On chant: the mora, the horizontal episema or the ictus of the cursor note.
    ChantMora,
    ChantEpisema,
    ChantIctus,
    /// On chant: adds a symbol (`*`, `†`, `℣` …) to the text of the cursor syllable.
    ChantSymbol(String),
    /// Says whether this is a modern or a chant score and which command converts it.
    ScoreKind,
    New,
    /// A new empty chant score (`:new chant`).
    NewChant,
    Voice(usize),
    /// Edit the next / previous voice of the bar (going round, with one more to create).
    VoiceNext,
    VoicePrev,
    /// Playback speed in percent.
    Speed(u32),
    // Play-along
    /// Attach an audio file (None = best match next to the score; "off" detaches).
    Audio(Option<String>),
    /// Mixer source: "both", "audio" or "midi" (None cycles).
    MixMode(Option<String>),
    Metronome,
    CountIn,
    /// Change playback speed by percentage points.
    SpeedStep(i32),
    /// Loop the visual selection or current bar (toggles off when looping).
    LoopToggle,
    /// Loop bars (1-based, inclusive), or None to stop looping.
    Loop(Option<(usize, usize)>),
    /// Speed trainer: start %, target %, step %.
    Trainer(Option<(u32, u32, u32)>),
    /// Pitch-shift the audio track (semitones).
    AudioPitch(f32),
    /// Start (or stop) tapping sync points from the cursor bar.
    Sync,
    SyncTap,
    SyncClear,
    SyncDetect,
    /// Chant: what one tap syncs, a syllable or a note.
    SyncUnit(crate::chantsync::SyncUnit),
    /// Chant: take back the last tap.
    SyncUndo,
    /// Take the sync point of the cursor (or of the selection) away.
    SyncRemove,
    /// Chant: sync the cursor note at the playhead.
    SyncHere,
    /// Chant: move the sync point under the cursor by this many milliseconds.
    SyncNudge(i32),
    /// Toggle the waveform strip of the focused pane.
    Waveform,
    /// The window-wide waveform bar: on, off, or toggle (None).
    /// Show or hide the audio (waveform) pane.
    AudioPane(Option<bool>),
    /// Design mode and the manual page-layout commands.
    Design(crate::design::DesignCmd),
    /// Level of "midi", "audio" or "metronome" in percent.
    Volume(String, u32),
    /// Mute / solo a track (the cursor's when not given), the audio track or the synth master
    /// (all synth tracks).
    Mute(Option<Strip>),
    Solo(Option<Strip>),
    /// Show or hide the tracks panel (no argument: toggle).
    Tracks(Option<bool>),
    /// Move the shown file's tab in the tabline: to position N, or by +N / -N.
    BufferMove(Amount),
    /// Show or hide the fretboard / piano panel (no argument: toggle).
    Fretboard(Option<bool>),
    Piano(Option<bool>),
    /// Show or hide the tuner (it listens to the default audio input while shown).
    Tuner(Option<bool>),
    /// Show or hide the toolbar (no argument: toggle).
    Toolbar(Option<bool>),
    /// Download the FluidR3_GM SoundFont into cecilia's soundfonts folder (`force`: even if it
    /// is there).
    SoundfontInstall {
        force: bool,
    },
    /// `:set NAME [VALUE]`: change an option for this session (no value or `default`:
    /// reset to the default).
    Set(String, Option<String>),
    /// `:get NAME`: show an option's value.
    Get(String),
    /// Show or hide the properties pane (no argument: toggle).
    Properties(Option<bool>),
    /// Focus the properties pane, or give the focus back to the score.
    PropertiesFocus,
    /// Jump from the cursor note of a chant score to the same GABC, selected in the lyrics text
    /// area.
    LyricsSelect,
    /// On chant: Insert mode where the keys type the cursor syllable's text (`<Esc>` leaves).
    LyricMode,
    /// On chant: Insert mode where entering notes only changes the notes there.
    ReplaceMode,
    /// Show or hide the editing palette (no argument: toggle).
    Palette(Option<bool>),
    /// Focus the palette, or give the focus back to the score.
    PaletteFocus,
    /// In the palette: select the next / previous row, apply the selected item, or fold /
    /// unfold (`Some`) or toggle the selected section.
    PaletteDown,
    PaletteFirst,
    PaletteLast,
    PaletteUp,
    PaletteLeft,
    PaletteRight,
    PaletteActivate,
    PaletteFold(Option<bool>),
    /// Set the dynamic (`ppp` … `fff`) of the note under the cursor.
    Dynamic(String),
    /// In the properties pane: select the row below / above.
    PropertiesDown,
    PropertiesUp,
    PropertiesFirst,
    PropertiesCenter,
    PropertiesLast,
    /// Show a tab of the properties pane: `score`, `tracks` or `lyrics`; none for the next.
    PropertiesTab(Option<crate::properties::PropTab>),
    PropertiesTabPrev,
    /// Edit the selected property (a header: fold its section).
    PropertiesEdit,
    /// Fold or unfold the selected property's section.
    /// Folds (`Some(true)`), unfolds (`Some(false)`) or toggles the selected section.
    PropertiesFold(Option<bool>),
    /// Clear the selected property (a verse's syllables, a track's own color).
    PropertiesClear,
    /// The properties pane's search: 0 opens the field, 1 / -1 jump to the next / previous match
    /// of the `/` register.
    PropertiesSearch(isize),
    /// The palette's search, as the properties pane's: 0 opens the field, 1 / -1 jump to the
    /// next / previous match of the `/` register.
    PaletteSearch(isize),
    /// Sets a switch off (-1) or on (+1), or moves a choice to the previous or next one.
    PropertiesStep(isize),
    /// Clears the selected property's text and edits it.
    PropertiesChange,
    /// Moves the selected staff down (+1) or up (-1) among the track's staves.
    PropertiesStaffMove(isize),
    /// On a staff row: selects the notation box (-1) or the clef box (+1).
    PropertiesBox(isize),
    /// Focus the tracks panel, or give the focus back to the score.
    TracksFocus,
    /// In the tracks panel: select the row below / above (tracks, the audio track, the master).
    TracksDown,
    TracksUp,
    /// In the tracks panel: show the selected track in the pane.
    TracksOpen,
    /// Rename a track: `NAME [n]` (the cursor's track without a number).
    TrackRename(String),
    /// Rename the tracks pane's selected track (or the cursor's) in place.
    TrackRenameStart,
    /// Set a track's instrument: `PROGRAM [n]` (General MIDI 1–128, or `drums`); without an
    /// argument, a picker of instruments.
    TrackInstrument(Option<String>),
    /// Volume of the cursor's track.
    TrackVolume(crate::tracks::VolumeChange),
    /// Color of the cursor's track in the tracks panel: `#rrggbb`, `off`, or none for the
    /// next color of the theme's palette.
    TrackColor(Option<String>),
    /// Lyrics from the cursor on, in lyrics (`\n` a line break): added to the track's lyrics
    /// text after an anchor at the cursor (`(bar:beat)`), as if typed in the lyrics pane.
    Lyrics(String),
    /// Remove a verse row of lyrics from the cursor track (all lyrics without a number).
    LyricsClear(Option<usize>),
    /// Save the session as a workspace under a name (the active one without); `!` overwrites an
    /// existing workspace of that name.
    WorkspaceSave(Option<String>, bool),
    /// Save the current workspace and switch to another, created if new (`!` skips the save and
    /// discards unsaved changes).
    WorkspaceOpen(String, bool),
    /// Delete a workspace (the active one without a name); `!` skips the confirmation.
    WorkspaceDelete(Option<String>, bool),
    /// Set a mark: await its letter (`` ` ``).
    SetMark,
    /// Jump to a mark: await its letter (`'`, to its exact position).
    JumpMark,
    /// Jump to a mark's exact position (`:goto-mark a`).
    GotoMark(char),
    /// Play the macro in a register (`:run-macro a`).
    RunMacro(char),
    /// Set mark `name` at the cursor (`:mark a`).
    Mark(char),
    /// Delete marks by letter, or all lowercase ones of the file (`:delmarks!`).
    DeleteMarks(Option<String>),
    /// Open a picker: buffers, views or workspaces.
    Pick(crate::picker::PickerKind),
    /// Show the cursor syllable as GABC, or replace it (`Glo(fg)`, or just notes `fgh`).
    Gabc(Option<String>),
    /// Chant rhythm: "equalist" or "solesmes" (None shows it).
    Interpretation(Option<String>),
    /// Clef of the cursor's staff, by its notation: `treble`, `bass`, `grand [split]` or `neutral`
    /// (standard); a chant track takes `c1`–`c4`, `f1`–`f4` or those with a `b` (`cb3`, `fb2`).
    Clef(String),
    /// Initial clef of a chant track (`c4`, `cb3`, `f3`; line 1–4, optional flat `b`); notes keep their staff positions.
    ChantClef(String),
    /// Attach lyrics to the cursor's staff: `above` or `below`, optionally `TRACK`; `none`
    /// detaches them.
    LyricsAttach(String),
    /// Turn a chant track into an ordinary staff track (its transcription).
    ChantToModern,
    /// Open the cursor track's melody as chant in a new buffer.
    ModernToChant,
    BeatNext,
    BeatPrev,
    StringDown,
    StringUp,
    /// Cursor to the next / previous staff of the track, keeping to the beat.
    StaffNext,
    StaffPrev,
    NoteNext,
    NotePrev,
    /// Next note on the cursor's row (string, line or space) that is not tied from the last
    /// one (`w`); the end of its tie, or of the next note's tie (`e`); the start of the tie
    /// the cursor is in, or of the previous note's (`b`).
    RowNext,
    RowEnd,
    RowPrev,
    /// First / last beat of the bar with a note (`^`, `$`).
    BarFirstNote,
    BarLastNote,
    BarNext,
    BarPrev,
    BarStart,
    BarEnd,
    /// Go to the first bar, or to bar `count` when a count is given.
    GotoFirst,
    /// Go to the last bar, or to bar `count` when a count is given.
    GotoLast,
    GotoBar(usize),
    /// A bar (from 1) and a beat number in it (from 1, with fraction): `:5:3.5`.
    GotoPos(usize, f64),
    TrackNext,
    TrackPrev,
    Track(usize),
    PageDown,
    PageUp,
    PlayToggle,
    Play,
    Pause,
    Stop,
    Split,
    /// Height (stacked) or width (side by side) of the focused pane, in percent of its split;
    /// in the tracks panel, the rows it shows.
    Resize(crate::layout::Axis, Amount),
    /// Every pane of the view the same size.
    ResizeEqual,
    /// Show the focused pane alone, or the view's panes again.
    Maximize,
    /// Rows of the tracks panel.
    TracksResize(Amount),
    /// Height of the waveform strips and bar, in pixels.
    WaveformResize(Amount),
    VSplit,
    Focus(Direction),
    /// Focus the next / previous pane of the view in layout order (`<C-w>w`, `<C-w>W`).
    FocusCycle(bool),
    /// Focus the previously focused pane (`<C-w>p`).
    FocusLast,
    /// Move the focused pane to the far side of the view, spanning it (`<C-w>H J K L`).
    PaneMove(Direction),
    /// Swap the focused pane with the next one of its split (`<C-w>x`).
    PaneExchange,
    /// Rotate the panes of the focused pane's split on, or back (`<C-w>r`, `<C-w>R`).
    PaneRotate(bool),
    ClosePane,
    ViewNext,
    ViewPrev,
    /// Go to view number (1-based).
    ViewGoto(usize),
    /// A new view (`tabline.new_view` says what it starts with), optionally opening a file.
    ViewNew(Option<PathBuf>),
    /// Close the active view (true: discard unsaved changes of buffers only it had).
    ViewClose(bool),
    ViewRename(Option<String>),
    BufferNext,
    BufferPrev,
    /// Back to the buffer the pane showed before this one (vim's alternate buffer).
    BufferAlternate,
    /// Show the buffer of bufferline tab number (1-based).
    BufferGoto(usize),
    /// Close a bufferline tab (number, or the focused pane's buffer); true discards changes.
    BufferClose(Option<usize>, bool),
    Edit(PathBuf),
    /// Choose files to open in the system file picker.
    OpenDialog,
    /// Write the buffer, to its own file or (exporting) to another path.
    Write(Option<PathBuf>),
    /// `:write! FILE` / `:save-as! FILE`: save as FILE even if that file already exists.
    WriteOver(PathBuf),
    /// Write the buffer to a new file and make that its file (`:save-as`); without a path, ask
    /// in the system file dialog.
    SaveAs(Option<PathBuf>),
    /// Write every changed file (`:wall`).
    WriteAll,
    /// Write every changed file, then quit (`:write-quit`).
    WriteQuit,
    /// Quit cecilia; refused while files have unsaved changes unless forced.
    Quit {
        force: bool,
    },
    /// Restore the buffer from its swap file (or open the given one); `!` even if another cecilia owns it.
    Recover(Option<PathBuf>, bool),
    /// Delete the buffer's swap file.
    SwapDiscard,
    /// Dismisses the notification cards on screen.
    NotifyDismiss,
    /// `:update`: looks for a newer release now (and installs it where cecilia updates itself).
    Update,
    /// `:notify`: raises a notification.
    Notify(NotifyArgs),
    /// Shows a notification of the history in a popup (by its key).
    NotifyView(u64),
    Source,
    CommandMode,
    Normal,
    Help,
    /// Score view layout: "page", "vertical" or "horizontal"; None cycles.
    Layout(Option<String>),
    /// Scroll the view so the cursor sits in the middle, at the top or at the bottom.
    ScrollCursor(crate::app::ScrollTo),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Nop,
}

/// A row of the mixer: a track (0-based), the audio track or the synth master.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strip {
    Track(usize),
    Audio,
    Master,
}

impl Strip {
    /// `3` (a track number), `audio` or `master`.
    pub fn parse(s: &str) -> Result<Strip, String> {
        match s.trim() {
            "audio" => Ok(Strip::Audio),
            "master" => Ok(Strip::Master),
            n => n
                .parse::<usize>()
                .ok()
                .filter(|&n| n > 0)
                .map(|n| Strip::Track(n - 1))
                .ok_or_else(|| format!("'{n}' is not a track number, audio or master")),
        }
    }
}

impl Command {
    /// Parses a command as written in keymaps (`bar-next`, `goto-bar 3`) or on the command line
    /// (`e file.gp5`, `q!`, `12`).
    pub fn parse(input: &str) -> Result<Command, String> {
        let input = input.trim().trim_start_matches(':').trim();
        if input.is_empty() {
            return Ok(Command::Nop);
        }
        if let Ok(n) = input.parse::<usize>() {
            return Ok(Command::GotoBar(n));
        }
        if let Some((bar, pos)) = cecilia_core::position::parse_position(input) {
            return Ok(Command::GotoPos(bar + 1, pos));
        }
        let (name, arg) = match input.split_once(char::is_whitespace) {
            Some((n, a)) => (n, Some(a.trim()).filter(|a| !a.is_empty())),
            None => (input, None),
        };
        let number = |what: &str| -> Result<usize, String> {
            arg.ok_or_else(|| format!("{name}: missing {what}"))?
                .parse::<usize>()
                .map_err(|_| format!("{name}: invalid {what}"))
        };
        let path = || -> Result<PathBuf, String> {
            arg.map(expand_tilde)
                .ok_or_else(|| format!("{name}: missing file name"))
        };
        use Command::*;
        Ok(match name {
            "beat-next" => BeatNext,
            "beat-prev" => BeatPrev,
            "string-down" => StringDown,
            "string-up" => StringUp,
            "staff-next" => StaffNext,
            "staff-prev" => StaffPrev,
            "note-next" => NoteNext,
            "note-prev" => NotePrev,
            "note-row-next" => RowNext,
            "note-row-end" => RowEnd,
            "note-row-prev" => RowPrev,
            "bar-first-note" => BarFirstNote,
            "bar-last-note" => BarLastNote,
            "bar-next" => BarNext,
            "bar-prev" => BarPrev,
            "bar-start" => BarStart,
            "bar-end" => BarEnd,
            "goto-first" => GotoFirst,
            "goto-last" => GotoLast,
            "goto-bar" | "bar" => GotoBar(number("bar number")?),
            "track-next" => TrackNext,
            "track-prev" => TrackPrev,
            "track" => Track(number("track number")?),
            "page-down" => PageDown,
            "page-up" => PageUp,
            "play-toggle" => PlayToggle,
            "play" => Play,
            "pause" => Pause,
            "stop" => Stop,
            "split" | "sp" => Split,
            "resize" | "res" | "vertical-resize" | "vresize" | "tracks-resize"
            | "waveform-resize" => {
                let amount = arg
                    .and_then(Amount::parse)
                    .ok_or_else(|| format!("{name}: give a size: N, +N or -N"))?;
                match name {
                    "resize" | "res" => Resize(crate::layout::Axis::Stacked, amount),
                    "tracks-resize" => TracksResize(amount),
                    "waveform-resize" => WaveformResize(amount),
                    _ => Resize(crate::layout::Axis::SideBySide, amount),
                }
            }
            "resize-equal" => ResizeEqual,
            "buffer-move" | "tab-move" => BufferMove(
                arg.and_then(Amount::parse)
                    .ok_or("buffer-move: give a position: N, +N or -N")?,
            ),
            "buffer-move-next" => BufferMove(Amount::By(1)),
            "buffer-move-prev" => BufferMove(Amount::By(-1)),
            "maximize" | "max" => Maximize,
            "vsplit" | "vs" => VSplit,
            "focus-left" => Focus(Direction::Left),
            "focus-down" => Focus(Direction::Down),
            "focus-up" => Focus(Direction::Up),
            "focus-right" => Focus(Direction::Right),
            "focus-next" => FocusCycle(true),
            "focus-prev" => FocusCycle(false),
            "focus-last" => FocusLast,
            "pane-move-left" => PaneMove(Direction::Left),
            "pane-move-down" => PaneMove(Direction::Down),
            "pane-move-up" => PaneMove(Direction::Up),
            "pane-move-right" => PaneMove(Direction::Right),
            "pane-exchange" => PaneExchange,
            "pane-rotate" => PaneRotate(true),
            "pane-rotate-back" => PaneRotate(false),
            "pane-close" | "close" | "clo" => ClosePane,
            "view-next" => ViewNext,
            "view-prev" => ViewPrev,
            "view" => ViewGoto(number("view number")?),
            "view-new" => ViewNew(arg.map(expand_tilde)),
            "view-close" => ViewClose(false),
            "view-close!" => ViewClose(true),
            "view-rename" => ViewRename(arg.map(String::from)),
            "buffer-next" | "bnext" | "bn" => BufferNext,
            "buffer-prev" | "bprevious" | "bprev" | "bp" => BufferPrev,
            "buffer-alternate" | "balternate" | "balt" => BufferAlternate,
            "buffer" | "b" => BufferGoto(number("buffer tab number")?),
            "buffer-close" | "bdelete" | "bd" => {
                BufferClose(arg.and_then(|a| a.parse().ok()), false)
            }
            "buffer-close!" | "bdelete!" | "bd!" => {
                BufferClose(arg.and_then(|a| a.parse().ok()), true)
            }
            "open" => match arg {
                Some(_) => Edit(path()?),
                None => OpenDialog,
            },
            "open-dialog" => OpenDialog,
            "write" | "w" => Write(arg.map(expand_tilde)),
            "save-as" | "saveas" => SaveAs(arg.map(expand_tilde)),
            "write!" | "w!" => match arg {
                Some(_) => WriteOver(path()?),
                None => Write(None),
            },
            "save-as!" | "saveas!" => match arg {
                Some(_) => WriteOver(path()?),
                None => SaveAs(None),
            },
            "wall" | "wa" => WriteAll,
            "write-quit" | "wq" | "x" | "wqall" | "wqa" | "xall" | "xa" => WriteQuit,
            "quit" | "q" | "quitall" | "qa" => Quit { force: false },
            "quit!" | "q!" | "quitall!" | "qa!" => Quit { force: true },
            "recover" => Recover(arg.map(expand_tilde), false),
            "recover!" => Recover(arg.map(expand_tilde), true),
            "swap-discard" => SwapDiscard,
            "notify-dismiss" => NotifyDismiss,
            "update" => Update,
            "notify" => return parse_notify(arg),
            "notifications" => Pick(crate::picker::PickerKind::Notification),
            "source" | "so" => Source,
            "command-mode" => CommandMode,
            "normal" => Normal,
            "help" | "h" => Help,
            "layout" => match arg {
                None => Layout(None),
                Some(a @ ("page" | "vertical" | "horizontal")) => Layout(Some(a.to_string())),
                Some(a) => {
                    return Err(format!(
                        "layout: unknown layout '{a}' (page, vertical, horizontal)"
                    ));
                }
            },
            "scroll-center" => ScrollCursor(crate::app::ScrollTo::Center),
            "scroll-top" => ScrollCursor(crate::app::ScrollTo::Top),
            "scroll-bottom" => ScrollCursor(crate::app::ScrollTo::Bottom),
            "zoom-in" => ZoomIn,
            "zoom-out" => ZoomOut,
            "zoom-reset" => ZoomReset,
            "nop" => Nop,
            "insert-last" => InsertLast,
            "visual-reselect" => VisualReselect,
            "visual-other-end" => VisualOtherEnd,
            "insert" => InsertBeat(BeatAt::Before),
            "append" => InsertBeat(BeatAt::After),
            "insert-bar-start" => InsertBeat(BeatAt::BarStart),
            "append-bar-end" => InsertBeat(BeatAt::BarEnd),
            "visual-insert" => VisualInsert { after: false },
            "visual-append" => VisualInsert { after: true },
            "insert-enter" => InsertEnter,
            "delete-note" => DeleteNote,
            "delete-beat" => DeleteBeat,
            "reflow" => Reflow,
            "delete" => Operator(self::Operator::Delete),
            "yank" => Operator(self::Operator::Yank),
            "yank-lyrics" => Operator(self::Operator::YankLyrics),
            "change" => Operator(self::Operator::Change),
            "put" => Put { before: false },
            "put-before" => Put { before: true },
            "undo" | "u" => Undo,
            "redo" | "red" => Redo,
            "undo-older" | "earlier" => UndoOlder,
            "undo-newer" | "later" => UndoNewer,
            "repeat" => Repeat,
            "record-macro" => RecordMacro,
            "play-macro" => PlayMacro,
            "register" => Register,
            "visual" => Visual { bars: false },
            "visual-bar" => Visual { bars: true },
            "bar-insert-after" => BarInsert { after: true },
            "bar-insert-before" => BarInsert { after: false },
            "bar-open-after" => BarOpen { after: true },
            "bar-open-before" => BarOpen { after: false },
            "bar-delete" => BarDelete,
            "duration-longer" => DurationLonger,
            "duration-shorter" => DurationShorter,
            "duration" => {
                let n = number("note value")?;
                if ![1, 2, 4, 8, 16, 32, 64, 128].contains(&n) {
                    return Err(format!("duration: {n} is not 1, 2, 4 ... 128"));
                }
                Duration(n as u32)
            }
            "dot" => Dot,
            "tuplet" => Tuplet(arg.and_then(|a| a.parse().ok()).unwrap_or(3)),
            "pitch-up" => PitchUp,
            "pitch-down" => PitchDown,
            "octave-up" => OctaveUp,
            "octave-down" => OctaveDown,
            "rest" => Rest,
            "toggle" => Toggle(arg.ok_or("toggle: missing technique")?.to_string()),
            "insert-next" => InsertNext,
            "beat-new" => BeatNew,
            "note" => Note(arg.ok_or("note: missing pitch (e.g. C#4)")?.to_string()),
            "time" => {
                let a = arg.ok_or("time: missing signature (e.g. 3/4)")?;
                let (n, d) = a.split_once('/').ok_or("time: expected N/D")?;
                let (n, d) = (
                    n.trim().parse::<u8>().map_err(|_| "time: bad numerator")?,
                    d.trim()
                        .parse::<u8>()
                        .map_err(|_| "time: bad denominator")?,
                );
                if n == 0 || ![1, 2, 4, 8, 16, 32].contains(&d) {
                    return Err("time: invalid signature".into());
                }
                Time(n, d)
            }
            "key" => {
                let a =
                    arg.ok_or("key: expected sharps (1..7), flats (-1..-7) or a name (G, Bb, Am)")?;
                let (acc, minor) = parse_key(a)?;
                Key(acc, minor)
            }
            "free-time" => FreeTime,
            "double-bar" => DoubleBar,
            "bar-repeat" => BarRepeat(match arg {
                Some("1") | Some("one") => Some(1),
                Some("2") | Some("two") => Some(2),
                Some("off") | Some("none") => None,
                _ => return Err("bar-repeat: expected 1, 2 or off".into()),
            }),
            "ending" => Ending(parse_endings(
                arg.ok_or("ending: expected ending numbers (1 2), or none")?,
            )?),
            "direction" => DirectionMark(arg.and_then(cecilia_core::Direction::parse).ok_or_else(
                || {
                    let all: Vec<&str> = cecilia_core::Direction::ALL
                        .iter()
                        .map(|d| d.name())
                        .collect();
                    format!("direction: expected {}", all.join(", "))
                },
            )?),
            "double-dot" => DoubleDot,
            "dynamic-step" => DynamicStep(
                arg.and_then(|a| a.trim().parse::<i32>().ok())
                    .filter(|n| *n != 0)
                    .ok_or("dynamic-step: expected +1 (louder) or -1 (softer)")?,
            ),
            "beams" => Beams(match arg {
                Some("auto") | Some("automatic") => cecilia_core::BeamMode::Auto,
                Some("force") => cecilia_core::BeamMode::Force,
                Some("break") => cecilia_core::BeamMode::Break,
                Some("break-secondary") => cecilia_core::BeamMode::BreakSecondary,
                _ => return Err("beams: expected auto, force, break or break-secondary".into()),
            }),
            "stems" => Stems(match arg {
                Some("auto") | Some("automatic") => cecilia_core::StemDir::Auto,
                Some("up") => cecilia_core::StemDir::Up,
                Some("down") => cecilia_core::StemDir::Down,
                _ => return Err("stems: expected auto, up or down".into()),
            }),
            "tempo" => Tempo(number("tempo")? as u32),
            "repeat-start" => RepeatStart,
            "repeat-end" => RepeatEnd(arg.and_then(|a| a.parse().ok())),
            "section" => Section(arg.map(String::from)),
            "section-next" => SectionNext,
            "section-prev" => SectionPrev,
            "pick-section" | "sections" => Pick(crate::picker::PickerKind::Section),
            "text" => Text(arg.map(String::from)),
            "tuning" => Tuning(
                arg.ok_or("tuning: missing tuning (e.g. drop-d or 'D A D G B E')")?
                    .to_string(),
            ),
            "capo" => Capo(number("fret")? as u8),
            "refinger" => Refinger,
            "transpose" => Transpose(
                arg.and_then(|a| a.parse().ok())
                    .ok_or("transpose: expected semitones")?,
            ),
            "track-add" => TrackAdd(arg.unwrap_or("guitar").to_string()),
            "track-delete" => TrackDelete,
            // `staff` is the old name of `notation`.
            "notation" | "staff" => Notation(
                arg.ok_or("notation: expected standard, tab or slash")?
                    .to_string(),
            ),
            "staff-add" => StaffAdd(arg.map(String::from)),
            "staff-remove" => StaffRemove(match arg {
                None => None,
                Some(a) => Some(
                    a.parse()
                        .map_err(|_| "staff-remove: expected a staff number")?,
                ),
            }),
            "staff-move" => StaffMove(
                arg.ok_or("staff-move: expected a position, +N or -N")?
                    .to_string(),
            ),
            "note-letter" => NoteLetter(
                arg.and_then(|a| a.chars().next())
                    .filter(|c| "abcdefgABCDEFG".contains(*c))
                    .ok_or("note-letter: expected a letter a-g")?
                    .to_ascii_lowercase(),
            ),
            "accidental" => Accidental(match arg {
                Some("sharp") | Some("#") => 1,
                Some("flat") | Some("b") => -1,
                Some("natural") | Some("=") => 0,
                Some("double-sharp") | Some("##") => 2,
                Some("double-flat") | Some("bb") => -2,
                _ => {
                    return Err(
                        "accidental: expected sharp, flat, natural, double-sharp or double-flat"
                            .into(),
                    );
                }
            }),
            "slash" => Slash,
            "chant-mod" => ChantMod(
                arg.ok_or("chant-mod: expected a GABC modifier (v s o q w ~ . _ ' -)")?
                    .to_string(),
            ),
            "chant-bar" => ChantBar(
                arg.filter(|a| [",", ";", ":", "::"].contains(a))
                    .ok_or("chant-bar: expected , ; : or ::")?
                    .to_string(),
            ),
            "chant-append" => ChantAppend,
            "chant-break" => ChantBreak,
            "chant-syllable" => ChantSyllable,
            "chant-sep" => ChantSeparator(
                arg.filter(|a| ["/", "!"].contains(a))
                    .ok_or("chant-sep: expected / or !")?
                    .to_string(),
            ),
            "chant-linebreak" => ChantLineBreak(
                arg.filter(|a| ["z", "Z"].contains(a))
                    .ok_or("chant-linebreak: expected z or Z")?
                    .to_string(),
            ),
            "chant-custos" => ChantCustos,
            "lyrics-delete" => LyricsDelete,
            "lyrics-shift" => LyricsShift(
                arg.and_then(|a| a.trim().parse().ok())
                    .ok_or("lyrics-shift: expected a number of syllables (+1, -2 …)")?,
            ),
            "chant-markup" => ChantMarkup(
                arg.filter(|a| ["i", "b", "ul", "sc", "c", "tt", "e", "alt"].contains(a))
                    .ok_or("chant-markup: expected i, b, ul, sc, c, tt, e or alt")?
                    .to_string(),
            ),
            "chant-join" => ChantJoin,
            "chant-split" => ChantSplit,
            "chant-shape" => ChantShape(
                arg.filter(|a| crate::chant::shape_by_name(a).is_some())
                    .ok_or("chant-shape: expected punctum, inclinatum, virga, virga-reversa, bivirga, trivirga, stropha, bistropha, tristropha, quilisma, oriscus, oriscus-stem or quadratum")?
                    .to_string(),
            ),
            "chant-division" => ChantDivision(
                arg.filter(|a| cecilia_core::chant::Chant::is_division(a))
                    .ok_or("chant-division: expected a division such as , ; : :: ;3")?
                    .to_string(),
            ),
            "chant-alter" => ChantAlter(
                arg.filter(|a| ["flat", "natural", "sharp"].contains(a))
                    .ok_or("chant-alter: expected flat, natural or sharp")?
                    .to_string(),
            ),
            "chant-liquescence" => ChantLiquescence(
                arg.filter(|a| ["deminutus", "ascendens", "descendens"].contains(a))
                    .ok_or("chant-liquescence: expected deminutus, ascendens or descendens")?
                    .to_string(),
            ),
            "chant-mora" => ChantMora,
            "chant-episema" => ChantEpisema,
            "chant-ictus" => ChantIctus,
            "chant-symbol" => ChantSymbol(
                arg.ok_or("chant-symbol: expected a symbol (* + † ℣ ℟ Ⱥ)")?
                    .to_string(),
            ),
            "chant-clef" => ChantClef(
                arg.ok_or("chant-clef: expected c1–c4, f1–f4 (cb3: with a flat)")?
                    .to_string(),
            ),
            "score-kind" => ScoreKind,
            "new" | "enew" => match arg.map(str::trim) {
                None | Some("") | Some("modern") => New,
                Some("chant") => NewChant,
                Some(other) => return Err(format!("new: '{other}' is not modern or chant")),
            },
            "voice" => Voice(number("voice")?),
            "voice-next" => VoiceNext,
            "voice-prev" => VoicePrev,
            "speed" => Speed(number("percent")? as u32),
            "audio" => Audio(arg.map(String::from)),
            "mix" => MixMode(arg.map(String::from)),
            "metronome" => Metronome,
            "count-in" | "countin" => CountIn,
            "speed-up" => SpeedStep(5),
            "speed-down" => SpeedStep(-5),
            "loop-toggle" => LoopToggle,
            "loop" => match arg {
                None => LoopToggle,
                Some("off") => Loop(None),
                Some(a) => {
                    let parts: Vec<usize> = a
                        .split_whitespace()
                        .filter_map(|x| x.parse().ok())
                        .collect();
                    match parts[..] {
                        [x] => Loop(Some((x, x))),
                        [x, y] => Loop(Some((x.min(y), x.max(y)))),
                        _ => return Err("loop: expected bars, e.g. :loop 5 8".into()),
                    }
                }
            },
            "trainer" => match arg {
                None | Some("off") => Trainer(None),
                Some(a) => {
                    let p: Vec<u32> = a
                        .split_whitespace()
                        .filter_map(|x| x.parse().ok())
                        .collect();
                    match p[..] {
                        [s, t, step] => Trainer(Some((s, t, step))),
                        [s, t] => Trainer(Some((s, t, 5))),
                        _ => return Err("trainer: expected START TARGET [STEP] in percent".into()),
                    }
                }
            },
            "pitch" => AudioPitch(
                arg.and_then(|a| a.parse().ok())
                    .ok_or("pitch: expected semitones")?,
            ),
            "sync" => Sync,
            "sync-tap" => SyncTap,
            "sync-clear" => SyncClear,
            "sync-detect" => SyncDetect,
            "sync-unit" => SyncUnit(
                arg.and_then(crate::chantsync::SyncUnit::parse)
                    .ok_or("sync-unit: expected syllable or note")?,
            ),
            "sync-undo" => SyncUndo,
            "sync-remove" => SyncRemove,
            "sync-here" => SyncHere,
            "sync-nudge" => SyncNudge(
                arg.and_then(|a| a.trim().parse().ok())
                    .ok_or("sync-nudge: expected milliseconds, e.g. :sync-nudge -10")?,
            ),
            "waveform-strip" => Waveform,
            "waveform" => AudioPane(match arg {
                None | Some("toggle") => None,
                Some("on" | "true" | "yes") => Some(true),
                Some("off" | "false" | "no") => Some(false),
                Some(other) => {
                    return Err(format!("{name}: expected on, off or toggle, not '{other}'"));
                }
            }),
            "design" | "bar-width" | "bars-per-line" | "line-break" | "line-join"
            | "beat-nudge" | "last-line-stretch" | "design-reset" => {
                Design(crate::design::DesignCmd::parse(name, arg)?)
            }
            "volume" => {
                let a = arg.ok_or("volume: expected SOURCE PERCENT (midi, audio, metronome)")?;
                let (src, pct) = a.split_once(' ').ok_or("volume: expected SOURCE PERCENT")?;
                Volume(
                    src.to_string(),
                    pct.trim().parse().map_err(|_| "volume: bad percent")?,
                )
            }
            "lyrics" => Lyrics(arg.ok_or("lyrics: expected TEXT")?.to_string()),
            "lyrics-clear" => LyricsClear(
                arg.map(|a| {
                    a.trim()
                        .parse::<usize>()
                        .map_err(|_| "lyrics-clear: expected a verse number")
                })
                .transpose()?
                .map(|n| n.saturating_sub(1)),
            ),
            "workspace-save" | "workspace-save!" => {
                WorkspaceSave(arg.map(String::from), name.ends_with('!'))
            }
            "workspace-open" | "workspace-open!" => match arg {
                Some(a) => WorkspaceOpen(a.to_string(), name.ends_with('!')),
                None if name.ends_with('!') => Pick(crate::picker::PickerKind::WorkspaceDiscard),
                None => Pick(crate::picker::PickerKind::Workspace),
            },
            "workspace-delete" | "workspace-delete!" => {
                WorkspaceDelete(arg.map(String::from), name.ends_with('!'))
            }
            "set-mark" => SetMark,
            "goto-mark" => GotoMark(
                arg.and_then(|a| a.chars().next())
                    .ok_or("goto-mark: expected a mark letter")?,
            ),
            "run-macro" => RunMacro(
                arg.and_then(|a| a.chars().next())
                    .ok_or("run-macro: expected a register")?,
            ),
            "jump-mark" => JumpMark,
            "mark" | "k" => Mark(
                arg.and_then(|a| a.chars().next())
                    .filter(|c| c.is_ascii_alphabetic())
                    .ok_or("mark: expected a letter (a-z local, A-Z global)")?,
            ),
            "delmarks" | "delm" => DeleteMarks(Some(
                arg.ok_or("delmarks: expected letters (or :delmarks!)")?
                    .to_string(),
            )),
            "delmarks!" | "delm!" => DeleteMarks(None),
            "marks" => Pick(crate::picker::PickerKind::Mark),
            "macros" | "registers" | "reg" => Pick(crate::picker::PickerKind::Macro),
            "pick-buffer" => Pick(crate::picker::PickerKind::Buffer),
            "pick-keymap" | "keymaps" | "maps" => Pick(crate::picker::PickerKind::Keymap),
            "pick-view" => Pick(crate::picker::PickerKind::View),
            "pick-recent" => Pick(crate::picker::PickerKind::Recent),
            "pick-workspace" => Pick(crate::picker::PickerKind::Workspace),
            "pick" => Pick(
                arg.and_then(crate::picker::PickerKind::parse)
                    .ok_or("pick: expected buffer, view, workspace, recent, mark, macro, keymap, section or history")?,
            ),
            "gabc" => Gabc(arg.map(String::from)),
            "interpretation" => Interpretation(arg.map(String::from)),
            "clef" => Clef(
                arg.ok_or("clef: expected treble, bass, grand, neutral, c1–c4 or f1–f4")?
                    .to_string(),
            ),
            "lyrics-attach" => LyricsAttach(
                arg.ok_or("lyrics-attach: expected above|below [TRACK] or none")?
                    .to_string(),
            ),
            "chant-to-modern" => ChantToModern,
            "modern-to-chant" => ModernToChant,
            "mute" => Mute(arg.map(Strip::parse).transpose()?),
            "tracks" => Tracks(match arg {
                None => None,
                Some("on") => Some(true),
                Some("off") => Some(false),
                Some(a) => return Err(format!("tracks: '{a}' is not on or off")),
            }),
            "properties" => Properties(match arg {
                None => None,
                Some("on") => Some(true),
                Some("off") => Some(false),
                Some(a) => return Err(format!("properties: '{a}' is not on or off")),
            }),
            "properties-focus" => PropertiesFocus,
            "lyrics-select" => LyricsSelect,
            "lyric-mode" => LyricMode,
            "replace-mode" => ReplaceMode,
            "palette" => Palette(match arg {
                None => None,
                Some("on") => Some(true),
                Some("off") => Some(false),
                Some(a) => return Err(format!("palette: '{a}' is not on or off")),
            }),
            "palette-focus" => PaletteFocus,
            "palette-down" => PaletteDown,
            "palette-first" => PaletteFirst,
            "palette-last" => PaletteLast,
            "palette-up" => PaletteUp,
            "palette-left" => PaletteLeft,
            "palette-right" => PaletteRight,
            "palette-activate" => PaletteActivate,
            "palette-fold" => PaletteFold(match arg {
                None => None,
                Some("open") => Some(false),
                Some("close") => Some(true),
                Some(a) => return Err(format!("palette-fold: '{a}' is not open or close")),
            }),
            "dynamic" => Dynamic(
                arg.filter(|a| crate::palette::dynamic_velocity(a).is_some())
                    .ok_or("dynamic: expected ppp, pp, p, mp, mf, f, ff or fff")?
                    .to_string(),
            ),
            "properties-down" => PropertiesDown,
            "properties-up" => PropertiesUp,
            "properties-first" => PropertiesFirst,
            "properties-center" => PropertiesCenter,
            "properties-last" => PropertiesLast,
            "properties-tab" => PropertiesTab(match arg {
                None => None,
                Some(a) => Some(crate::properties::PropTab::parse(a).ok_or_else(|| {
                    format!("properties-tab: '{a}' is not score, track or lyrics")
                })?),
            }),
            "properties-tab-prev" => PropertiesTabPrev,
            "properties-edit" => PropertiesEdit,
            "properties-fold" => PropertiesFold(match arg {
                None => None,
                Some("close") => Some(true),
                Some("open") => Some(false),
                Some(a) => return Err(format!("properties-fold: '{a}' is not open or close")),
            }),
            "properties-clear" => PropertiesClear,
            "palette-search" => PaletteSearch(0),
            "palette-search-next" => PaletteSearch(1),
            "palette-search-prev" => PaletteSearch(-1),
            "properties-search" => PropertiesSearch(0),
            "properties-search-next" => PropertiesSearch(1),
            "properties-search-prev" => PropertiesSearch(-1),
            "properties-step" => PropertiesStep(
                arg.and_then(|a| a.trim().parse().ok())
                    .ok_or("properties-step: expected +1 or -1")?,
            ),
            "properties-change" => PropertiesChange,
            "properties-box" => PropertiesBox(
                arg.and_then(|a| a.trim().parse().ok())
                    .ok_or("properties-box: expected +1 or -1")?,
            ),
            "properties-staff-move" => PropertiesStaffMove(
                arg.and_then(|a| a.trim().parse().ok())
                    .ok_or("properties-staff-move: expected +1 or -1")?,
            ),
            "tracks-focus" => TracksFocus,
            "tracks-down" => TracksDown,
            "tracks-up" => TracksUp,
            "tracks-open" => TracksOpen,
            "track-rename" => TrackRename(
                arg.ok_or("track-rename: expected NAME [track number]")?
                    .to_string(),
            ),
            "track-rename-start" => TrackRenameStart,
            "track-instrument" => TrackInstrument(arg.map(String::from)),
            "fretboard" | "piano" | "tuner" => {
                let on = match arg {
                    None => None,
                    Some("on") => Some(true),
                    Some("off") => Some(false),
                    Some(a) => return Err(format!("{name}: '{a}' is not on or off")),
                };
                match name {
                    "piano" => Piano(on),
                    "tuner" => Tuner(on),
                    _ => Fretboard(on),
                }
            }
            "soundfont-install" => SoundfontInstall { force: false },
            "soundfont-install!" => SoundfontInstall { force: true },
            "toolbar" => Toolbar(match arg {
                None => None,
                Some("on") => Some(true),
                Some("off") => Some(false),
                Some(a) => return Err(format!("toolbar: '{a}' is not on or off")),
            }),
            "set" => {
                let rest = arg.ok_or("set: expected OPTION [VALUE]")?;
                match rest.split_once(char::is_whitespace) {
                    Some((n, v)) => Set(n.into(), Some(v.trim().into())),
                    None => Set(rest.into(), None),
                }
            }
            "get" => Get(arg.ok_or("get: expected OPTION")?.into()),
            "track-volume" => TrackVolume(
                arg.and_then(crate::tracks::VolumeChange::parse)
                    .ok_or("track-volume: give a percentage (80, +10 or -10)")?,
            ),
            "track-volume-up" => TrackVolume(crate::tracks::VolumeChange::Up),
            "track-volume-down" => TrackVolume(crate::tracks::VolumeChange::Down),
            "track-color" => TrackColor(arg.map(String::from)),
            "solo" => Solo(arg.map(Strip::parse).transpose()?),
            _ => return Err(format!("unknown command: {name}")),
        })
    }

    /// Whether a numeric count repeats this command.
    pub fn repeatable(&self) -> bool {
        use Command::*;
        matches!(
            self,
            BeatNext
                | TracksDown
                | TracksUp
                | PropertiesDown
                | PropertiesUp
                | PaletteDown
                | PaletteUp
                | PaletteLeft
                | PaletteRight
                | BeatPrev
                | StringDown
                | StringUp
                | StaffNext
                | StaffPrev
                | NoteNext
                | NotePrev
                | RowNext
                | RowEnd
                | RowPrev
                | BarNext
                | BarPrev
                | TrackNext
                | TrackPrev
                | PageDown
                | PageUp
                | ViewNext
                | ViewPrev
                | BufferNext
                | BufferPrev
                | BufferAlternate
                | PitchUp
                | PitchDown
                | DurationLonger
                | DurationShorter
                | InsertNext
                | DeleteNote
                | DeleteBeat
        )
    }

    /// Whether the command also works on a Visual selection (every beat of it).
    pub fn is_range(&self) -> bool {
        use Command::*;
        matches!(
            self,
            Toggle(_)
                | Dynamic(_)
                | DynamicStep(_)
                | Duration(_)
                | DurationLonger
                | DurationShorter
                | Dot
                | DoubleDot
                | Tuplet(_)
                | Rest
                | Accidental(_)
                | PitchUp
                | PitchDown
                | OctaveUp
                | OctaveDown
                | Beams(_)
                | Stems(_)
        )
    }

    /// Whether the command changes the score (and can be repeated with `.`).
    pub fn is_change(&self) -> bool {
        use Command::*;
        matches!(
            self,
            InsertLast
                | InsertBeat(_)
                | InsertEnter
                | DeleteNote
                | DeleteBeat
                | Reflow
                | Operator(_)
                | Put { .. }
                | BarInsert { .. }
                | BarOpen { .. }
                | BarDelete
                | DurationLonger
                | DurationShorter
                | Duration(_)
                | Dot
                | Tuplet(_)
                | PitchUp
                | PitchDown
                | OctaveUp
                | OctaveDown
                | Rest
                | Toggle(_)
                | DoubleDot
                | Beams(_)
                | Stems(_)
                | Note(_)
                | NoteLetter(_)
                | Accidental(_)
                | Slash
                | ChantMod(_)
                | ChantBar(_)
                | ChantAppend
                | ChantBreak
                | ChantSyllable
                | ChantJoin
                | ChantSplit
                | ChantSeparator(_)
                | ChantCustos
                | LyricsDelete
                | LyricsShift(_)
                | ChantMarkup(_)
                | ChantLineBreak(_)
                | ChantShape(_)
                | ChantDivision(_)
                | ChantAlter(_)
                | ChantLiquescence(_)
                | ChantMora
                | ChantEpisema
                | ChantIctus
                | ChantSymbol(_)
        )
    }
}

/// Sharps / flats and mode of a key given as a number (`2`, `-3`) or a name (`D`, `Bb`, `F#m`,
/// `C minor`). Numbers leave the mode alone.
fn parse_key(s: &str) -> Result<(i8, Option<bool>), String> {
    let s = s.trim();
    if let Ok(n) = s.parse::<i8>() {
        return if (-7..=7).contains(&n) {
            Ok((n, None))
        } else {
            Err("key: expected sharps (1..7) or flats (-1..-7)".into())
        };
    }
    let lower = s.to_lowercase();
    let (name, minor) = if let Some(n) = lower.strip_suffix(" minor") {
        (n.to_string(), true)
    } else if let Some(n) = lower.strip_suffix(" major") {
        (n.to_string(), false)
    } else if let Some(n) = s.strip_suffix('m').filter(|n| !n.is_empty()) {
        (n.to_lowercase(), true)
    } else {
        (lower.clone(), false)
    };
    let mut chars = name.chars();
    let letter = chars.next().ok_or("key: empty name")?;
    let accidental: String = chars.collect();
    // Fifths of the major key on this tonic: C 0, G 1, D 2, A 3, E 4, B 5, F 6 (F is -1).
    let base = match letter {
        'c' => 0,
        'g' => 1,
        'd' => 2,
        'a' => 3,
        'e' => 4,
        'b' => 5,
        'f' => -1,
        _ => return Err(format!("key: '{s}' is not a key")),
    };
    let shift = match accidental.as_str() {
        "" => 0,
        "#" | "♯" | "is" => 7,
        "b" | "♭" | "es" => -7,
        _ => return Err(format!("key: '{s}' is not a key")),
    };
    // A minor key has three fewer sharps than its major on the same tonic.
    let fifths = base + shift - if minor { 3 } else { 0 };
    if (-7..=7).contains(&fifths) {
        Ok((fifths as i8, Some(minor)))
    } else {
        Err(format!("key: {s} needs more than 7 sharps or flats"))
    }
}

/// The bit mask of alternate endings named by numbers (`1`, `1 2`, `1,2`, `1-3`), or 0 for
/// `none`.
fn parse_endings(s: &str) -> Result<u8, String> {
    let s = s.trim();
    if matches!(s, "none" | "off" | "0") {
        return Ok(0);
    }
    let mut mask = 0u8;
    for part in s.split([' ', ',']).filter(|p| !p.is_empty()) {
        let (a, b) = match part.split_once('-') {
            Some((a, b)) => (a.parse::<u8>(), b.parse::<u8>()),
            None => (part.parse::<u8>(), part.parse::<u8>()),
        };
        let (Ok(a), Ok(b)) = (a, b) else {
            return Err(format!("ending: '{part}' is not an ending number (1-8)"));
        };
        if a == 0 || b > 8 || a > b {
            return Err(format!("ending: '{part}' is not an ending number (1-8)"));
        }
        for n in a..=b {
            mask |= 1 << (n - 1);
        }
    }
    if mask == 0 {
        return Err("ending: expected ending numbers (1 2), or none".into());
    }
    Ok(mask)
}

fn expand_tilde(p: &str) -> PathBuf {
    match p.strip_prefix("~/") {
        Some(rest) => crate::config::home_dir().unwrap_or_default().join(rest),
        None => PathBuf::from(p),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_keymap_and_ex_forms() {
        assert_eq!(Command::parse("bar-next"), Ok(Command::BarNext));
        assert_eq!(Command::parse(":12"), Ok(Command::GotoBar(12)));
        assert_eq!(Command::parse("q!"), Ok(Command::Quit { force: true }));
        assert_eq!(
            Command::parse("open song.gp5"),
            Ok(Command::Edit("song.gp5".into()))
        );
        assert_eq!(Command::parse("view-new"), Ok(Command::ViewNew(None)));
        assert_eq!(
            Command::parse("bd! 2"),
            Ok(Command::BufferClose(Some(2), true))
        );
        assert_eq!(
            Command::parse("w out.gp"),
            Ok(Command::Write(Some("out.gp".into())))
        );
        assert_eq!(Command::parse("w"), Ok(Command::Write(None)));
        assert!(Command::parse("e").is_err());
        assert!(Command::parse("frobnicate").is_err());
    }

    #[test]
    fn removed_option_commands_are_unknown() {
        for name in [
            "equalize-on-close",
            "focus-ring-width",
            "focus-ring-color",
            "tabline-wrap",
            "completion-fuzzy",
            "completion-ignore-case",
            "bar-numbers",
            "incomplete-bars",
            "progress-bar",
            "scrollbar",
            "follow-toggle",
            "global-tool",
        ] {
            assert!(Command::parse(name).is_err(), "{name} still parses");
        }
        assert_eq!(
            Command::parse("set ui.follow_playback toggle"),
            Ok(Command::Set(
                "ui.follow_playback".into(),
                Some("toggle".into())
            ))
        );
    }
}
