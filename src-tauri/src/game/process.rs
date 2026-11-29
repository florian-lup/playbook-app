use std::path::PathBuf;

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Snapshot of a running process matched against the game catalogue.
#[derive(Debug, Clone)]
pub(crate) struct RunningProcess {
    pub(crate) pid: u32,
    /// Process start time, seconds since the Unix epoch.
    pub(crate) start_time: u64,
    pub(crate) path: PathBuf,
}

/// Enumerate processes with executable paths (single pass).
pub(crate) fn list_processes() -> Vec<RunningProcess> {
    let mut system = System::new();
    let refresh = ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet);

    system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);

    system
        .processes()
        .values()
        .filter_map(|proc_| {
            let path = proc_.exe()?.to_path_buf();
            Some(RunningProcess {
                pid: proc_.pid().as_u32(),
                start_time: proc_.start_time(),
                path,
            })
        })
        .collect()
}

/// Command line of one process, arguments joined by spaces.
///
/// Reading it is costlier than the exe path, so it is fetched per process and
/// only for executables the catalogue tells apart by arguments.
pub(crate) fn command_line(pid: u32) -> Option<String> {
    let pid = Pid::from_u32(pid);
    let mut system = System::new();
    let refresh = ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always);

    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, refresh);

    let arguments = system.process(pid)?.cmd();
    if arguments.is_empty() {
        return None;
    }
    Some(
        arguments
            .iter()
            .map(|argument| argument.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" "),
    )
}
