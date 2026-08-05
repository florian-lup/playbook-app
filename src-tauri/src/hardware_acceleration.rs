//! Hardware / GPU acceleration preference and WebView2 flags.
//!
//! App-wide (affects every webview, not just the overlay), so it lives at the
//! root rather than under `overlay/`.

use tauri::{AppHandle, Manager, State};

use crate::settings_store;

const HARDWARE_ACCELERATION_KEY: &str = "hardwareAcceleration";
const DEFAULT_HARDWARE_ACCELERATION: bool = true;

/// Hardware-acceleration value recorded at process startup (for UI restart
/// hints). Managed state, set once by [`apply_hardware_acceleration`].
pub(crate) struct AppliedHardwareAcceleration(bool);

/// Stored override, else default.
#[tauri::command]
pub fn get_hardware_acceleration(app: AppHandle) -> bool {
    hardware_acceleration(&app)
}

/// Persist override — takes effect on the next app restart (WebView args).
#[tauri::command]
pub fn set_hardware_acceleration(app: AppHandle, value: bool) -> Result<(), String> {
    settings_store::save_bool(&app, HARDWARE_ACCELERATION_KEY, value)
}

/// Value actually applied to the WebView at process startup. Unlike the
/// stored setting, this stays accurate after the overlay window is recreated
/// mid-session, so the UI can show a correct "restart required" hint.
#[tauri::command]
pub fn get_applied_hardware_acceleration(state: State<AppliedHardwareAcceleration>) -> bool {
    state.0
}

/// Whether the webview should use GPU / hardware acceleration (default on).
fn hardware_acceleration(app: &AppHandle) -> bool {
    settings_store::read_bool(
        app,
        HARDWARE_ACCELERATION_KEY,
        DEFAULT_HARDWARE_ACCELERATION,
    )
}

/// Record the stored preference and, on Windows, apply WebView2 GPU flags.
///
/// Must run before any webview is created. Changing the setting mid-session
/// requires an app restart to take effect. The `--disable-gpu` browser arg is
/// WebView2-only; other platforms only record the applied-value snapshot.
pub(crate) fn apply_hardware_acceleration(app: &AppHandle) {
    let enabled = hardware_acceleration(app);
    app.manage(AppliedHardwareAcceleration(enabled));

    if enabled {
        return;
    }

    // WebView2 reads this when the browser environment is created.
    #[cfg(windows)]
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--disable-gpu");
}
