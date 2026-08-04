use std::sync::OnceLock;

use tauri::{AppHandle, Manager};

use crate::window_label;

const ALWAYS_ON_TOP_KEY: &str = "alwaysOnTop";
const LAUNCH_HIDDEN_KEY: &str = "launchHidden";
const HARDWARE_ACCELERATION_KEY: &str = "hardwareAcceleration";

const DEFAULT_ALWAYS_ON_TOP: bool = true;
const DEFAULT_LAUNCH_HIDDEN: bool = false;
const DEFAULT_HARDWARE_ACCELERATION: bool = true;

/// Hardware-acceleration value recorded at process startup (for UI restart hints).
static APPLIED_HARDWARE_ACCELERATION: OnceLock<bool> = OnceLock::new();

/// Stored override, else default.
#[tauri::command]
pub fn get_always_on_top(app: AppHandle) -> bool {
    always_on_top(&app)
}

/// Persist override and apply to the overlay window.
#[tauri::command]
pub fn set_always_on_top(app: AppHandle, value: bool) -> Result<(), String> {
    super::save_bool(&app, ALWAYS_ON_TOP_KEY, value)?;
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

/// Persist override — takes effect on the next cold launch of the overlay.
#[tauri::command]
pub fn set_launch_hidden(app: AppHandle, value: bool) -> Result<(), String> {
    super::save_bool(&app, LAUNCH_HIDDEN_KEY, value)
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
    super::save_bool(&app, HARDWARE_ACCELERATION_KEY, value)
}

/// Read the overlay always-on-top preference from the shared settings store.
pub(crate) fn always_on_top(app: &AppHandle) -> bool {
    super::read_bool(app, ALWAYS_ON_TOP_KEY, DEFAULT_ALWAYS_ON_TOP)
}

/// Whether the overlay should start hidden on cold launch.
pub(crate) fn launch_hidden(app: &AppHandle) -> bool {
    super::read_bool(app, LAUNCH_HIDDEN_KEY, DEFAULT_LAUNCH_HIDDEN)
}

/// Whether the webview should use GPU / hardware acceleration (default on).
pub(crate) fn hardware_acceleration(app: &AppHandle) -> bool {
    super::read_bool(
        app,
        HARDWARE_ACCELERATION_KEY,
        DEFAULT_HARDWARE_ACCELERATION,
    )
}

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
