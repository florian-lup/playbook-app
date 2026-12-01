//! The remappable shortcut kinds: settings keys, defaults, and persistence
//! (nested under the `"shortcuts"` object in `settings.json`).

use serde_json::{Map, Value};
use tauri::AppHandle;

use crate::settings_store;

const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const OVERLAY_INTERACTIVE_KEY: &str = "overlayInteractive";
const NEW_CHAT_KEY: &str = "newChat";

const KNOWN_KEYS: &[&str] = &[
    OVERLAY_VISIBILITY_KEY,
    OVERLAY_INTERACTIVE_KEY,
    NEW_CHAT_KEY,
];

const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";
const DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT: &str = "Control+Shift+Z";
const DEFAULT_NEW_CHAT_SHORTCUT: &str = "Control+Shift+X";

/// Identifies one of the remappable global shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum ShortcutKind {
    OverlayVisibility,
    OverlayInteractive,
    NewChat,
}

impl ShortcutKind {
    const fn key(self) -> &'static str {
        match self {
            Self::OverlayVisibility => OVERLAY_VISIBILITY_KEY,
            Self::OverlayInteractive => OVERLAY_INTERACTIVE_KEY,
            Self::NewChat => NEW_CHAT_KEY,
        }
    }

    const fn default(self) -> &'static str {
        match self {
            Self::OverlayVisibility => DEFAULT_OVERLAY_VISIBILITY_SHORTCUT,
            Self::OverlayInteractive => DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT,
            Self::NewChat => DEFAULT_NEW_CHAT_SHORTCUT,
        }
    }

    /// Stored override, else default.
    pub(super) fn load(self, app: &AppHandle) -> String {
        stored_shortcuts(app)
            .get(self.key())
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| self.default().to_string())
    }

    pub(super) fn save(self, app: &AppHandle, shortcut: &str) -> Result<(), String> {
        let mut shortcuts = stored_shortcuts(app);
        shortcuts.insert(self.key().to_string(), Value::String(shortcut.to_string()));
        settings_store::save_value(app, SHORTCUTS_KEY, &shortcuts)
    }
}

/// Raw `"shortcuts"` object from the settings store (empty when missing).
///
/// Keys this build no longer recognizes are dropped and persisted, so a
/// removed shortcut does not stay in `settings.json`.
fn stored_shortcuts(app: &AppHandle) -> Map<String, Value> {
    let mut shortcuts: Map<String, Value> =
        settings_store::read_value(app, SHORTCUTS_KEY).unwrap_or_default();
    let before = shortcuts.len();
    shortcuts.retain(|key, _| KNOWN_KEYS.contains(&key.as_str()));
    if shortcuts.len() != before {
        let _ = settings_store::save_value(app, SHORTCUTS_KEY, &shortcuts);
    }
    shortcuts
}
