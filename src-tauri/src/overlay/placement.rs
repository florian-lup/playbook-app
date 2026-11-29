//! Overlay placement: the preferred monitor (a setting) and the window
//! position (kept by the window-state plugin, outside `settings.json`).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, WebviewWindow, WindowEvent, Wry};
use tauri_plugin_window_state::{AppHandleExt, StateFlags, WindowExt};

use crate::settings_store;
use crate::window_label;

const OVERLAY_MONITOR_KEY: &str = "overlayMonitor";

const MOVE_SAVE_DEBOUNCE_MS: u64 = 150;

/// What the window-state plugin saves and restores for the overlay.
const SAVED_STATE: StateFlags = StateFlags::POSITION;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    /// Stable id used in settings (`null` for primary when the OS has no name).
    pub name: Option<String>,
    pub label: String,
    pub is_primary: bool,
}

/// The window-state plugin, set up to keep the overlay's position only.
///
/// It does not restore the overlay on creation: `apply_overlay_placement`
/// does, after putting the window on the preferred monitor.
pub(crate) fn window_state_plugin() -> TauriPlugin<Wry> {
    tauri_plugin_window_state::Builder::new()
        .with_state_flags(SAVED_STATE)
        .with_denylist(&[window_label::AUTH])
        .skip_initial_state(window_label::OVERLAY)
        .build()
}

/// Connected monitors for the System settings picker (primary first).
#[tauri::command]
pub fn list_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let primary = app.primary_monitor().map_err(|e| e.to_string())?;

    let mut result = Vec::with_capacity(monitors.len().max(1));

    if let Some(ref primary_mon) = primary {
        result.push(monitor_info(primary_mon, 0, true));

        for (index, monitor) in monitors.iter().enumerate() {
            if is_same_monitor(monitor, primary_mon) {
                continue;
            }
            // Nameless secondaries cannot be selected uniquely (picker uses name).
            if monitor.name().is_none() {
                continue;
            }
            result.push(monitor_info(monitor, index, false));
        }
    } else {
        for (index, monitor) in monitors.iter().enumerate() {
            result.push(monitor_info(monitor, index, index == 0));
        }
    }

    Ok(result)
}

/// Preferred overlay monitor (`None` = primary). Only the picker changes it;
/// dragging the overlay to another monitor does not.
#[tauri::command]
pub fn get_overlay_monitor(app: AppHandle) -> Option<String> {
    stored_monitor(&app)
}

/// Persist the preferred monitor and center the overlay on it now.
#[tauri::command]
pub fn set_overlay_monitor(app: AppHandle, name: Option<String>) -> Result<(), String> {
    save_monitor(&app, name.as_deref())?;

    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return Ok(());
    };

    let monitor = resolve_target_monitor(&app, name.as_deref())?;
    // The move listener saves the new position.
    center_on_monitor(&window, &monitor)
}

/// Place a new overlay window on the preferred monitor.
///
/// A saved position is kept only when it still lies on that monitor. Dragging
/// the overlay onto another display does not change the preference, so the
/// next launch returns to the monitor chosen in Settings.
pub(super) fn apply_overlay_placement(
    app: &AppHandle,
    window: &WebviewWindow,
) -> Result<(), String> {
    let monitor = resolve_target_monitor(app, stored_monitor(app).as_deref())?;
    center_on_monitor(window, &monitor)?;
    let restored = window.restore_state(SAVED_STATE).is_ok();
    if restored && !window_on_monitor(window, &monitor)? {
        center_on_monitor(window, &monitor)?;
    }
    Ok(())
}

/// Debounced `Moved` listener — writes the position to disk as the overlay
/// moves, so keeping it does not depend on the app exiting cleanly.
pub(super) fn attach_placement_listener(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    let pending: Arc<Mutex<Option<tauri::async_runtime::JoinHandle<()>>>> =
        Arc::new(Mutex::new(None));

    window.on_window_event(move |event| {
        if !matches!(event, WindowEvent::Moved(_)) {
            return;
        }

        let mut guard = match pending.lock() {
            Ok(g) => g,
            Err(_) => return,
        };
        if let Some(handle) = guard.take() {
            handle.abort();
        }

        let app = app.clone();
        *guard = Some(tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(MOVE_SAVE_DEBOUNCE_MS)).await;
            let _ = app.save_window_state(SAVED_STATE);
        }));
    });
}

// --- Persistence (settings.json) ---

/// Preferred overlay monitor name (`None` = primary).
fn stored_monitor(app: &AppHandle) -> Option<String> {
    settings_store::read_value::<String>(app, OVERLAY_MONITOR_KEY).filter(|s| !s.is_empty())
}

/// `None` (stored as `null`) means primary.
fn save_monitor(app: &AppHandle, name: Option<&str>) -> Result<(), String> {
    let name = name.filter(|n| !n.is_empty());
    settings_store::save_value(app, OVERLAY_MONITOR_KEY, &name)
}

// --- Geometry helpers ---

fn monitor_info(monitor: &Monitor, index: usize, is_primary: bool) -> MonitorInfo {
    let name = monitor.name().cloned();
    let label = if is_primary {
        "Primary".to_string()
    } else if let Some(ref n) = name {
        n.clone()
    } else {
        format!("Display {}", index + 1)
    };
    MonitorInfo {
        name,
        label,
        is_primary,
    }
}

fn is_same_monitor(a: &Monitor, b: &Monitor) -> bool {
    match (a.name(), b.name()) {
        (Some(an), Some(bn)) if an == bn => true,
        _ => a.position() == b.position() && a.size() == b.size(),
    }
}

fn find_monitor_by_name(app: &AppHandle, name: &str) -> Result<Option<Monitor>, String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    Ok(monitors
        .into_iter()
        .find(|m| m.name().is_some_and(|n| n == name)))
}

fn resolve_target_monitor(app: &AppHandle, name: Option<&str>) -> Result<Monitor, String> {
    if let Some(name) = name {
        if let Some(monitor) = find_monitor_by_name(app, name)? {
            return Ok(monitor);
        }
    }

    app.primary_monitor()
        .map_err(|e| e.to_string())?
        .or_else(|| app.available_monitors().ok()?.into_iter().next())
        .ok_or_else(|| "no monitors available".to_string())
}

fn window_on_monitor(window: &WebviewWindow, monitor: &Monitor) -> Result<bool, String> {
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let center_x = pos.x.saturating_add(size.width as i32 / 2);
    let center_y = pos.y.saturating_add(size.height as i32 / 2);
    Ok(monitor_contains_point(monitor, center_x, center_y))
}

fn monitor_contains_point(monitor: &Monitor, x: i32, y: i32) -> bool {
    let origin = monitor.position();
    let size = monitor.size();
    let right = origin.x.saturating_add(size.width as i32);
    let bottom = origin.y.saturating_add(size.height as i32);
    x >= origin.x && x < right && y >= origin.y && y < bottom
}

fn center_on_monitor(window: &WebviewWindow, monitor: &Monitor) -> Result<(), String> {
    let outer = window.outer_size().map_err(|e| e.to_string())?;
    let work = monitor.work_area();
    let x = work.position.x + (work.size.width as i32 - outer.width as i32) / 2;
    let y = work.position.y + (work.size.height as i32 - outer.height as i32) / 2;
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|e| e.to_string())
}
