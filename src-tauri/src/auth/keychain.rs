use std::io::{Read, Write};

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use keyring::{Entry, Error as KeyringError};

use super::StoredSession;

/// Windows Credential Manager target is `{account}.{SERVICE}` (keyring windows-native).
/// The accounts are `ACCOUNT` and, for a split session, `{ACCOUNT}.1` up to
/// `{ACCOUNT}.{MAX_PARTS - 1}`.
/// Keep in sync with `src-tauri/windows/hooks.nsh` uninstall cleanup.
const SERVICE: &str = "com.playbook.app";
const ACCOUNT: &str = "supabase_session";
/// Windows Credential Manager blob limit (`CRED_MAX_CREDENTIAL_BLOB_SIZE` = 5*512).
const MAX_CREDENTIAL_BYTES: usize = 2560;
/// A session that fits in one credential: `MAGIC` + gzipped JSON.
const MAGIC: &[u8] = b"PB1\0";
/// A session too large for one credential: `MAGIC_SPLIT` + part count (one
/// byte) + the start of the gzipped JSON. The rest continues, in order, in
/// the numbered credentials, which hold nothing but gzipped bytes.
const MAGIC_SPLIT: &[u8] = b"PB2\0";
/// Most credentials one session may use (about 10 KB gzipped).
const MAX_PARTS: usize = 4;

/// Credential for part `index` of the session. Part 0 is the first one.
fn entry(index: usize) -> Result<Entry, String> {
    let account = if index == 0 {
        ACCOUNT.to_string()
    } else {
        format!("{ACCOUNT}.{index}")
    };
    Entry::new(SERVICE, &account).map_err(|e| e.to_string())
}

fn compress(session: &StoredSession) -> Result<Vec<u8>, String> {
    let json = serde_json::to_vec(session).map_err(|e| e.to_string())?;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&json).map_err(|e| e.to_string())?;
    encoder.finish().map_err(|e| e.to_string())
}

/// Gzip checks length and checksum, so parts that do not belong together
/// are rejected here instead of producing a wrong session.
fn decompress(compressed: &[u8]) -> Result<StoredSession, String> {
    let mut decoder = GzDecoder::new(compressed);
    let mut json = Vec::new();
    decoder.read_to_end(&mut json).map_err(|e| e.to_string())?;
    serde_json::from_slice(&json).map_err(|e| e.to_string())
}

/// The credential blobs for a gzipped session, first credential first.
fn split_secret(compressed: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    if MAGIC.len() + compressed.len() <= MAX_CREDENTIAL_BYTES {
        return Ok(vec![[MAGIC, compressed].concat()]);
    }

    let first_len = MAX_CREDENTIAL_BYTES - MAGIC_SPLIT.len() - 1;
    let (first, rest) = compressed.split_at(first_len);
    let parts = 1 + rest.len().div_ceil(MAX_CREDENTIAL_BYTES);
    if parts > MAX_PARTS {
        return Err(format!(
            "session too large for Windows Credential Manager ({} bytes gzipped, needs {parts} credentials, max {MAX_PARTS})",
            compressed.len()
        ));
    }

    let mut blobs = Vec::with_capacity(parts);
    // `parts` is at most `MAX_PARTS`, so it fits in one byte.
    blobs.push([MAGIC_SPLIT, &[parts as u8], first].concat());
    blobs.extend(rest.chunks(MAX_CREDENTIAL_BYTES).map(<[u8]>::to_vec));
    Ok(blobs)
}

/// The gzipped session behind the first credential's blob. `read_part` is
/// asked for each numbered credential a split session continues in.
fn join_secret(
    first: &[u8],
    mut read_part: impl FnMut(usize) -> Result<Vec<u8>, String>,
) -> Result<Vec<u8>, String> {
    if let Some(compressed) = first.strip_prefix(MAGIC) {
        return Ok(compressed.to_vec());
    }

    let split = first
        .strip_prefix(MAGIC_SPLIT)
        .ok_or_else(|| "unrecognized session secret format".to_string())?;
    let (&parts, start) = split
        .split_first()
        .ok_or_else(|| "session secret is cut short".to_string())?;
    let parts = usize::from(parts);
    if !(2..=MAX_PARTS).contains(&parts) {
        return Err(format!("session secret names {parts} parts"));
    }

    let mut compressed = start.to_vec();
    for index in 1..parts {
        compressed.extend(read_part(index)?);
    }
    Ok(compressed)
}

/// Deletes one credential. One that does not exist is not an error.
fn delete(index: usize) -> Result<(), String> {
    match entry(index)?.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn save_session(session: &StoredSession) -> Result<(), String> {
    let blobs = split_secret(&compress(session)?)?;

    // The first credential is written last. It is the one that says whether
    // the session is split, so a write that is cut off before it leaves a
    // session that used a single credential fully readable.
    for (index, blob) in blobs.iter().enumerate().rev() {
        entry(index)?.set_secret(blob).map_err(|e| e.to_string())?;
    }

    // Numbered credentials a larger earlier session left behind are no
    // longer read. Removing them is tidying up, so a failure does not undo
    // a save that already succeeded.
    for index in blobs.len()..MAX_PARTS {
        if let Err(err) = delete(index) {
            eprintln!("failed to remove unused session credential {index}: {err}");
        }
    }
    Ok(())
}

pub fn get_session() -> Result<Option<StoredSession>, String> {
    let first = match entry(0)?.get_secret() {
        Ok(secret) => secret,
        Err(KeyringError::NoEntry) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let compressed = join_secret(&first, |index| {
        entry(index)?.get_secret().map_err(|e| e.to_string())
    })?;
    decompress(&compressed).map(Some)
}

pub fn clear_session() -> Result<(), String> {
    // First credential first: without it there is no session, whatever
    // happens to the numbered ones after it.
    for index in 0..MAX_PARTS {
        delete(index)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Text gzip can barely shrink, like the signed tokens in a session.
    fn noise(seed: u32, len: usize) -> String {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut state = seed;
        (0..len)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                char::from(ALPHABET[(state >> 26) as usize])
            })
            .collect()
    }

    fn session(access_token: String) -> StoredSession {
        StoredSession {
            access_token,
            refresh_token: "refresh".into(),
            expires_in: 3600,
            expires_at: Some(1_800_000_000),
            token_type: "bearer".into(),
            user: serde_json::json!({ "id": "user-1" }),
            provider_token: None,
            provider_refresh_token: None,
        }
    }

    /// What reading back the stored credentials returns.
    fn read_back(blobs: &[Vec<u8>]) -> Result<StoredSession, String> {
        let compressed = join_secret(&blobs[0], |index| {
            blobs
                .get(index)
                .cloned()
                .ok_or_else(|| format!("part {index} is missing"))
        })?;
        decompress(&compressed)
    }

    #[test]
    fn small_session_keeps_the_single_credential_format() {
        let original = session(noise(1, 800));
        let compressed = compress(&original).unwrap();
        let blobs = split_secret(&compressed).unwrap();

        assert_eq!(blobs.len(), 1);
        assert_eq!(blobs[0], [MAGIC, compressed.as_slice()].concat());
        assert_eq!(
            read_back(&blobs).unwrap().access_token,
            original.access_token
        );
    }

    #[test]
    fn large_session_is_split_and_read_back() {
        let original = session(noise(1, 6000));
        let blobs = split_secret(&compress(&original).unwrap()).unwrap();

        assert!(blobs.len() > 1 && blobs.len() <= MAX_PARTS);
        assert!(blobs.iter().all(|blob| blob.len() <= MAX_CREDENTIAL_BYTES));
        assert!(blobs[0].starts_with(MAGIC_SPLIT));
        assert_eq!(
            read_back(&blobs).unwrap().access_token,
            original.access_token
        );
    }

    #[test]
    fn session_needing_too_many_credentials_is_refused() {
        let compressed = compress(&session(noise(1, 20_000))).unwrap();
        assert!(split_secret(&compressed).is_err());
    }

    #[test]
    fn parts_of_different_sessions_are_rejected() {
        let mut blobs = split_secret(&compress(&session(noise(1, 6000))).unwrap()).unwrap();
        let other = split_secret(&compress(&session(noise(2, 6000))).unwrap()).unwrap();
        blobs[1].clone_from(&other[1]);

        assert!(read_back(&blobs).is_err());
    }

    #[test]
    fn missing_part_is_an_error() {
        let mut blobs = split_secret(&compress(&session(noise(1, 6000))).unwrap()).unwrap();
        blobs.truncate(1);

        assert!(read_back(&blobs).is_err());
    }
}
