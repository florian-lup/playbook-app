//! Shared access to the `settings.json` store.
//!
//! This module only knows how to read/write the store file. Each feature owns
//! its own keys, defaults, and value shapes (`shortcuts.rs`,
//! `hardware_acceleration.rs`, `overlay/prefs.rs`, `overlay/placement.rs`).

use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

pub(crate) const SETTINGS_FILE: &str = "settings.json";

pub(crate) fn read_bool(app: &AppHandle, key: &str, default: bool) -> bool {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return default;
    };

    match store.get(key) {
        Some(value) => value.as_bool().unwrap_or(default),
        None => default,
    }
}

pub(crate) fn save_bool(app: &AppHandle, key: &str, value: bool) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    store.set(key, serde_json::Value::Bool(value));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
