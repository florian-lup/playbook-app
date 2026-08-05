//! Press handlers: what each global shortcut does when triggered.

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Shortcut, ShortcutEvent, ShortcutState};

use crate::overlay;
use crate::window_label;

/// Frontend listens for these on the overlay webview.
const DICTATION_EVENT: &str = "shortcut-dictation";
const NEW_CHAT_EVENT: &str = "shortcut-new-chat";

pub(super) type ShortcutHandler = fn(&AppHandle, &Shortcut, ShortcutEvent);

pub(super) fn on_overlay_visibility_shortcut(
    app: &AppHandle,
    _shortcut: &Shortcut,
    event: ShortcutEvent,
) {
    if event.state() == ShortcutState::Pressed {
        overlay::toggle_visibility(app);
    }
}

pub(super) fn on_overlay_interactive_shortcut(
    app: &AppHandle,
    _shortcut: &Shortcut,
    event: ShortcutEvent,
) {
    if event.state() == ShortcutState::Pressed {
        overlay::toggle_interactive_mode(app);
    }
}

pub(super) fn on_dictation_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        emit_overlay_chat_shortcut(app, DICTATION_EVENT);
    }
}

pub(super) fn on_new_chat_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        emit_overlay_chat_shortcut(app, NEW_CHAT_EVENT);
    }
}

/// Show the overlay (if present) and notify the frontend to handle a chat action.
fn emit_overlay_chat_shortcut(app: &AppHandle, event_name: &str) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };
    let _ = window.show();
    overlay::apply_click_through_state(app);
    let _ = window.emit(event_name, ());
}
