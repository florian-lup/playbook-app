mod battlenet;

use super::process::{is_helper_process, RunningProcess};
use super::DetectedGame;

/// Run platform matchers and return the first matching game.
pub(crate) fn detect_from_processes(processes: &[RunningProcess]) -> Option<DetectedGame> {
    let candidates: Vec<&RunningProcess> =
        processes.iter().filter(|p| !is_helper_process(p)).collect();

    battlenet::detect(&candidates)
    // Other platforms: add matchers here later.
}
