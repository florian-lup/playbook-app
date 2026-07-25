mod platforms;
mod process;
mod version;

use platforms::detect_from_processes;
use process::list_processes;
use serde::Serialize;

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
    /// Header label, e.g. `WoW Classic Era 1.15.9`.
    pub display_label: String,
}

#[tauri::command]
pub fn get_detected_game() -> Option<DetectedGame> {
    let processes = list_processes();
    detect_from_processes(&processes)
}
