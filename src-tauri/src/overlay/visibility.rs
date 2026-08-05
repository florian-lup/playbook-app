use tauri::{AppHandle, Manager};

use crate::auth::has_stored_session;
use crate::window_label;

use super::click_through::apply_click_through_state;
use super::create::create_overlay_window;
use super::focus::release_overlay_focus;

/// Hide or show the overlay window without stealing game focus.
/// Auth is never affected. Click the overlay to interact.
pub(crate) fn toggle_visibility(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(window_label::OVERLAY) {
        match window.is_visible() {
            Ok(true) => {
                // Hand focus back first: hiding a focused window lets Windows
                // pick an arbitrary next foreground window instead of the game.
                let _ = release_overlay_focus(app.clone());
                let _ = window.hide();
            }
            Ok(false) => {
                let _ = window.show();
                apply_click_through_state(app);
            }
            Err(_) => {}
        }
        return;
    }

    if !has_stored_session() {
        return;
    }

    if create_overlay_window(app, false).is_ok() {
        if let Some(window) = app.get_webview_window(window_label::OVERLAY) {
            let _ = window.show();
            apply_click_through_state(app);
        }
    }
}
