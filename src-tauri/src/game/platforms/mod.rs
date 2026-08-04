mod battlenet;

use super::process::{is_crash_helper, RunningProcess};
use super::DetectedGame;

/// Launchers / agents / crash helpers that should not be treated as the game.
fn is_helper(proc: &RunningProcess) -> bool {
    is_crash_helper(proc) || battlenet::is_helper(proc)
    // Other platforms: `|| steam::is_helper(proc)` etc.
}

/// Run platform matchers and return the first matching game.
pub(crate) fn detect_from_processes(processes: &[RunningProcess]) -> Option<DetectedGame> {
    let candidates: Vec<&RunningProcess> = processes.iter().filter(|p| !is_helper(p)).collect();

    battlenet::detect(&candidates)
    // Other platforms: `.or_else(|| steam::detect(&candidates))`
}
