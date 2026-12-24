//! Headless application layer for cecilia: everything a frontend needs except drawing and audio
//! output. Frontends feed [`Key`]s to [`App::handle_key`], draw from the [`App`] state, and carry
//! out the [`Effect`]s it requests.

mod app;
pub mod beatsync;
mod chant;
mod chant_text;
pub mod chantsync;
pub mod clipboard;
pub mod command;
pub mod complete;
pub mod config;
pub mod dashboard;
mod design;
pub mod dialog;
pub mod edit;
#[cfg(test)]
mod edit_tests;
mod editor;
mod external;
pub mod frecency;
pub mod history;
pub mod icons;
pub mod instrument;
pub mod keys;
pub mod layout;
pub mod marks;
pub mod mouse;
pub mod notify;
pub mod options;
pub mod palette;
#[cfg(test)]
mod palette_tools_tests;
pub mod picker;
pub mod playalong;
pub mod playback;
pub mod progress;
pub mod properties;
pub mod soundfont;
pub mod statusline;
mod swap;
mod textobj;
pub mod theme;
pub mod toolbar;
pub mod tracks;
pub mod update;
pub mod viewer;
mod wavesync;
pub mod workspace;

pub use app::{
    App, Buffer, BufferTab, Cursor, Effect, LinkedNote, Palette, PaletteItem, Pane, PaneKind,
    ScrollTo, View, ViewInfo, beat_at_tick, beats, cursor_tick, file_kind, staff_index,
    truncate_middle,
};
pub use chant_text::TextMarks;
pub use command::{Command, Strip};
pub use config::{Config, Mode, home_dir};
pub use editor::Clip;
pub use keys::{Key, KeyCode};
pub use swap::default_swap_dir;

/// Runs `job` (which reports through a channel) on a thread of its own; the browser has no
/// threads, so there it runs now and the page waits for it.
pub(crate) fn background(job: impl FnOnce() + Send + 'static) {
    if cfg!(target_arch = "wasm32") {
        job();
    } else {
        std::thread::spawn(job);
    }
}
