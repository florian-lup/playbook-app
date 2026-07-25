//! Minimal protobuf decoder for Battle.net Agent `product.db`.
//!
//! Field layout matches what Lutris / GOG Galaxy plugins use
//! (see lutris `util/battlenet/product_db.py`).

use std::path::{Path, PathBuf};

const NOT_GAMES: &[&str] = &["bna", "agent"];

#[derive(Debug, Clone)]
pub struct InstalledProduct {
    pub uid: String,
    pub product_code: String,
    pub install_path: PathBuf,
    pub version: Option<String>,
    pub installed: bool,
    pub playable: bool,
}

/// Read and parse `%ProgramData%\Battle.net\Agent\product.db`.
pub fn load_installed_products() -> Vec<InstalledProduct> {
    let path = agent_product_db_path();
    let Ok(data) = std::fs::read(&path) else {
        return Vec::new();
    };
    parse_product_db(&data)
}

fn agent_product_db_path() -> PathBuf {
    #[cfg(windows)]
    {
        std::env::var_os("PROGRAMDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"))
            .join("Battle.net")
            .join("Agent")
            .join("product.db")
    }
    #[cfg(not(windows))]
    {
        PathBuf::from("/ProgramData/Battle.net/Agent/product.db")
    }
}

pub fn parse_product_db(data: &[u8]) -> Vec<InstalledProduct> {
    let mut products = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let Some((tag, wire, next)) = read_key(data, i) else {
            break;
        };
        i = next;
        if tag == 1 && wire == 2 {
            // ProductDb.product_installs (repeated)
            let Some((chunk, next)) = read_len_delim(data, i) else {
                break;
            };
            i = next;
            if let Some(product) = parse_product_install(chunk) {
                if !NOT_GAMES.contains(&product.product_code.as_str())
                    && !product.install_path.as_os_str().is_empty()
                {
                    products.push(product);
                }
            }
        } else if !skip_field(data, &mut i, wire) {
            break;
        }
    }
    products
}

fn parse_product_install(data: &[u8]) -> Option<InstalledProduct> {
    let mut uid = String::new();
    let mut product_code = String::new();
    let mut install_path = PathBuf::new();
    let mut version = None;
    let mut installed = false;
    let mut playable = false;

    let mut i = 0;
    while i < data.len() {
        let Some((tag, wire, next)) = read_key(data, i) else {
            break;
        };
        i = next;
        match (tag, wire) {
            (1, 2) => {
                let Some((s, next)) = read_string(data, i) else {
                    break;
                };
                i = next;
                uid = s;
            }
            (2, 2) => {
                let Some((s, next)) = read_string(data, i) else {
                    break;
                };
                i = next;
                product_code = s;
            }
            (3, 2) => {
                let Some((chunk, next)) = read_len_delim(data, i) else {
                    break;
                };
                i = next;
                if let Some(path) = parse_user_settings_install_path(chunk) {
                    install_path = path;
                }
            }
            (4, 2) => {
                let Some((chunk, next)) = read_len_delim(data, i) else {
                    break;
                };
                i = next;
                if let Some(state) = parse_cached_product_state(chunk) {
                    version = state.0;
                    installed = state.1;
                    playable = state.2;
                }
            }
            _ => {
                if !skip_field(data, &mut i, wire) {
                    break;
                }
            }
        }
    }

    if product_code.is_empty() {
        return None;
    }

    Some(InstalledProduct {
        uid,
        product_code,
        install_path,
        version,
        installed,
        playable,
    })
}

fn parse_user_settings_install_path(data: &[u8]) -> Option<PathBuf> {
    let mut i = 0;
    while i < data.len() {
        let (tag, wire, next) = read_key(data, i)?;
        i = next;
        if tag == 1 && wire == 2 {
            let (s, _next) = read_string(data, i)?;
            return Some(PathBuf::from(s));
        }
        if !skip_field(data, &mut i, wire) {
            break;
        }
    }
    None
}

fn parse_cached_product_state(data: &[u8]) -> Option<(Option<String>, bool, bool)> {
    let mut i = 0;
    while i < data.len() {
        let (tag, wire, next) = read_key(data, i)?;
        i = next;
        if tag == 1 && wire == 2 {
            let (chunk, _next) = read_len_delim(data, i)?;
            return Some(parse_base_product_state(chunk));
        }
        if !skip_field(data, &mut i, wire) {
            break;
        }
    }
    None
}

fn parse_base_product_state(data: &[u8]) -> (Option<String>, bool, bool) {
    let mut version = None;
    let mut installed = false;
    let mut playable = false;
    let mut i = 0;
    while i < data.len() {
        let Some((tag, wire, next)) = read_key(data, i) else {
            break;
        };
        i = next;
        match (tag, wire) {
            (1, 0) => {
                let (v, next) = read_varint(data, i);
                i = next;
                installed = v != 0;
            }
            (2, 0) => {
                let (v, next) = read_varint(data, i);
                i = next;
                playable = v != 0;
            }
            (7, 2) => {
                let Some((s, next)) = read_string(data, i) else {
                    break;
                };
                i = next;
                if !s.is_empty() {
                    version = Some(s);
                }
            }
            _ => {
                if !skip_field(data, &mut i, wire) {
                    break;
                }
            }
        }
    }
    (version, installed, playable)
}

/// True if `process_path` lives under the product install directory.
pub fn path_under_install(process_path: &Path, install_path: &Path) -> bool {
    let proc = normalize_path(process_path);
    let install = normalize_path(install_path);
    if install.is_empty() || proc.is_empty() {
        return false;
    }
    proc == install
        || proc.starts_with(&(install.clone() + "\\"))
        || proc.starts_with(&(install + "/"))
}

fn normalize_path(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn read_key(data: &[u8], i: usize) -> Option<(u32, u8, usize)> {
    let (key, next) = read_varint(data, i);
    if next == i {
        return None;
    }
    let tag = (key >> 3) as u32;
    let wire = (key & 0x7) as u8;
    Some((tag, wire, next))
}

fn read_varint(data: &[u8], mut i: usize) -> (u64, usize) {
    let mut result = 0u64;
    let mut shift = 0;
    while i < data.len() && shift < 64 {
        let b = data[i];
        i += 1;
        result |= u64::from(b & 0x7f) << shift;
        if b & 0x80 == 0 {
            return (result, i);
        }
        shift += 7;
    }
    (result, i)
}

fn read_len_delim(data: &[u8], i: usize) -> Option<(&[u8], usize)> {
    let (len, next) = read_varint(data, i);
    let len = len as usize;
    let end = next.checked_add(len)?;
    if end > data.len() {
        return None;
    }
    Some((&data[next..end], end))
}

fn read_string(data: &[u8], i: usize) -> Option<(String, usize)> {
    let (bytes, next) = read_len_delim(data, i)?;
    Some((String::from_utf8_lossy(bytes).into_owned(), next))
}

fn skip_field(data: &[u8], i: &mut usize, wire: u8) -> bool {
    match wire {
        0 => {
            let (_, next) = read_varint(data, *i);
            *i = next;
            true
        }
        1 => {
            if *i + 8 > data.len() {
                return false;
            }
            *i += 8;
            true
        }
        2 => {
            let Some((_, next)) = read_len_delim(data, *i) else {
                return false;
            };
            *i = next;
            true
        }
        5 => {
            if *i + 4 > data.len() {
                return false;
            }
            *i += 4;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_under_install_matches_child() {
        let install = PathBuf::from(r"C:\Program Files (x86)\Hearthstone");
        let exe = PathBuf::from(r"C:\Program Files (x86)\Hearthstone\Hearthstone.exe");
        assert!(path_under_install(&exe, &install));
    }

    #[test]
    fn path_under_install_matches_wow_flavor_subdir() {
        let install = PathBuf::from(r"C:\Program Files (x86)\World of Warcraft");
        let exe = PathBuf::from(r"C:\Program Files (x86)\World of Warcraft\_retail_\Wow.exe");
        assert!(path_under_install(&exe, &install));
    }
}
