use keyring::{Entry, Error as KeyringError};

use super::StoredSession;

const SERVICE: &str = "com.playbook.app";
const ACCOUNT: &str = "supabase_session";

fn entry() -> Result<Entry, String> {
    Entry::new(SERVICE, ACCOUNT).map_err(|e| e.to_string())
}

pub fn save_session(session: &StoredSession) -> Result<(), String> {
    let payload = serde_json::to_string(session).map_err(|e| e.to_string())?;
    entry()?.set_password(&payload).map_err(|e| e.to_string())
}

pub fn get_session() -> Result<Option<StoredSession>, String> {
    match entry()?.get_password() {
        Ok(payload) => {
            let session: StoredSession =
                serde_json::from_str(&payload).map_err(|e| e.to_string())?;
            Ok(Some(session))
        }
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
