//! Overlay window preferences: always-on-top and launch-hidden.
//!
//! Each setter persists to the settings store and applies immediately where
//! that makes sense (always-on-top); launch-hidden only affects a launch at
//! system startup.

use tauri::{AppHandle, Manager};

use crate::settings_store;
use crate::window_label;

const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const LAUNCH_HIDDEN_KEY: &str = "launchHidden";

const DEFAULT_ALWAYS_ON_TOP: bool = true;
const DEFAULT_LAUNCH_HIDDEN: bool = false;

/// Stored override, else default.
#[tauri::command]
pub fn get_always_on_top(app: AppHandle) -> bool {
    always_on_top(&app)
}

/// Persist override and apply to the overlay window.
#[tauri::command]
pub fn set_always_on_top(app: AppHandle, value: bool) -> Result<(), String> {
    settings_store::save_bool(&app, ALWAYS_ON_TOP_KEY, value)?;
    if let Some(window) = app.get_webview_window(window_label::OVERLAY) {
        window.set_always_on_top(value).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Stored override, else default.
#[tauri::command]
pub fn get_launch_hidden(app: AppHandle) -> bool {
    launch_hidden(&app)
}

/// Persist override — takes effect the next time the OS starts the app at
/// system startup.
#[tauri::command]
pub fn set_launch_hidden(app: AppHandle, value: bool) -> Result<(), String> {
    settings_store::save_bool(&app, LAUNCH_HIDDEN_KEY, value)
}

/// Read the overlay always-on-top preference from the settings store.
pub(super) fn always_on_top(app: &AppHandle) -> bool {
    settings_store::read_bool(app, ALWAYS_ON_TOP_KEY, DEFAULT_ALWAYS_ON_TOP)
}

/// Whether the overlay should start hidden when the OS starts the app.
pub(super) fn launch_hidden(app: &AppHandle) -> bool {
    settings_store::read_bool(app, LAUNCH_HIDDEN_KEY, DEFAULT_LAUNCH_HIDDEN)
}
