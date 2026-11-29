use std::path::Path;

/// Read Windows PE FileVersion when available.
#[cfg(windows)]
pub(crate) fn file_version(path: &Path) -> Option<String> {
    win32_version_info::VersionInfo::from_file(path)
        .ok()
        .map(|info| info.file_version)
        .filter(|v| !v.trim().is_empty())
}

#[cfg(not(windows))]
pub(crate) fn file_version(_path: &Path) -> Option<String> {
    None
}

/// Shorten `1.15.9.68808` → `1.15.9` (keep first three numeric components).
pub(crate) fn shorten_patch(version: &str) -> String {
    let cleaned = version
        .trim()
        .trim_start_matches("Version ")
        .trim_start_matches("version ");

    let parts: Vec<&str> = cleaned.split('.').collect();
    if parts.len() >= 3
        && parts[..3]
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    {
        return format!("{}.{}.{}", parts[0], parts[1], parts[2]);
    }

    cleaned.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_four_part_wow_build() {
        assert_eq!(shorten_patch("1.15.9.68808"), "1.15.9");
        assert_eq!(shorten_patch("Version 12.0.7.68453"), "12.0.7");
    }

    #[test]
    fn shortens_five_part_hearthstone_build() {
        assert_eq!(shorten_patch("36.0.3.247416.246003"), "36.0.3");
    }
}
