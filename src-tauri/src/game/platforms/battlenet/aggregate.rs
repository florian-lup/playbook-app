//! Battle.net Agent `aggregate.json` — official display names for installed products.

use std::collections::HashMap;
use std::path::PathBuf;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AggregateFile {
    #[serde(default)]
    installed: Vec<AggregateGame>,
}

#[derive(Debug, Deserialize)]
struct AggregateGame {
    name: String,
    product_id: String,
}

/// Load `product_id → name` from `%ProgramData%\Battle.net\Agent\aggregate.json`.
pub(crate) fn load_display_names() -> HashMap<String, String> {
    let path = aggregate_path();
    let Ok(data) = std::fs::read_to_string(&path) else {
        return HashMap::new();
    };
    let Ok(file) = serde_json::from_str::<AggregateFile>(&data) else {
        return HashMap::new();
    };

    file.installed
        .into_iter()
        .filter(|g| !g.product_id.is_empty() && !g.name.is_empty())
        .map(|g| (g.product_id.to_ascii_lowercase(), g.name))
        .collect()
}

fn aggregate_path() -> PathBuf {
    super::agent_dir().join("aggregate.json")
}

/// Resolve a display name. Known WoW flavors use a fixed label; everything else
/// comes from `aggregate.json`.
///
/// Aggregate calls retail `wow` just "World of Warcraft" and usually omits the
/// sibling flavors that share that install.
pub(crate) fn resolve_name(
    names: &HashMap<String, String>,
    product_code: &str,
    uid: &str,
) -> Option<String> {
    let code = product_code.to_ascii_lowercase();
    if let Some(name) = flavor_display_name(&code) {
        return Some(name.to_string());
    }
    if let Some(name) = names.get(&code) {
        return Some(name.clone());
    }
    let uid = uid.to_ascii_lowercase();
    if !uid.is_empty() {
        if let Some(name) = flavor_display_name(&uid) {
            return Some(name.to_string());
        }
        if let Some(name) = names.get(&uid) {
            return Some(name.clone());
        }
    }
    None
}

/// Display names for WoW flavors that share one install.
fn flavor_display_name(code: &str) -> Option<&'static str> {
    match code {
        "wow" => Some("World of Warcraft Retail"),
        "wowf" => Some("World of Warcraft Forever"),
        "wow_classic" => Some("World of Warcraft Classic"),
        "wow_classic_era" => Some("WoW Classic Era"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_by_product_id() {
        let mut names = HashMap::new();
        names.insert("hsb".into(), "Hearthstone".into());
        names.insert("wow".into(), "World of Warcraft".into());
        assert_eq!(
            resolve_name(&names, "hsb", "hs_beta").as_deref(),
            Some("Hearthstone")
        );
        assert_eq!(
            resolve_name(&names, "hs_beta", "hs_beta"),
            None,
            "uid-only codes are not remapped without an aggregate entry"
        );
        assert_eq!(
            resolve_name(&names, "wow", "").as_deref(),
            Some("World of Warcraft Retail")
        );
    }

    #[test]
    fn flavor_fallback_when_aggregate_omits_code() {
        let names = HashMap::new();
        assert_eq!(
            resolve_name(&names, "wowf", "wowf").as_deref(),
            Some("World of Warcraft Forever")
        );
        assert_eq!(
            resolve_name(&names, "WOW_CLASSIC", "").as_deref(),
            Some("World of Warcraft Classic")
        );
        assert_eq!(
            resolve_name(&names, "wow_classic_era", "").as_deref(),
            Some("WoW Classic Era")
        );
    }

    #[test]
    fn flavor_label_beats_aggregate_entry() {
        let mut names = HashMap::new();
        names.insert("wow".into(), "World of Warcraft".into());
        names.insert("wowf".into(), "WoW Forever".into());
        assert_eq!(
            resolve_name(&names, "wow", "").as_deref(),
            Some("World of Warcraft Retail")
        );
        assert_eq!(
            resolve_name(&names, "wowf", "").as_deref(),
            Some("World of Warcraft Forever")
        );
    }
}
