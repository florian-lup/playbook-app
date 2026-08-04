use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const OVERLAY_MONITOR_KEY: &str = "overlayMonitor";
const OVERLAY_POSITION_KEY: &str = "overlayPosition";

/// Absolute physical outer position of the overlay window.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct OverlayPosition {
    pub x: i32,
    pub y: i32,
}

/// Preferred overlay monitor name (`None` = primary).
pub(crate) fn overlay_monitor(app: &AppHandle) -> Option<String> {
    let Ok(store) = app.store(super::SETTINGS_FILE) else {
        return None;
    };

    match store.get(OVERLAY_MONITOR_KEY) {
        Some(value) if value.is_null() => None,
        Some(value) => value.as_str().filter(|s| !s.is_empty()).map(str::to_string),
        None => None,
    }
}

pub(crate) fn save_overlay_monitor(app: &AppHandle, name: Option<&str>) -> Result<(), String> {
    let store = app.store(super::SETTINGS_FILE).map_err(|e| e.to_string())?;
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
    let Ok(store) = app.store(super::SETTINGS_FILE) else {
        return None;
    };

    let value = store.get(OVERLAY_POSITION_KEY)?;
    serde_json::from_value(value).ok()
}

pub(crate) fn save_overlay_position(
    app: &AppHandle,
    position: OverlayPosition,
) -> Result<(), String> {
    let store = app.store(super::SETTINGS_FILE).map_err(|e| e.to_string())?;
    let value = serde_json::to_value(position).map_err(|e| e.to_string())?;
    store.set(OVERLAY_POSITION_KEY, value);
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
