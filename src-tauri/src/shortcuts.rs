use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

use crate::auth::{create_window, has_stored_session};
use crate::settings;

const OVERLAY_LABEL: &str = "overlay";

static REGISTERED_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);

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
        }
    }
}

fn on_overlay_visibility_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        toggle_overlay_visibility(app);
    }
}

/// Always register the show/hide shortcut from the settings store.
pub(crate) fn register_overlay_visibility_shortcut(app: &AppHandle) -> Result<(), String> {
    let shortcut = settings::overlay_visibility_shortcut(app);
    apply_shortcut(app, &shortcut)
}

fn apply_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let previous = REGISTERED_SHORTCUT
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
            // Best-effort restore of the previous binding if the new one fails.
            if let Some(ref old) = previous {
                let _ = app
                    .global_shortcut()
                    .on_shortcut(old.as_str(), on_overlay_visibility_shortcut);
                if let Ok(mut guard) = REGISTERED_SHORTCUT.lock() {
                    *guard = Some(old.clone());
                }
            }
            e.to_string()
        })?;

    if let Ok(mut guard) = REGISTERED_SHORTCUT.lock() {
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

    apply_shortcut(&app, trimmed)?;
    settings::save_overlay_visibility_shortcut(&app, trimmed)?;
    Ok(trimmed.to_string())
}
