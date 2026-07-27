use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

use crate::auth::{create_window, has_stored_session};
use crate::focus::release_overlay_focus;
use crate::settings;

const OVERLAY_LABEL: &str = "overlay";

static REGISTERED_VISIBILITY_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_INTERACTIVE_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);

/// When true, the overlay ignores cursor events (clicks pass through to the game).
/// Default is false — interactive mode is on.
static CLICK_THROUGH: Mutex<bool> = Mutex::new(false);

/// Hide or show the overlay window without stealing game focus.
/// Auth is never affected. Click the overlay to interact.
fn toggle_overlay_visibility(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
        match window.is_visible() {
            Ok(true) => {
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

    if create_window(app, OVERLAY_LABEL).is_ok() {
        if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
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
    let Some(window) = app.get_webview_window(OVERLAY_LABEL) else {
        return;
    };
    let click_through = CLICK_THROUGH.lock().ok().is_some_and(|g| *g);
    let _ = window.set_ignore_cursor_events(click_through);
}

/// Toggle interactive mode: when off, clicks pass through the overlay.
fn toggle_overlay_interactive_mode(app: &AppHandle) {
    let Some(window) = app.get_webview_window(OVERLAY_LABEL) else {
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

/// Always register the show/hide shortcut from the settings store.
pub(crate) fn register_overlay_visibility_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::overlay_visibility_shortcut(app);
    apply_visibility_shortcut(app, &shortcut)
}

/// Always register the interactive-mode shortcut from the settings store.
pub(crate) fn register_overlay_interactive_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::overlay_interactive_shortcut(app);
    apply_interactive_shortcut(app, &shortcut)
}

fn apply_visibility_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let previous = REGISTERED_VISIBILITY_SHORTCUT
        .lock()
        .ok()
        .and_then(|guard| guard.clone());

    if let Some(ref old) = previous {
        let _ = app.global_shortcut().unregister(old.as_str());
    }

    let shortcut_owned = shortcut.to_string();
    app.global_shortcut()
        .on_shortcut(shortcut, on_overlay_visibility_shortcut)
        .map_err(|e| {
            if let Some(ref old) = previous {
                let _ = app
                    .global_shortcut()
                    .on_shortcut(old.as_str(), on_overlay_visibility_shortcut);
                if let Ok(mut guard) = REGISTERED_VISIBILITY_SHORTCUT.lock() {
                    *guard = Some(old.clone());
                }
            }
            e.to_string()
        })?;

    if let Ok(mut guard) = REGISTERED_VISIBILITY_SHORTCUT.lock() {
        *guard = Some(shortcut_owned);
    }

    Ok(())
}

fn apply_interactive_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let previous = REGISTERED_INTERACTIVE_SHORTCUT
        .lock()
        .ok()
        .and_then(|guard| guard.clone());

    if let Some(ref old) = previous {
        let _ = app.global_shortcut().unregister(old.as_str());
    }

    let shortcut_owned = shortcut.to_string();
    app.global_shortcut()
        .on_shortcut(shortcut, on_overlay_interactive_shortcut)
        .map_err(|e| {
            if let Some(ref old) = previous {
                let _ = app
                    .global_shortcut()
                    .on_shortcut(old.as_str(), on_overlay_interactive_shortcut);
                if let Ok(mut guard) = REGISTERED_INTERACTIVE_SHORTCUT.lock() {
                    *guard = Some(old.clone());
                }
            }
            e.to_string()
        })?;

    if let Ok(mut guard) = REGISTERED_INTERACTIVE_SHORTCUT.lock() {
        *guard = Some(shortcut_owned);
    }

    Ok(())
}

/// Remap the always-on show/hide shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_visibility_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("shortcut must not be empty".into());
    }

    apply_visibility_shortcut(&app, trimmed)?;
    settings::save_overlay_visibility_shortcut(&app, trimmed)?;
    Ok(trimmed.to_string())
}

/// Remap the interactive-mode (click-through) shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_interactive_shortcut(
    app: AppHandle,
    shortcut: String,
) -> Result<String, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("shortcut must not be empty".into());
    }

    apply_interactive_shortcut(&app, trimmed)?;
    settings::save_overlay_interactive_shortcut(&app, trimmed)?;
    Ok(trimmed.to_string())
}
