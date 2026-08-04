use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_store::StoreExt;

const SETTINGS_FILE: &str = "settings.json";
const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const LAUNCH_HIDDEN_KEY: &str = "launchHidden";
const HARDWARE_ACCELERATION_KEY: &str = "hardwareAcceleration";
const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const OVERLAY_INTERACTIVE_KEY: &str = "overlayInteractive";
const DICTATION_KEY: &str = "dictation";
const NEW_CHAT_KEY: &str = "newChat";
const OVERLAY_MONITOR_KEY: &str = "overlayMonitor";
const OVERLAY_POSITION_KEY: &str = "overlayPosition";
const OVERLAY_LABEL: &str = "overlay";

const DEFAULT_ALWAYS_ON_TOP: bool = true;
const DEFAULT_LAUNCH_HIDDEN: bool = false;
const DEFAULT_HARDWARE_ACCELERATION: bool = true;
const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";
const DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT: &str = "Shift+Space";
const DEFAULT_DICTATION_SHORTCUT: &str = "Control+Shift+Space";
const DEFAULT_NEW_CHAT_SHORTCUT: &str = "Control+Shift+N";

/// Absolute physical outer position of the overlay window.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct OverlayPosition {
    pub x: i32,
    pub y: i32,
}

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
pub fn get_hardware_acceleration(app: AppHandle) -> bool {
    hardware_acceleration(&app)
}

/// Value actually applied to the WebView at process startup. Unlike the
/// stored setting, this stays accurate after the overlay window is recreated
/// mid-session, so the UI can show a correct "restart required" hint.
#[tauri::command]
pub fn get_applied_hardware_acceleration() -> bool {
    *APPLIED_HARDWARE_ACCELERATION
        .get()
        .unwrap_or(&DEFAULT_HARDWARE_ACCELERATION)
}

/// Persist override — takes effect on the next app restart (WebView args).
#[tauri::command]
pub fn set_hardware_acceleration(app: AppHandle, value: bool) -> Result<(), String> {
    save_bool(&app, HARDWARE_ACCELERATION_KEY, value)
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

/// Stored override, else default.
#[tauri::command]
pub fn get_dictation_shortcut(app: AppHandle) -> String {
    dictation_shortcut(&app)
}

/// Stored override, else default.
#[tauri::command]
pub fn get_new_chat_shortcut(app: AppHandle) -> String {
    new_chat_shortcut(&app)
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

/// Whether the webview should use GPU / hardware acceleration (default on).
pub(crate) fn hardware_acceleration(app: &AppHandle) -> bool {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return DEFAULT_HARDWARE_ACCELERATION;
    };

    match store.get(HARDWARE_ACCELERATION_KEY) {
        Some(value) => value.as_bool().unwrap_or(DEFAULT_HARDWARE_ACCELERATION),
        None => DEFAULT_HARDWARE_ACCELERATION,
    }
}

/// Hardware-acceleration value recorded at process startup (for UI restart hints).
static APPLIED_HARDWARE_ACCELERATION: OnceLock<bool> = OnceLock::new();

/// Record the stored preference and, on Windows, apply WebView2 GPU flags.
///
/// Must run before any webview is created. Changing the setting mid-session
/// requires an app restart to take effect. The `--disable-gpu` browser arg is
/// WebView2-only; other platforms only update the applied-value snapshot.
pub(crate) fn apply_hardware_acceleration(app: &AppHandle) {
    let enabled = hardware_acceleration(app);
    let _ = APPLIED_HARDWARE_ACCELERATION.set(enabled);

    if enabled {
        return;
    }

    // WebView2 reads this when the browser environment is created.
    #[cfg(windows)]
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--disable-gpu");
}

/// Read `shortcuts.overlayVisibility` from the shared settings store.
pub(crate) fn overlay_visibility_shortcut(app: &AppHandle) -> String {
    read_shortcut(
        app,
        OVERLAY_VISIBILITY_KEY,
        DEFAULT_OVERLAY_VISIBILITY_SHORTCUT,
    )
}

pub(crate) fn save_overlay_visibility_shortcut(
    app: &AppHandle,
    shortcut: &str,
) -> Result<(), String> {
    save_shortcut(app, OVERLAY_VISIBILITY_KEY, shortcut)
}

/// Read `shortcuts.overlayInteractive` from the shared settings store.
pub(crate) fn overlay_interactive_shortcut(app: &AppHandle) -> String {
    read_shortcut(
        app,
        OVERLAY_INTERACTIVE_KEY,
        DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT,
    )
}

pub(crate) fn save_overlay_interactive_shortcut(
    app: &AppHandle,
    shortcut: &str,
) -> Result<(), String> {
    save_shortcut(app, OVERLAY_INTERACTIVE_KEY, shortcut)
}

/// Read `shortcuts.dictation` from the shared settings store.
pub(crate) fn dictation_shortcut(app: &AppHandle) -> String {
    read_shortcut(app, DICTATION_KEY, DEFAULT_DICTATION_SHORTCUT)
}

pub(crate) fn save_dictation_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    save_shortcut(app, DICTATION_KEY, shortcut)
}

/// Read `shortcuts.newChat` from the shared settings store.
pub(crate) fn new_chat_shortcut(app: &AppHandle) -> String {
    read_shortcut(app, NEW_CHAT_KEY, DEFAULT_NEW_CHAT_SHORTCUT)
}

pub(crate) fn save_new_chat_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    save_shortcut(app, NEW_CHAT_KEY, shortcut)
}

fn read_shortcut(app: &AppHandle, key: &str, default: &str) -> String {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return default.to_string();
    };

    if let Some(shortcuts) = store.get(SHORTCUTS_KEY) {
        if let Some(value) = shortcuts.get(key).and_then(|v| v.as_str()) {
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }

    default.to_string()
}

/// Preferred overlay monitor name (`None` = primary).
pub(crate) fn overlay_monitor(app: &AppHandle) -> Option<String> {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return None;
    };

    match store.get(OVERLAY_MONITOR_KEY) {
        Some(value) if value.is_null() => None,
        Some(value) => value.as_str().filter(|s| !s.is_empty()).map(str::to_string),
        None => None,
    }
}

pub(crate) fn save_overlay_monitor(app: &AppHandle, name: Option<&str>) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    match name {
        Some(name) if !name.is_empty() => {
            store.set(
                OVERLAY_MONITOR_KEY,
                serde_json::Value::String(name.to_string()),
            );
        }
        _ => {
            store.set(OVERLAY_MONITOR_KEY, serde_json::Value::Null);
        }
    }
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}

/// Last known physical outer position (`None` if never saved).
pub(crate) fn overlay_position(app: &AppHandle) -> Option<OverlayPosition> {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return None;
    };

    let value = store.get(OVERLAY_POSITION_KEY)?;
    serde_json::from_value(value).ok()
}

pub(crate) fn save_overlay_position(
    app: &AppHandle,
    position: OverlayPosition,
) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    let value = serde_json::to_value(position).map_err(|e| e.to_string())?;
    store.set(OVERLAY_POSITION_KEY, value);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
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
