//! cecilia in the browser: the window frontend drawing on the page's `<canvas id="cecilia">`.
//! `start()` runs it; `open_file()` hands it a score (a dropped or fetched file).
#![cfg(target_arch = "wasm32")]

use cecilia_app::{App, config::Config};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn start() -> Result<(), JsError> {
    console_error_panic_hook::set_once();
    let (config, _) = Config::parse("", &[]).map_err(|e| JsError::new(&e))?;
    let mut app = App::new(config, None);
    app.show_dashboard();
    cecilia_gui::run(app).map_err(|e| JsError::new(&format!("{e:#}")))
}

/// Opens a score; it appears within half a second.
#[wasm_bindgen]
pub fn open_file(name: String, bytes: Vec<u8>) {
    cecilia_gui::web::push_file(name, bytes);
}
