use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use crate::window_label;

use super::focus::release_overlay_focus;

/// When true, the overlay ignores cursor events (clicks pass through to the game).
/// Default is false — interactive mode is on.
static CLICK_THROUGH: Mutex<bool> = Mutex::new(false);

/// Apply the current click-through flag to the overlay window (if it exists).
pub(crate) fn apply_click_through_state(app: &AppHandle) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };
    let click_through = CLICK_THROUGH.lock().ok().is_some_and(|g| *g);
    let _ = window.set_ignore_cursor_events(click_through);
}

/// Toggle interactive mode: when off, clicks pass through the overlay.
pub(crate) fn toggle_interactive_mode(app: &AppHandle) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };

    let next = {
        let Ok(mut guard) = CLICK_THROUGH.lock() else {
            return;
        };
        *guard = !*guard;
        *guard
    };

    let _ = window.set_ignore_cursor_events(next);

    // Click-through cannot receive mouseenter/leave — release keyboard focus to the game.
    if next {
        let _ = release_overlay_focus(app.clone());
    }
}
