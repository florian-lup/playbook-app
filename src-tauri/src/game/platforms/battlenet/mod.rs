mod aggregate;
mod product_db;

use std::path::Path;

use crate::game::process::RunningProcess;
use crate::game::version::{file_version, shorten_patch};
use crate::game::DetectedGame;

use aggregate::{load_display_names, resolve_name};
use product_db::{load_installed_products, path_under_install, InstalledProduct};

/// Match a running process to an installed Battle.net product via Agent `product.db`.
/// Display names come from Agent `aggregate.json` (no hand-maintained title list).
pub fn match_process(proc: &RunningProcess) -> Option<DetectedGame> {
    let products = load_installed_products();
    if products.is_empty() {
        return None;
    }

    let product = find_product_for_path(&products, &proc.path)?;
    let names = load_display_names();
    let name = resolve_name(&names, &product.product_code, &product.uid)
        .unwrap_or_else(|| product.product_code.clone());

    let version = product
        .version
        .as_deref()
        .map(shorten_battlenet_version)
        .filter(|v| !v.is_empty())
        .or_else(|| file_version(&proc.path).map(|v| shorten_patch(&v)));

    let display_label = match &version {
        Some(v) => format!("{name} {v}"),
        None => name.clone(),
    };

    Some(DetectedGame {
        id: format!("battlenet:{}", product.product_code),
        name,
        version,
        platform: "battlenet".into(),
        display_label,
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

    // Shared install parents (e.g. WoW flavors): `.flavor.info` next to the client
    // names the product code Blizzard assigned to that folder.
    if matches.len() > 1 {
        if let Some(flavor) = read_flavor_info(process_path) {
            if let Some(best) = matches.iter().copied().find(|p| {
                p.product_code.eq_ignore_ascii_case(&flavor) || p.uid.eq_ignore_ascii_case(&flavor)
            }) {
                return Some(best);
            }
        }
    }

    matches
        .into_iter()
        .max_by_key(|p| p.install_path.as_os_str().len())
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

/// Prefer a readable patch when the Agent stores long build strings.
/// e.g. `36.0.3.247416.246003` → `36.0.3`, `12.0.7.68887` → `12.0.7`.
fn shorten_battlenet_version(version: &str) -> String {
    let cleaned = version.trim();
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
    fn shortens_hearthstone_style_version() {
        assert_eq!(shorten_battlenet_version("36.0.3.247416.246003"), "36.0.3");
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
