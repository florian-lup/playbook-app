use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";
const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const LAUNCH_HIDDEN_KEY: &str = "launchHidden";
const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const OVERLAY_INTERACTIVE_KEY: &str = "overlayInteractive";

const DEFAULT_ALWAYS_ON_TOP: bool = true;
const DEFAULT_LAUNCH_HIDDEN: bool = false;
const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";
const DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT: &str = "Shift+Space";

/// Defaults owned by Rust for settings that the native layer also reads.
/// If these change, update `NATIVE_FALLBACK` in `src/lib/settings/store.ts`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeSettingsDefaults {
    pub always_on_top: bool,
    pub launch_hidden: bool,
    pub overlay_visibility_shortcut: String,
    pub overlay_interactive_shortcut: String,
}

#[tauri::command]
pub fn get_native_settings_defaults() -> NativeSettingsDefaults {
    NativeSettingsDefaults {
        always_on_top: DEFAULT_ALWAYS_ON_TOP,
        launch_hidden: DEFAULT_LAUNCH_HIDDEN,
        overlay_visibility_shortcut: DEFAULT_OVERLAY_VISIBILITY_SHORTCUT.to_string(),
        overlay_interactive_shortcut: DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT.to_string(),
    }
}

/// Read the overlay always-on-top preference from the shared settings store.
/// Falls back to the Rust-owned default when missing or unreadable.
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
/// Falls back to the Rust-owned default when missing or unreadable.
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
