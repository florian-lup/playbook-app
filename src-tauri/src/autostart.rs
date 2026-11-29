//! Auto launch at system startup.
//!
//! The OS registration is the source of truth for whether auto launch is on.
//! The stored flag only records that a choice exists, so the default is
//! applied once and a user who turned auto launch off is not signed up again.

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::settings_store;

const AUTO_LAUNCH_KEY: &str = "autoLaunch";

const DEFAULT_AUTO_LAUNCH: bool = true;

/// Passed to the app by the OS startup entry, so a launch at system startup
/// can be told apart from the user opening the app.
const STARTUP_ARG: &str = "--autostart";

/// The autostart plugin, registering the app with `STARTUP_ARG`.
pub(crate) fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_autostart::Builder::new()
        .args([STARTUP_ARG])
        .build()
}

/// Whether the OS started this process at system startup.
pub(crate) fn launched_at_startup() -> bool {
    std::env::args().any(|arg| arg == STARTUP_ARG)
}

/// Startup: apply the default on first run, and keep an existing
/// registration pointing at this exe with `STARTUP_ARG`.
pub(crate) fn sync(app: &AppHandle) {
    // A dev build would register its own exe under the installed app's name.
    if tauri::is_dev() {
        return;
    }

    if stored(app).is_none() {
        if let Err(err) = set(app, DEFAULT_AUTO_LAUNCH) {
            eprintln!("failed to apply the auto launch default: {err}");
        }
        return;
    }

    // An entry written by an earlier build has no `STARTUP_ARG`, and the exe
    // may have moved since. Left alone when the user has auto launch off.
    let manager = app.autolaunch();
    if manager.is_enabled().unwrap_or(false) {
        if let Err(err) = manager.enable() {
            eprintln!("failed to refresh the auto launch entry: {err}");
        }
    }
}

/// OS registration state, else the stored choice, else the default.
#[tauri::command]
pub fn get_auto_launch(app: AppHandle) -> bool {
    app.autolaunch()
        .is_enabled()
        .unwrap_or_else(|_| stored(&app).unwrap_or(DEFAULT_AUTO_LAUNCH))
}

/// Register or unregister the app with the OS, then persist the choice.
#[tauri::command]
pub fn set_auto_launch(app: AppHandle, value: bool) -> Result<(), String> {
    set(&app, value)
}

fn set(app: &AppHandle, value: bool) -> Result<(), String> {
    let manager = app.autolaunch();
    if value {
        manager.enable().map_err(|e| e.to_string())?;
    } else if manager.is_enabled().map_err(|e| e.to_string())? {
        // Removing an entry that is not there fails, so only disable one that is.
        manager.disable().map_err(|e| e.to_string())?;
    }
    settings_store::save_bool(app, AUTO_LAUNCH_KEY, value)
}

/// The stored choice (`None` until the default is applied or the user chooses).
fn stored(app: &AppHandle) -> Option<bool> {
    settings_store::read_value(app, AUTO_LAUNCH_KEY)
}
