use std::sync::Mutex;

use tauri::{AppHandle, Manager};

use crate::window;
use crate::window_label;

use super::focus::release_overlay_focus;

/// When true, the overlay ignores cursor events (clicks pass through to the
/// game). Managed state; default is false — interactive mode is on.
#[derive(Default)]
pub(crate) struct ClickThrough(Mutex<bool>);

/// Apply the current click-through flag to the overlay window (if it exists).
pub(crate) fn apply_click_through_state(app: &AppHandle) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };
    let state = app.state::<ClickThrough>();
    let click_through = state.0.lock().ok().is_some_and(|guard| *guard);
    let _ = window.set_ignore_cursor_events(click_through);
}

/// Back to the default (interactive) for an overlay window that was just
/// created. A new window always takes clicks, whatever mode the one before
/// it was left in.
pub(super) fn reset_click_through(app: &AppHandle) {
    if let Ok(mut guard) = app.state::<ClickThrough>().0.lock() {
        *guard = false;
    }
}

/// Toggle interactive mode: when off, clicks pass through the overlay.
/// Does nothing unless the overlay is the window in use.
pub(crate) fn toggle_interactive_mode(app: &AppHandle) {
    window::with_window_in_use(app, window_label::OVERLAY, |window| {
        let state = app.state::<ClickThrough>();
        let next = {
            let Ok(mut guard) = state.0.lock() else {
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
    });
}
