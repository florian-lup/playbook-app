mod platforms;
mod process;
mod version;

use platforms::detect_from_processes;
use process::list_processes;
use serde::Serialize;
use tauri::AppHandle;

/// A game detected from a running process via a platform matcher.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    /// Stable id, e.g. `battlenet:wow`.
    pub id: String,
    /// Human-readable game name without version.
    pub name: String,
    /// Patch/build when available from Agent `product.db` (or PE FileVersion fallback).
    pub version: Option<String>,
    /// Platform key: `battlenet`, …
    pub platform: String,
}

// Process enumeration and Agent file parsing are blocking work; run off the main thread.
#[tauri::command(async)]
pub fn get_detected_game(app: AppHandle) -> Option<DetectedGame> {
    let foreground_pid = crate::overlay::external_foreground_pid(&app);
    let processes = list_processes();
    detect_from_processes(&processes, foreground_pid)
}
