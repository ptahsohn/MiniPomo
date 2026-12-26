use tauri::{
    image::Image,
    tray::TrayIconBuilder,
    App, Manager, Runtime,
};

use crate::popover;

use base64::engine::general_purpose;
use base64::Engine;

pub const TRAY_ID: &str = "main";

/// The MiniPomo menu bar glyph: black on transparent, used as a template image.
const TRAY_GLYPH_PNG: &[u8] = include_bytes!("../icons/tray.png");

/// The MiniPomo glyph shown in the menu bar when the progress ring isn't.
/// It is a template image, so macOS tints it to match the menu bar.
static PLAIN_ICON: std::sync::OnceLock<Image<'static>> = std::sync::OnceLock::new();

#[tauri::command]
pub fn tray_icon_update<R: Runtime>(data_url: String, window: tauri::Window<R>) {
    let base64_str = data_url.trim_start_matches("data:image/png;base64,");

    let decoded_vec = match general_purpose::STANDARD.decode(base64_str) {
        Ok(vec) => vec,
        Err(e) => {
            eprintln!("Error decoding Base64 string: {}", e);
            return;
        }
    };

    let icon = match Image::from_bytes(&decoded_vec) {
        Ok(img) => img,
        Err(e) => {
            eprintln!("Error parsing tray icon image: {}", e);
            return;
        }
    };

    if let Some(tray) = window.app_handle().tray_by_id(TRAY_ID) {
        if let Err(e) = tray.set_icon(Some(icon)) {
            eprintln!("Error setting tray icon: {}", e);
        }
    }
}

pub trait MiniPomoTray {
    fn set_minipomo_system_tray(&self);
}

impl MiniPomoTray for App {
    /*
     * The icon is updated after rendering on the frontend so that is handled in the commands file.
     * However the initial setup and behavior is handled here.
     *
     * There is no tray menu: any click on the icon opens or closes the menu bar
     * panel (see popover.rs), which has Open window and Quit in it.
     */
    fn set_minipomo_system_tray(&self) {
        // Built into the binary, so the menu bar never depends on a resource
        // file being copied next to it (it wasn't under `tauri dev`).
        let icon = Image::from_bytes(TRAY_GLYPH_PNG).expect("embedded tray glyph is a valid PNG");
        let _ = PLAIN_ICON.set(icon.clone());

        if let Err(e) = popover::create(self.handle()) {
            eprintln!("Failed to create the menu bar panel: {e}");
        }

        let tray = TrayIconBuilder::with_id(TRAY_ID)
            .tooltip("MiniPomo")
            .icon(icon)
            .icon_as_template(true)
            .build(self)
            .expect("failed to build tray icon");

        // tray-icon's own click events don't arrive on current macOS, so the
        // status item's button reports clicks to us directly.
        let handle = self.handle().clone();
        let _ = tray.with_inner_tray_icon(move |inner| {
            if let Some(item) = inner.ns_status_item() {
                crate::tray_click::attach(
                    item,
                    Box::new(move |rect| popover::toggle(&handle, rect)),
                );
            }
        });
    }
}

/// Shows the progress ring (a template image, tinted by macOS).
pub fn set_ring_icon<R: Runtime>(app: &tauri::AppHandle<R>, rgba: Vec<u8>, size: u32) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(Image::new_owned(rgba, size, size)));
        let _ = tray.set_icon_as_template(true);
    }
}

/// Puts the app icon back in place of the ring.
pub fn restore_icon<R: Runtime>(app: &tauri::AppHandle<R>) {
    if let (Some(tray), Some(icon)) = (app.tray_by_id(TRAY_ID), PLAIN_ICON.get()) {
        let _ = tray.set_icon(Some(icon.clone()));
        let _ = tray.set_icon_as_template(true);
    }
}

/// Shows `text` next to the icon; "" shows nothing. On macOS the tray-icon crate
/// ignores a `None` title and leaves the old text up, so never pass it one.
pub fn set_tray_title<R: Runtime>(app: &tauri::AppHandle<R>, text: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_title(Some(text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_glyph_decodes() {
        let icon = Image::from_bytes(TRAY_GLYPH_PNG).expect("tray glyph should decode");
        assert_eq!((icon.width(), icon.height()), (44, 44));
    }
}
