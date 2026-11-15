mod aggregate;
mod product_db;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::game::process::RunningProcess;
use crate::game::version::{file_version, shorten_patch};
use crate::game::DetectedGame;

use aggregate::{load_display_names, resolve_name};
use product_db::{load_installed_products, path_under_install, InstalledProduct};

/// `%ProgramData%\Battle.net\Agent` — shared by product.db / aggregate.json.
fn agent_dir() -> PathBuf {
    std::env::var_os("PROGRAMDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
        .join("Battle.net")
        .join("Agent")
}

/// Battle.net launcher / Agent / crash dialog — not a game client.
pub(crate) fn is_helper(proc: &RunningProcess) -> bool {
    let name = proc.name.to_ascii_lowercase();
    let name = name.trim_end_matches(".exe");
    matches!(name, "battle.net" | "agent" | "blizzarderror")
}

/// Match running processes to installed Battle.net products (Agent files loaded once).
///
/// A shared install (WoW flavors) can match more than one client. Prefer the
/// foreground process, then the one that started most recently.
pub(crate) fn detect(
    processes: &[&RunningProcess],
    foreground_pid: Option<u32>,
) -> Option<DetectedGame> {
    let products = load_installed_products();
    if products.is_empty() {
        return None;
    }

    let names = load_display_names();
    let matches = processes
        .iter()
        .copied()
        .filter_map(|proc| match_process(proc, &products, &names).map(|game| (proc, game)))
        .collect();
    select_match(matches, foreground_pid)
}

/// Foreground client wins. Otherwise the latest start time, with pid as a tie-break
/// so process-list order cannot flip the label.
fn select_match(
    matches: Vec<(&RunningProcess, DetectedGame)>,
    foreground_pid: Option<u32>,
) -> Option<DetectedGame> {
    if let Some(pid) = foreground_pid {
        if let Some((_, game)) = matches.iter().find(|(proc, _)| proc.pid == pid) {
            return Some(game.clone());
        }
    }
    matches
        .into_iter()
        .max_by_key(|(proc, _)| (proc.start_time, proc.pid))
        .map(|(_, game)| game)
}

fn match_process(
    proc: &RunningProcess,
    products: &[InstalledProduct],
    names: &HashMap<String, String>,
) -> Option<DetectedGame> {
    let product = find_product_for_path(products, &proc.path)?;
    let name = resolve_name(names, &product.product_code, &product.uid)
        .unwrap_or_else(|| product.product_code.clone());

    let version = product
        .version
        .as_deref()
        .map(shorten_patch)
        .filter(|v| !v.is_empty())
        .or_else(|| file_version(&proc.path).map(|v| shorten_patch(&v)));

    Some(DetectedGame {
        id: format!("battlenet:{}", product.product_code),
        name,
        version,
        platform: "battlenet".into(),
    })
}

fn find_product_for_path<'a>(
    products: &'a [InstalledProduct],
    process_path: &Path,
) -> Option<&'a InstalledProduct> {
    let matches: Vec<_> = products
        .iter()
        .filter(|p| path_under_install(process_path, &p.install_path))
        .filter(|p| p.installed || p.playable || p.version.is_some())
        .collect();

    if matches.is_empty() {
        return None;
    }

    // A longer install path is a more specific product. Equal lengths mean flavors
    // sharing one folder (retail / forever / classic).
    let deepest = matches
        .iter()
        .map(|product| product.install_path.as_os_str().len())
        .max()?;
    let tied: Vec<_> = matches
        .into_iter()
        .filter(|product| product.install_path.as_os_str().len() == deepest)
        .collect();

    if tied.len() == 1 {
        return Some(tied[0]);
    }

    // `.flavor.info` next to the client names the product. The shared launcher
    // has none, so it must not be labeled as an arbitrary flavor.
    let flavor = read_flavor_info(process_path)?;
    tied.into_iter().find(|product| {
        product.product_code.eq_ignore_ascii_case(&flavor)
            || product.uid.eq_ignore_ascii_case(&flavor)
    })
}

/// Walk parents of the running exe looking for `.flavor.info` (WoW client folders).
fn read_flavor_info(process_path: &Path) -> Option<String> {
    let mut dir = process_path.parent()?;
    for _ in 0..8 {
        let candidate = dir.join(".flavor.info");
        if let Ok(text) = std::fs::read_to_string(&candidate) {
            if let Some(code) = parse_flavor_info(&text) {
                return Some(code);
            }
        }
        dir = dir.parent()?;
    }
    None
}

/// Parse Blizzard `.flavor.info` (`Product Flavor!STRING:0` header + product code line).
fn parse_flavor_info(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .rfind(|line| !line.starts_with("Product Flavor"))
        .map(str::to_string)
        .filter(|code| !code.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn installed(code: &str, path: &Path) -> InstalledProduct {
        InstalledProduct {
            uid: code.to_string(),
            product_code: code.to_string(),
            install_path: path.to_path_buf(),
            version: Some("1.0.0".into()),
            installed: true,
            playable: true,
        }
    }

    fn running(pid: u32, start_time: u64) -> RunningProcess {
        RunningProcess {
            pid,
            start_time,
            name: "Wow.exe".into(),
            path: PathBuf::from("Wow.exe"),
        }
    }

    fn detected(id: &str, name: &str) -> DetectedGame {
        DetectedGame {
            id: id.into(),
            name: name.into(),
            version: None,
            platform: "battlenet".into(),
        }
    }

    #[test]
    fn shared_root_without_flavor_is_skipped() {
        let dir = std::env::temp_dir().join(format!("playbook-flavor-skip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("World of Warcraft Launcher.exe");
        let products = [installed("wow", &dir), installed("wowf", &dir)];
        let found = find_product_for_path(&products, &exe);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(found.is_none());
    }

    #[test]
    fn flavor_file_picks_that_product() {
        let dir = std::env::temp_dir().join(format!("playbook-flavor-pick-{}", std::process::id()));
        let flavor_dir = dir.join("_forever_");
        std::fs::create_dir_all(&flavor_dir).unwrap();
        std::fs::write(
            flavor_dir.join(".flavor.info"),
            "Product Flavor!STRING:0\nwowf",
        )
        .unwrap();
        let exe = flavor_dir.join("Wow.exe");
        let products = [installed("wow", &dir), installed("wowf", &dir)];
        let found =
            find_product_for_path(&products, &exe).map(|product| product.product_code.clone());
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found.as_deref(), Some("wowf"));
    }

    #[test]
    fn single_install_matches_without_flavor() {
        let dir = PathBuf::from(r"C:\Games\Hearthstone");
        let exe = dir.join("Hearthstone.exe");
        let products = [installed("hsb", &dir)];
        let found = find_product_for_path(&products, &exe);
        assert_eq!(
            found.map(|product| product.product_code.as_str()),
            Some("hsb")
        );
    }

    #[test]
    fn foreground_client_wins_over_newer_process() {
        let retail = running(10, 100);
        let forever = running(20, 200);
        let matches = vec![
            (
                &retail,
                detected("battlenet:wow", "World of Warcraft Retail"),
            ),
            (
                &forever,
                detected("battlenet:wowf", "World of Warcraft Forever"),
            ),
        ];
        assert_eq!(
            select_match(matches, Some(10)).map(|game| game.id),
            Some("battlenet:wow".into())
        );
    }

    #[test]
    fn newest_client_wins_when_foreground_is_neither() {
        let retail = running(10, 100);
        let forever = running(20, 200);
        let matches = vec![
            (
                &retail,
                detected("battlenet:wow", "World of Warcraft Retail"),
            ),
            (
                &forever,
                detected("battlenet:wowf", "World of Warcraft Forever"),
            ),
        ];
        assert_eq!(
            select_match(matches, Some(99)).map(|game| game.id),
            Some("battlenet:wowf".into())
        );
    }

    #[test]
    fn shortens_hearthstone_style_version() {
        assert_eq!(shorten_patch("36.0.3.247416.246003"), "36.0.3");
    }

    #[test]
    fn parses_wow_flavor_info() {
        assert_eq!(
            parse_flavor_info("Product Flavor!STRING:0\nwow_classic_era").as_deref(),
            Some("wow_classic_era")
        );
        assert_eq!(
            parse_flavor_info("Product Flavor!STRING:0\nwow").as_deref(),
            Some("wow")
        );
    }
}
