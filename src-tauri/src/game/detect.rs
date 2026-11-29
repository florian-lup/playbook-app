//! Pick the active game among running processes the catalogue knows.

use super::catalogue::{Catalogue, CatalogueGame};
use super::process::{command_line, RunningProcess};
use super::version::{file_version, shorten_patch};
use super::DetectedGame;

/// Match running processes against the catalogue and return the active game.
///
/// `foreground_pid` is the process in front (the previous one while the overlay
/// itself holds focus). It decides when more than one game is running.
pub(crate) fn detect(
    catalogue: &Catalogue,
    processes: &[RunningProcess],
    foreground_pid: Option<u32>,
) -> Option<DetectedGame> {
    let matches: Vec<(&RunningProcess, &CatalogueGame)> = processes
        .iter()
        .filter_map(|process| {
            catalogue
                .find(&process.path, || command_line(process.pid))
                .map(|game| (process, game))
        })
        .collect();

    let (process, game) = select_match(matches, foreground_pid)?;

    // Only some games carry their patch in the exe; see `version_from_exe`.
    let version = game
        .version_from_exe
        .then(|| file_version(&process.path))
        .flatten()
        .map(|version| shorten_patch(&version))
        .filter(|version| !version.is_empty());

    Some(DetectedGame {
        id: game.id.clone(),
        name: game.name.clone(),
        version,
    })
}

/// Foreground game wins. Otherwise the latest start time, with pid as a tie-break
/// so process-list order cannot flip the label.
fn select_match<T>(
    matches: Vec<(&RunningProcess, T)>,
    foreground_pid: Option<u32>,
) -> Option<(&RunningProcess, T)> {
    let foreground =
        foreground_pid.and_then(|pid| matches.iter().position(|(process, _)| process.pid == pid));

    match foreground {
        Some(index) => matches.into_iter().nth(index),
        None => matches
            .into_iter()
            .max_by_key(|(process, _)| (process.start_time, process.pid)),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn running(pid: u32, start_time: u64) -> RunningProcess {
        RunningProcess {
            pid,
            start_time,
            path: PathBuf::from("Wow.exe"),
        }
    }

    #[test]
    fn foreground_game_wins_over_newer_process() {
        let retail = running(10, 100);
        let forever = running(20, 200);
        let matches = vec![(&retail, "retail"), (&forever, "forever")];
        assert_eq!(
            select_match(matches, Some(10)).map(|(_, game)| game),
            Some("retail")
        );
    }

    #[test]
    fn newest_game_wins_when_foreground_is_neither() {
        let retail = running(10, 100);
        let forever = running(20, 200);
        let matches = vec![(&retail, "retail"), (&forever, "forever")];
        assert_eq!(
            select_match(matches, Some(99)).map(|(_, game)| game),
            Some("forever")
        );
        let matches = vec![(&retail, "retail"), (&forever, "forever")];
        assert_eq!(
            select_match(matches, None).map(|(_, game)| game),
            Some("forever")
        );
    }

    #[test]
    fn pid_breaks_equal_start_times() {
        let first = running(10, 100);
        let second = running(20, 100);
        let matches = vec![(&second, "second"), (&first, "first")];
        assert_eq!(
            select_match(matches, None).map(|(_, game)| game),
            Some("second")
        );
    }

    #[test]
    fn no_match_means_no_game() {
        let matches: Vec<(&RunningProcess, &str)> = Vec::new();
        assert!(select_match(matches, Some(10)).is_none());
    }
}
