//! The browser side of the GUI: the page's canvas, and files handed in by the page or picked
//! with `:open` (there are no paths to open in a browser, so scores arrive as bytes).

use std::cell::RefCell;

use anyhow::{Context, Result, anyhow};
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{Clamped, JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlInputElement, ImageData};
use winit::platform::web::WindowExtWebSys;
use winit::window::Window;

thread_local! {
    static INBOX: RefCell<Vec<(String, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
}

/// Hands a file to the running app, which opens it within half a second.
pub fn push_file(name: String, bytes: Vec<u8>) {
    INBOX.with(|i| i.borrow_mut().push((name, bytes)));
}

pub(crate) fn take_files() -> Vec<(String, Vec<u8>)> {
    INBOX.with(|i| std::mem::take(&mut *i.borrow_mut()))
}

/// The page's `<canvas id="cecilia">`, if it has one (else winit appends its own).
pub(crate) fn canvas() -> Option<HtmlCanvasElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id("cecilia")?
        .dyn_into()
        .ok()
}

/// Shows `rgba` (opaque RGBA8, `size` pixels) on the window's canvas.
pub(crate) fn present(window: &Window, rgba: &[u8], size: (u32, u32)) -> Result<()> {
    let js = |e: JsValue| anyhow!("canvas: {e:?}");
    let context = window
        .canvas()
        .context("the window has no canvas")?
        .get_context("2d")
        .map_err(js)?
        .context("the canvas has no 2d context")?
        .unchecked_into::<CanvasRenderingContext2d>();
    let image = ImageData::new_with_u8_clamped_array_and_sh(Clamped(rgba), size.0, size.1);
    context
        .put_image_data(&image.map_err(js)?, 0.0, 0.0)
        .map_err(js)
}

/// Reloads the page (only its frame when embedded), which starts cecilia afresh.
pub(crate) fn restart() {
    if let Some(window) = web_sys::window() {
        let _ = window.location().reload();
    }
}

/// Shows the browser's file picker; the chosen files go to [`push_file`].
pub(crate) fn pick_files() {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(input) = document.create_element("input") else {
        return;
    };
    let input: HtmlInputElement = input.unchecked_into();
    input.set_type("file");
    input.set_multiple(true);
    let target = input.clone();
    let on_change = Closure::once_into_js(move || {
        let files = target.files();
        for i in 0..files.as_ref().map_or(0, |f| f.length()) {
            let Some(file) = files.as_ref().and_then(|f| f.item(i)) else {
                continue;
            };
            wasm_bindgen_futures::spawn_local(async move {
                let buffer = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await;
                if let Ok(buffer) = buffer {
                    push_file(file.name(), js_sys::Uint8Array::new(&buffer).to_vec());
                }
            });
        }
    });
    input.set_onchange(Some(on_change.unchecked_ref()));
    input.click();
}
