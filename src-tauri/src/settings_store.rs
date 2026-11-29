//! Shared access to the `settings.json` store.
//!
//! This module only knows how to read/write the store file. Each feature owns
//! its own keys, defaults, and value shapes (`shortcuts/`, `overlay/prefs.rs`,
//! `overlay/placement.rs`, `game/prefs.rs`, `autostart.rs`).

use serde::de::DeserializeOwned;
use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";

/// Stored value for `key`, if present and deserializable as `T`.
pub(crate) fn read_value<T: DeserializeOwned>(app: &AppHandle, key: &str) -> Option<T> {
    let store = app.store(SETTINGS_FILE).ok()?;
    let value = store.get(key)?;
    serde_json::from_value(value).ok()
}

/// Serialize `value` under `key` and persist the store to disk.
pub(crate) fn save_value<T: Serialize + ?Sized>(
    app: &AppHandle,
    key: &str,
    value: &T,
) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    let value = serde_json::to_value(value).map_err(|e| e.to_string())?;
    store.set(key, value);
    store.save().map_err(|e| e.to_string())
}

pub(crate) fn read_bool(app: &AppHandle, key: &str, default: bool) -> bool {
    read_value(app, key).unwrap_or(default)
}

pub(crate) fn save_bool(app: &AppHandle, key: &str, value: bool) -> Result<(), String> {
    save_value(app, key, &value)
}
