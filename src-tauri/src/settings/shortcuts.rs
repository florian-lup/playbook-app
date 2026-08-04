use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const OVERLAY_INTERACTIVE_KEY: &str = "overlayInteractive";
const DICTATION_KEY: &str = "dictation";
const NEW_CHAT_KEY: &str = "newChat";

const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";
const DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT: &str = "Shift+Space";
const DEFAULT_DICTATION_SHORTCUT: &str = "Control+Shift+Space";
const DEFAULT_NEW_CHAT_SHORTCUT: &str = "Control+Shift+N";

/// Identifies one of the remappable global shortcuts in the settings store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ShortcutKind {
    OverlayVisibility,
    OverlayInteractive,
    Dictation,
    NewChat,
}

impl ShortcutKind {
    const fn key(self) -> &'static str {
        match self {
            Self::OverlayVisibility => OVERLAY_VISIBILITY_KEY,
            Self::OverlayInteractive => OVERLAY_INTERACTIVE_KEY,
            Self::Dictation => DICTATION_KEY,
            Self::NewChat => NEW_CHAT_KEY,
        }
    }

    const fn default(self) -> &'static str {
        match self {
            Self::OverlayVisibility => DEFAULT_OVERLAY_VISIBILITY_SHORTCUT,
            Self::OverlayInteractive => DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT,
            Self::Dictation => DEFAULT_DICTATION_SHORTCUT,
            Self::NewChat => DEFAULT_NEW_CHAT_SHORTCUT,
        }
    }

    /// Stored override, else default.
    pub(crate) fn load(self, app: &AppHandle) -> String {
        read_shortcut(app, self.key(), self.default())
    }

    pub(crate) fn save(self, app: &AppHandle, shortcut: &str) -> Result<(), String> {
        save_shortcut(app, self.key(), shortcut)
    }
}

/// Stored override, else default.
#[tauri::command]
pub fn get_overlay_visibility_shortcut(app: AppHandle) -> String {
    ShortcutKind::OverlayVisibility.load(&app)
}

/// Stored override, else default.
#[tauri::command]
pub fn get_overlay_interactive_shortcut(app: AppHandle) -> String {
    ShortcutKind::OverlayInteractive.load(&app)
}

/// Stored override, else default.
#[tauri::command]
pub fn get_dictation_shortcut(app: AppHandle) -> String {
    ShortcutKind::Dictation.load(&app)
}

/// Stored override, else default.
#[tauri::command]
pub fn get_new_chat_shortcut(app: AppHandle) -> String {
    ShortcutKind::NewChat.load(&app)
}

fn read_shortcut(app: &AppHandle, key: &str, default: &str) -> String {
    let Ok(store) = app.store(super::SETTINGS_FILE) else {
        return default.to_string();
    };

    if let Some(shortcuts) = store.get(SHORTCUTS_KEY) {
        if let Some(value) = shortcuts.get(key).and_then(|v| v.as_str()) {
            if !value.is_empty() {
                return value.to_string();
            }
        }
    }

    default.to_string()
}

fn save_shortcut(app: &AppHandle, key: &str, shortcut: &str) -> Result<(), String> {
    let store = app.store(super::SETTINGS_FILE).map_err(|e| e.to_string())?;

    let mut shortcuts = store
        .get(SHORTCUTS_KEY)
        .and_then(|value| value.as_object().cloned())
        .unwrap_or_default();

    shortcuts.insert(
        key.to_string(),
        serde_json::Value::String(shortcut.to_string()),
    );

    store.set(SHORTCUTS_KEY, serde_json::Value::Object(shortcuts));
    store.save().map_err(|e| e.to_string())?;
    Ok(())
}
