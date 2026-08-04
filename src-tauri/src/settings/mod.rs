mod placement;
mod prefs;
mod shortcuts;

use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

pub(crate) use prefs::{always_on_top, apply_hardware_acceleration, launch_hidden};
pub use prefs::{
    get_always_on_top, get_applied_hardware_acceleration, get_hardware_acceleration,
    get_launch_hidden, set_always_on_top, set_hardware_acceleration, set_launch_hidden,
};

pub(crate) use shortcuts::ShortcutKind;
pub use shortcuts::{
    get_dictation_shortcut, get_new_chat_shortcut, get_overlay_interactive_shortcut,
    get_overlay_visibility_shortcut,
};

pub(crate) use placement::{
    overlay_monitor, overlay_position, save_overlay_monitor, save_overlay_position, OverlayPosition,
};

pub(super) const SETTINGS_FILE: &str = "settings.json";

pub(super) fn read_bool(app: &AppHandle, key: &str, default: bool) -> bool {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return default;
    };

    match store.get(key) {
        Some(value) => value.as_bool().unwrap_or(default),
        None => default,
    }
}

pub(super) fn save_bool(app: &AppHandle, key: &str, value: bool) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    store.set(key, serde_json::Value::Bool(value));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
