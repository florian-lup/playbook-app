mod keychain;
mod window;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub(crate) use window::{create_window, try_reveal_window, try_show_and_focus};
pub use window::{show_auth, show_overlay};

/// Supabase Auth [`Session`](https://github.com/supabase/supabase-js/blob/master/packages/core/auth-js/src/lib/types.ts)
/// — snake_case so the JS client can pass the session object through unchanged.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredSession {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    pub token_type: String,
    pub user: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_refresh_token: Option<String>,
}

fn validate_session(session: &StoredSession) -> Result<(), String> {
    if session.access_token.is_empty() {
        return Err("access_token must not be empty".into());
    }
    if session.refresh_token.is_empty() {
        return Err("refresh_token must not be empty".into());
    }
    if session.token_type.is_empty() {
        return Err("token_type must not be empty".into());
    }
    if session.user.is_null() {
        return Err("user must be present".into());
    }
    Ok(())
}

#[tauri::command]
pub fn save_session(session: StoredSession) -> Result<(), String> {
    validate_session(&session)?;
    keychain::save_session(&session)
}

#[tauri::command]
pub fn clear_session() -> Result<(), String> {
    keychain::clear_session()
}

#[tauri::command]
pub fn get_session() -> Result<Option<StoredSession>, String> {
    keychain::get_session()
}

pub(crate) fn has_stored_session() -> bool {
    keychain::get_session()
        .ok()
        .flatten()
        .is_some_and(|s| !s.refresh_token.is_empty() && !s.access_token.is_empty())
}
