//! Game detection preference: whether running processes are scanned at all.

use tauri::AppHandle;

use crate::settings_store;

const GAME_DETECTION_KEY: &str = "gameDetection";

const DEFAULT_GAME_DETECTION: bool = true;

/// Stored override, else default.
#[tauri::command]
pub fn get_game_detection(app: AppHandle) -> bool {
    game_detection(&app)
}

/// Persist override. Takes effect on the next `get_detected_game` call.
#[tauri::command]
pub fn set_game_detection(app: AppHandle, value: bool) -> Result<(), String> {
    settings_store::save_bool(&app, GAME_DETECTION_KEY, value)
}

/// Whether the user allows game detection.
pub(super) fn game_detection(app: &AppHandle) -> bool {
    settings_store::read_bool(app, GAME_DETECTION_KEY, DEFAULT_GAME_DETECTION)
}
