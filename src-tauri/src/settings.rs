use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";
const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const DEFAULT_ALWAYS_ON_TOP: bool = true;

/// Read the overlay always-on-top preference from the shared settings store.
/// Falls back to `true` when missing or unreadable (matches frontend default).
pub fn always_on_top(app: &AppHandle) -> bool {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return DEFAULT_ALWAYS_ON_TOP;
    };

    match store.get(ALWAYS_ON_TOP_KEY) {
        Some(value) => value.as_bool().unwrap_or(DEFAULT_ALWAYS_ON_TOP),
        None => DEFAULT_ALWAYS_ON_TOP,
    }
}
