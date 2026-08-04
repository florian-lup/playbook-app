use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

use crate::auth::{create_window, has_stored_session};
use crate::focus::release_overlay_focus;
use crate::settings;
use crate::window_label;

/// Frontend listens for these on the overlay webview.
const DICTATION_EVENT: &str = "shortcut-dictation";
const NEW_CHAT_EVENT: &str = "shortcut-new-chat";

static REGISTERED_VISIBILITY_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_INTERACTIVE_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_DICTATION_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_NEW_CHAT_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);

/// When true, the overlay ignores cursor events (clicks pass through to the game).
/// Default is false — interactive mode is on.
static CLICK_THROUGH: Mutex<bool> = Mutex::new(false);

/// Hide or show the overlay window without stealing game focus.
/// Auth is never affected. Click the overlay to interact.
fn toggle_overlay_visibility(app: &AppHandle) {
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

    if create_window(app, window_label::OVERLAY).is_ok() {
        if let Some(window) = app.get_webview_window(window_label::OVERLAY) {
            let _ = window.show();
            apply_click_through_state(app);
        }
    }
}

fn on_overlay_visibility_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        toggle_overlay_visibility(app);
    }
}

/// Apply the current click-through flag to the overlay window (if it exists).
fn apply_click_through_state(app: &AppHandle) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };
    let click_through = CLICK_THROUGH.lock().ok().is_some_and(|g| *g);
    let _ = window.set_ignore_cursor_events(click_through);
}

/// Toggle interactive mode: when off, clicks pass through the overlay.
fn toggle_overlay_interactive_mode(app: &AppHandle) {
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

fn on_overlay_interactive_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        toggle_overlay_interactive_mode(app);
    }
}

/// Show the overlay (if present) and notify the frontend to handle a chat action.
fn emit_overlay_chat_shortcut(app: &AppHandle, event_name: &str) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };
    let _ = window.show();
    apply_click_through_state(app);
    let _ = window.emit(event_name, ());
}

fn on_dictation_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        emit_overlay_chat_shortcut(app, DICTATION_EVENT);
    }
}

fn on_new_chat_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        emit_overlay_chat_shortcut(app, NEW_CHAT_EVENT);
    }
}

type ShortcutHandler = fn(&AppHandle, &Shortcut, ShortcutEvent);

/// Action name holding `shortcut`, if any action other than `target` uses it.
fn conflicting_action(target: &Mutex<Option<String>>, shortcut: &str) -> Option<&'static str> {
    let actions: [(&Mutex<Option<String>>, &'static str); 4] = [
        (&REGISTERED_VISIBILITY_SHORTCUT, "Show / hide overlay"),
        (&REGISTERED_INTERACTIVE_SHORTCUT, "Interactive mode"),
        (&REGISTERED_DICTATION_SHORTCUT, "Dictation"),
        (&REGISTERED_NEW_CHAT_SHORTCUT, "New chat"),
    ];
    actions.into_iter().find_map(|(registered, label)| {
        if std::ptr::eq(registered, target) {
            return None;
        }
        let current = registered.lock().ok().and_then(|guard| guard.clone())?;
        current.eq_ignore_ascii_case(shortcut).then_some(label)
    })
}

fn apply_shortcut(
    app: &AppHandle,
    registered: &Mutex<Option<String>>,
    shortcut: &str,
    handler: ShortcutHandler,
) -> Result<(), String> {
    if let Some(action) = conflicting_action(registered, shortcut) {
        return Err(format!("shortcut is already used by \"{action}\""));
    }

    let previous = registered.lock().ok().and_then(|guard| guard.clone());

    if let Some(ref old) = previous {
        let _ = app.global_shortcut().unregister(old.as_str());
    }

    let shortcut_owned = shortcut.to_string();
    app.global_shortcut()
        .on_shortcut(shortcut, handler)
        .map_err(|e| {
            if let Some(ref old) = previous {
                let _ = app.global_shortcut().on_shortcut(old.as_str(), handler);
                if let Ok(mut guard) = registered.lock() {
                    *guard = Some(old.clone());
                }
            }
            e.to_string()
        })?;

    if let Ok(mut guard) = registered.lock() {
        *guard = Some(shortcut_owned);
    }

    Ok(())
}

fn remap_shortcut(
    app: &AppHandle,
    registered: &Mutex<Option<String>>,
    shortcut: String,
    handler: ShortcutHandler,
    save: fn(&AppHandle, &str) -> Result<(), String>,
) -> Result<String, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("shortcut must not be empty".into());
    }

    let previous = registered.lock().ok().and_then(|guard| guard.clone());

    apply_shortcut(app, registered, trimmed, handler)?;

    if let Err(err) = save(app, trimmed) {
        // Keep the OS registration in sync with disk/UI: undo the remap.
        match previous {
            Some(ref old) => {
                let _ = apply_shortcut(app, registered, old, handler);
            }
            None => {
                let _ = app.global_shortcut().unregister(trimmed);
                if let Ok(mut guard) = registered.lock() {
                    *guard = None;
                }
            }
        }
        return Err(err);
    }

    Ok(trimmed.to_string())
}

/// Always register the show/hide shortcut from the settings store.
pub(crate) fn register_overlay_visibility_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::overlay_visibility_shortcut(app);
    apply_shortcut(
        app,
        &REGISTERED_VISIBILITY_SHORTCUT,
        &shortcut,
        on_overlay_visibility_shortcut,
    )
}

/// Always register the interactive-mode shortcut from the settings store.
pub(crate) fn register_overlay_interactive_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::overlay_interactive_shortcut(app);
    apply_shortcut(
        app,
        &REGISTERED_INTERACTIVE_SHORTCUT,
        &shortcut,
        on_overlay_interactive_shortcut,
    )
}

/// Always register the dictation shortcut from the settings store.
pub(crate) fn register_dictation_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::dictation_shortcut(app);
    apply_shortcut(
        app,
        &REGISTERED_DICTATION_SHORTCUT,
        &shortcut,
        on_dictation_shortcut,
    )
}

/// Always register the new-chat shortcut from the settings store.
pub(crate) fn register_new_chat_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::new_chat_shortcut(app);
    apply_shortcut(
        app,
        &REGISTERED_NEW_CHAT_SHORTCUT,
        &shortcut,
        on_new_chat_shortcut,
    )
}

/// Remap the always-on show/hide shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_visibility_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(
        &app,
        &REGISTERED_VISIBILITY_SHORTCUT,
        shortcut,
        on_overlay_visibility_shortcut,
        settings::save_overlay_visibility_shortcut,
    )
}

/// Remap the interactive-mode (click-through) shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_interactive_shortcut(
    app: AppHandle,
    shortcut: String,
) -> Result<String, String> {
    remap_shortcut(
        &app,
        &REGISTERED_INTERACTIVE_SHORTCUT,
        shortcut,
        on_overlay_interactive_shortcut,
        settings::save_overlay_interactive_shortcut,
    )
}

/// Remap the dictation toggle shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_dictation_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(
        &app,
        &REGISTERED_DICTATION_SHORTCUT,
        shortcut,
        on_dictation_shortcut,
        settings::save_dictation_shortcut,
    )
}

/// Remap the new-chat shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_new_chat_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(
        &app,
        &REGISTERED_NEW_CHAT_SHORTCUT,
        shortcut,
        on_new_chat_shortcut,
        settings::save_new_chat_shortcut,
    )
}
