mod battlenet;

use super::process::{is_crash_helper, RunningProcess};
use super::DetectedGame;

/// Launchers / agents / crash helpers that should not be treated as the game.
fn is_helper(proc: &RunningProcess) -> bool {
    is_crash_helper(proc) || battlenet::is_helper(proc)
    // Other platforms: `|| steam::is_helper(proc)` etc.
}

/// Run platform matchers and return the active game.
///
/// `foreground_pid` is the process in front (the previous one while the overlay
/// itself holds focus). Matchers use it when more than one game is running.
pub(crate) fn detect_from_processes(
    processes: &[RunningProcess],
    foreground_pid: Option<u32>,
) -> Option<DetectedGame> {
    let candidates: Vec<&RunningProcess> = processes.iter().filter(|p| !is_helper(p)).collect();

    battlenet::detect(&candidates, foreground_pid)
    // Other platforms: `.or_else(|| steam::detect(&candidates, foreground_pid))`
}
