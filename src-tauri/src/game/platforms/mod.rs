mod battlenet;

use super::process::{is_helper_process, RunningProcess};
use super::DetectedGame;

/// Run platform matchers and return the first matching game.
pub fn detect_from_processes(processes: &[RunningProcess]) -> Option<DetectedGame> {
    processes
        .iter()
        .filter(|p| !is_helper_process(p))
        .find_map(|p| {
            battlenet::match_process(p)
            // Other platforms: add matchers here later.
        })
}
