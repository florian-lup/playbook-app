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
pub fn load_display_names() -> HashMap<String, String> {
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
    #[cfg(windows)]
    {
        std::env::var_os("PROGRAMDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
            .join("Battle.net")
            .join("Agent")
            .join("aggregate.json")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/ProgramData/Battle.net/Agent/aggregate.json")
    }
}

/// Resolve a display name from aggregate entries using product code and/or uid.
pub fn resolve_name(
    names: &HashMap<String, String>,
    product_code: &str,
    uid: &str,
) -> Option<String> {
    let code = product_code.to_ascii_lowercase();
    if let Some(name) = names.get(&code) {
        return Some(name.clone());
    }
    let uid = uid.to_ascii_lowercase();
    if !uid.is_empty() {
        if let Some(name) = names.get(&uid) {
            return Some(name.clone());
        }
    }
    None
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
            Some("World of Warcraft")
        );
    }
}
