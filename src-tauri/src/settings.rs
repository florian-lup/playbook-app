use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";
const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const DEFAULT_ALWAYS_ON_TOP: bool = true;
pub const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";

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

/// Read `shortcuts.overlayVisibility` from the shared settings store.
pub fn overlay_visibility_shortcut(app: &AppHandle) -> String {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return DEFAULT_OVERLAY_VISIBILITY_SHORTCUT.to_string();
    };

    if let Some(shortcuts) = store.get(SHORTCUTS_KEY) {
        if let Some(value) = shortcuts
            .get(OVERLAY_VISIBILITY_KEY)
            .and_then(|v| v.as_str())
        {
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }

    DEFAULT_OVERLAY_VISIBILITY_SHORTCUT.to_string()
}

pub fn save_overlay_visibility_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;

    let mut shortcuts = store
        .get(SHORTCUTS_KEY)
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();

    shortcuts.insert(
        OVERLAY_VISIBILITY_KEY.to_string(),
        serde_json::Value::String(shortcut.to_string()),
    );

    store.set(SHORTCUTS_KEY, serde_json::Value::Object(shortcuts));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
