//! Overlay placement: monitor/position persistence and geometry apply.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, WebviewWindow, WindowEvent};
use tauri_plugin_store::StoreExt;

use crate::settings_store::SETTINGS_FILE;
use crate::window_label;

const OVERLAY_MONITOR_KEY: &str = "overlayMonitor";
const OVERLAY_POSITION_KEY: &str = "overlayPosition";

const MOVE_SAVE_DEBOUNCE_MS: u64 = 150;

/// Absolute physical outer position of the overlay window.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
struct OverlayPosition {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    /// Stable id used in settings (`null` for primary when the OS has no name).
    pub name: Option<String>,
    pub label: String,
    pub is_primary: bool,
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

/// Stored overlay monitor preference (`None` = primary).
#[tauri::command]
pub fn get_overlay_monitor(app: AppHandle) -> Option<String> {
    stored_monitor(&app)
}

/// Persist the target monitor, center the overlay on it immediately, and save position.
#[tauri::command]
pub fn set_overlay_monitor(app: AppHandle, name: Option<String>) -> Result<(), String> {
    save_monitor(&app, name.as_deref())?;

    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return Ok(());
    };

    let monitor = resolve_target_monitor(&app, name.as_deref())?;
    center_on_monitor(&window, &monitor)?;
    save_current_placement(&app, &window)?;
    Ok(())
}

/// Place the overlay from saved settings (position first, else center on target monitor).
pub(super) fn apply_overlay_placement(
    app: &AppHandle,
    window: &WebviewWindow,
) -> Result<(), String> {
    if let Some(pos) = stored_position(app) {
        if position_on_any_monitor(app, pos)? {
            window
                .set_position(PhysicalPosition::new(pos.x, pos.y))
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
    }

    let monitor = resolve_target_monitor(app, stored_monitor(app).as_deref())?;
    center_on_monitor(window, &monitor)?;
    save_current_placement(app, window)?;
    Ok(())
}

/// Debounced `Moved` listener — persists outer position and detected monitor.
pub(super) fn attach_placement_listener(window: &WebviewWindow) {
    let app = window.app_handle().clone();
    let label = window.label().to_string();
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
        let label = label.clone();
        *guard = Some(tauri::async_runtime::spawn(async move {
            tokio::time::sleep(Duration::from_millis(MOVE_SAVE_DEBOUNCE_MS)).await;
            if let Some(window) = app.get_webview_window(&label) {
                let _ = save_current_placement(&app, &window);
            }
        }));
    });
}

// --- Persistence (settings.json) ---

/// Preferred overlay monitor name (`None` = primary).
fn stored_monitor(app: &AppHandle) -> Option<String> {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return None;
    };

    match store.get(OVERLAY_MONITOR_KEY) {
        Some(value) if value.is_null() => None,
        Some(value) => value.as_str().filter(|s| !s.is_empty()).map(str::to_string),
        None => None,
    }
}

fn save_monitor(app: &AppHandle, name: Option<&str>) -> Result<(), String> {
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
fn stored_position(app: &AppHandle) -> Option<OverlayPosition> {
    let Ok(store) = app.store(SETTINGS_FILE) else {
        return None;
    };

    let value = store.get(OVERLAY_POSITION_KEY)?;
    serde_json::from_value(value).ok()
}

fn save_position(app: &AppHandle, position: OverlayPosition) -> Result<(), String> {
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;
    let value = serde_json::to_value(position).map_err(|e| e.to_string())?;
    store.set(OVERLAY_POSITION_KEY, value);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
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

fn monitor_contains_point(monitor: &Monitor, x: i32, y: i32) -> bool {
    let pos = monitor.position();
    let size = monitor.size();
    let right = pos.x.saturating_add(size.width as i32);
    let bottom = pos.y.saturating_add(size.height as i32);
    x >= pos.x && x < right && y >= pos.y && y < bottom
}

fn position_on_any_monitor(app: &AppHandle, pos: OverlayPosition) -> Result<bool, String> {
    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    Ok(monitors
        .iter()
        .any(|m| monitor_contains_point(m, pos.x, pos.y)))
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

fn save_current_placement(app: &AppHandle, window: &WebviewWindow) -> Result<(), String> {
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let center_x = pos.x + (size.width as i32) / 2;
    let center_y = pos.y + (size.height as i32) / 2;

    save_position(app, OverlayPosition { x: pos.x, y: pos.y })?;

    let monitors = app.available_monitors().map_err(|e| e.to_string())?;
    let primary = app.primary_monitor().map_err(|e| e.to_string())?;
    let containing = monitors
        .iter()
        .find(|m| monitor_contains_point(m, center_x, center_y));

    let monitor_name = match containing {
        Some(monitor) => {
            let is_primary = primary
                .as_ref()
                .is_some_and(|p| is_same_monitor(monitor, p));
            if is_primary {
                None
            } else {
                monitor.name().cloned()
            }
        }
        None => None,
    };

    save_monitor(app, monitor_name.as_deref())?;
    Ok(())
}
