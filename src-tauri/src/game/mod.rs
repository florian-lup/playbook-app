mod catalogue;
mod detect;
mod prefs;
mod process;
mod version;

pub(crate) use catalogue::GameCatalogue;
pub use prefs::{get_game_detection, set_game_detection};

use process::list_processes;
use serde::Serialize;
use tauri::{AppHandle, Manager};

/// A running game identified through the game catalogue.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedGame {
    /// Catalogue id of the game.
    pub id: String,
    /// Human-readable game name without version.
    pub name: String,
    /// Patch read from the exe, for games whose exe carries it.
    pub version: Option<String>,
}

// Process enumeration and catalogue parsing are blocking work; run off the main thread.
#[tauri::command(async)]
pub fn get_detected_game(app: AppHandle) -> Option<DetectedGame> {
    // Checked here, not only in the UI, so nothing is scanned while detection is off.
    if !prefs::game_detection(&app) {
        return None;
    }

    let foreground_pid = crate::overlay::external_foreground_pid(&app);
    let catalogue = app.state::<GameCatalogue>();
    let processes = list_processes();
    detect::detect(catalogue.get(), &processes, foreground_pid)
}
