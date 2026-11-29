use tauri::AppHandle;

use crate::window;
use crate::window_label;

use super::click_through::apply_click_through_state;
use super::focus::release_overlay_focus;

/// Hide or show the overlay window without stealing game focus.
/// Click the overlay to interact.
///
/// Does nothing unless the overlay is the window in use. While the auth
/// window is up there is no overlay to toggle, and a shortcut never opens
/// one beside it: the auth window switches to the overlay itself once a
/// session is available.
pub(crate) fn toggle_visibility(app: &AppHandle) {
    window::with_window_in_use(app, window_label::OVERLAY, |window| {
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
    });
}
