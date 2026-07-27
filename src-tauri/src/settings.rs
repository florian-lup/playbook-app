use tauri::{AppHandle, Manager};
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";
const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const LAUNCH_HIDDEN_KEY: &str = "launchHidden";
const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const OVERLAY_INTERACTIVE_KEY: &str = "overlayInteractive";
const OVERLAY_LABEL: &str = "overlay";

const DEFAULT_ALWAYS_ON_TOP: bool = true;
const DEFAULT_LAUNCH_HIDDEN: bool = false;
const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";
const DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT: &str = "Shift+Space";

/// Stored override, else default.
#[tauri::command]
pub fn get_always_on_top(app: AppHandle) -> bool {
    always_on_top(&app)
}

/// Persist override and apply to the overlay window.
#[tauri::command]
pub fn set_always_on_top(app: AppHandle, value: bool) -> Result<(), String> {
    save_bool(&app, ALWAYS_ON_TOP_KEY, value)?;
    if let Some(window) = app.get_webview_window(OVERLAY_LABEL) {
        window.set_always_on_top(value).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Stored override, else default.
#[tauri::command]
pub fn get_launch_hidden(app: AppHandle) -> bool {
    launch_hidden(&app)
}

/// Persist override — takes effect on the next cold launch of the overlay.
#[tauri::command]
pub fn set_launch_hidden(app: AppHandle, value: bool) -> Result<(), String> {
    save_bool(&app, LAUNCH_HIDDEN_KEY, value)
}

/// Stored override, else default.
#[tauri::command]
pub fn get_overlay_visibility_shortcut(app: AppHandle) -> String {
    overlay_visibility_shortcut(&app)
}

/// Stored override, else default.
#[tauri::command]
pub fn get_overlay_interactive_shortcut(app: AppHandle) -> String {
    overlay_interactive_shortcut(&app)
}

/// Read the overlay always-on-top preference from the shared settings store.
pub(crate) fn always_on_top(app: &AppHandle) -> bool {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return DEFAULT_ALWAYS_ON_TOP;
    };

    match store.get(ALWAYS_ON_TOP_KEY) {
        Some(value) => value.as_bool().unwrap_or(DEFAULT_ALWAYS_ON_TOP),
        None => DEFAULT_ALWAYS_ON_TOP,
    }
}

/// Whether the overlay should start hidden on cold launch.
pub(crate) fn launch_hidden(app: &AppHandle) -> bool {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return DEFAULT_LAUNCH_HIDDEN;
    };

    match store.get(LAUNCH_HIDDEN_KEY) {
        Some(value) => value.as_bool().unwrap_or(DEFAULT_LAUNCH_HIDDEN),
        None => DEFAULT_LAUNCH_HIDDEN,
    }
}

/// Read `shortcuts.overlayVisibility` from the shared settings store.
pub(crate) fn overlay_visibility_shortcut(app: &AppHandle) -> String {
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

pub(crate) fn save_overlay_visibility_shortcut(
    app: &AppHandle,
    shortcut: &str,
) -> Result<(), String> {
    save_shortcut(app, OVERLAY_VISIBILITY_KEY, shortcut)
}

/// Read `shortcuts.overlayInteractive` from the shared settings store.
pub(crate) fn overlay_interactive_shortcut(app: &AppHandle) -> String {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT.to_string();
    };

    if let Some(shortcuts) = store.get(SHORTCUTS_KEY) {
        if let Some(value) = shortcuts
            .get(OVERLAY_INTERACTIVE_KEY)
            .and_then(|v| v.as_str())
        {
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }

    DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT.to_string()
}

pub(crate) fn save_overlay_interactive_shortcut(
    app: &AppHandle,
    shortcut: &str,
) -> Result<(), String> {
    save_shortcut(app, OVERLAY_INTERACTIVE_KEY, shortcut)
}

fn save_bool(app: &AppHandle, key: &str, value: bool) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    store.set(key, serde_json::Value::Bool(value));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

fn save_shortcut(app: &AppHandle, key: &str, shortcut: &str) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;

    let mut shortcuts = store
        .get(SHORTCUTS_KEY)
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();

    shortcuts.insert(
        key.to_string(),
        serde_json::Value::String(shortcut.to_string()),
    );

    store.set(SHORTCUTS_KEY, serde_json::Value::Object(shortcuts));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
