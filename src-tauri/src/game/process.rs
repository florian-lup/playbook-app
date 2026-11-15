use std::path::PathBuf;

use sysinfo::{ProcessesToUpdate, System, UpdateKind};

/// Snapshot of a running process used by platform matchers.
#[derive(Debug, Clone)]
pub(crate) struct RunningProcess {
    pub(crate) pid: u32,
    /// Process start time, seconds since the Unix epoch.
    pub(crate) start_time: u64,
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
                pid: proc_.pid().as_u32(),
                start_time: proc_.start_time(),
                name: proc_.name().to_string_lossy().into_owned(),
                path,
            })
        })
        .collect()
}

/// Cross-platform crash reporters / dump helpers (often live inside the game install).
pub(crate) fn is_crash_helper(proc: &RunningProcess) -> bool {
    let name = proc.name.to_ascii_lowercase();
    let name = name.trim_end_matches(".exe");

    name == "crashpad_handler" || name.contains("crashhandler") || name.contains("crashreporter")
}
