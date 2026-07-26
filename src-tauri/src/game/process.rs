use std::path::PathBuf;

use sysinfo::{ProcessesToUpdate, System, UpdateKind};

/// Snapshot of a running process used by platform matchers.
#[derive(Debug, Clone)]
pub(crate) struct RunningProcess {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
}

/// Enumerate processes with executable paths (single pass).
pub(crate) fn list_processes() -> Vec<RunningProcess> {
    let mut system = System::new();
    let refresh = sysinfo::ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);

    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);

    system
        .processes()
        .values()
        .filter_map(|proc_| {
            let path = proc_.exe()?.to_path_buf();
            Some(RunningProcess {
                name: proc_.name().to_string_lossy().into_owned(),
                path,
            })
        })
        .collect()
}

/// Launchers and crash helpers that are not the game itself.
pub(crate) fn is_helper_process(proc: &RunningProcess) -> bool {
    let name = proc.name.to_ascii_lowercase();
    let name = name.trim_end_matches(".exe");

    matches!(name, "battle.net" | "agent" | "crashpad_handler")
        || name.contains("crashhandler")
        || name.contains("crashreporter")
}
