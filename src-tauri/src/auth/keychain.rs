use std::io::{Read, Write};

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use keyring::{Entry, Error as KeyringError};

use super::StoredSession;

/// Windows Credential Manager target is `{ACCOUNT}.{SERVICE}` (keyring windows-native).
/// Keep in sync with `src-tauri/windows/hooks.nsh` uninstall cleanup.
const SERVICE: &str = "com.playbook.app";
const ACCOUNT: &str = "supabase_session";
/// Windows Credential Manager blob limit (`CRED_MAX_CREDENTIAL_BLOB_SIZE` = 5*512).
const MAX_CREDENTIAL_BYTES: usize = 2560;
const MAGIC: &[u8] = b"PB1\0";

fn entry() -> Result<Entry, String> {
    Entry::new(SERVICE, ACCOUNT).map_err(|e| e.to_string())
}

fn encode_secret(session: &StoredSession) -> Result<Vec<u8>, String> {
    let json = serde_json::to_vec(session).map_err(|e| e.to_string())?;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&json).map_err(|e| e.to_string())?;
    let compressed = encoder.finish().map_err(|e| e.to_string())?;

    let mut secret = Vec::with_capacity(MAGIC.len() + compressed.len());
    secret.extend_from_slice(MAGIC);
    secret.extend_from_slice(&compressed);

    if secret.len() > MAX_CREDENTIAL_BYTES {
        return Err(format!(
            "session too large for Windows Credential Manager ({} bytes, max {MAX_CREDENTIAL_BYTES})",
            secret.len()
        ));
    }
    Ok(secret)
}

fn decode_secret(secret: &[u8]) -> Result<StoredSession, String> {
    let compressed = secret
        .strip_prefix(MAGIC)
        .ok_or_else(|| "unrecognized session secret format".to_string())?;
    let mut decoder = GzDecoder::new(compressed);
    let mut json = Vec::new();
    decoder.read_to_end(&mut json).map_err(|e| e.to_string())?;
    serde_json::from_slice(&json).map_err(|e| e.to_string())
}

pub fn save_session(session: &StoredSession) -> Result<(), String> {
    let secret = encode_secret(session)?;
    entry()?.set_secret(&secret).map_err(|e| e.to_string())
}

pub fn get_session() -> Result<Option<StoredSession>, String> {
    match entry()?.get_secret() {
        Ok(secret) => Ok(Some(decode_secret(&secret)?)),
        Err(KeyringError::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn clear_session() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) => Ok(()),
        Err(KeyringError::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
