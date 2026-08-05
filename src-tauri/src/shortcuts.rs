//! Remappable global shortcuts: persistence (settings store), OS
//! registration, and press handlers.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};
use tauri_plugin_store::StoreExt;

use crate::overlay;
use crate::settings_store::SETTINGS_FILE;
use crate::window_label;

/// Frontend listens for these on the overlay webview.
const DICTATION_EVENT: &str = "shortcut-dictation";
const NEW_CHAT_EVENT: &str = "shortcut-new-chat";

const SHORTCUTS_KEY: &str = "shortcuts";
const OVERLAY_VISIBILITY_KEY: &str = "overlayVisibility";
const OVERLAY_INTERACTIVE_KEY: &str = "overlayInteractive";
const DICTATION_KEY: &str = "dictation";
const NEW_CHAT_KEY: &str = "newChat";

const DEFAULT_OVERLAY_VISIBILITY_SHORTCUT: &str = "Control+Space";
const DEFAULT_OVERLAY_INTERACTIVE_SHORTCUT: &str = "Shift+Space";
const DEFAULT_DICTATION_SHORTCUT: &str = "Control+Shift+Space";
const DEFAULT_NEW_CHAT_SHORTCUT: &str = "Control+Shift+N";

/// Identifies one of the remappable global shortcuts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum ShortcutKind {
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
    fn load(self, app: &AppHandle) -> String {
        read_shortcut(app, self.key(), self.default())
    }

    fn save(self, app: &AppHandle, shortcut: &str) -> Result<(), String> {
        save_shortcut(app, self.key(), shortcut)
    }
}

/// Currently OS-registered shortcut per kind (managed state).
#[derive(Default)]
pub(crate) struct RegisteredShortcuts(Mutex<HashMap<ShortcutKind, String>>);

impl RegisteredShortcuts {
    fn get(&self, kind: ShortcutKind) -> Option<String> {
        self.0.lock().ok().and_then(|map| map.get(&kind).cloned())
    }

    fn set(&self, kind: ShortcutKind, value: Option<String>) {
        if let Ok(mut map) = self.0.lock() {
            match value {
                Some(shortcut) => map.insert(kind, shortcut),
                None => map.remove(&kind),
            };
        }
    }
}

type ShortcutHandler = fn(&AppHandle, &Shortcut, ShortcutEvent);

/// One remappable global shortcut: store key, OS registration, and press handler.
struct ShortcutBinding {
    kind: ShortcutKind,
    /// Human-readable name used in conflict errors.
    conflict_label: &'static str,
    handler: ShortcutHandler,
}

const BINDINGS: [ShortcutBinding; 4] = [
    ShortcutBinding {
        kind: ShortcutKind::OverlayVisibility,
        conflict_label: "Show / hide overlay",
        handler: on_overlay_visibility_shortcut,
    },
    ShortcutBinding {
        kind: ShortcutKind::OverlayInteractive,
        conflict_label: "Interactive mode",
        handler: on_overlay_interactive_shortcut,
    },
    ShortcutBinding {
        kind: ShortcutKind::Dictation,
        conflict_label: "Dictation",
        handler: on_dictation_shortcut,
    },
    ShortcutBinding {
        kind: ShortcutKind::NewChat,
        conflict_label: "New chat",
        handler: on_new_chat_shortcut,
    },
];

fn binding_for(kind: ShortcutKind) -> &'static ShortcutBinding {
    BINDINGS
        .iter()
        .find(|binding| binding.kind == kind)
        .expect("missing shortcut binding")
}

fn on_overlay_visibility_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        overlay::toggle_visibility(app);
    }
}

fn on_overlay_interactive_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        overlay::toggle_interactive_mode(app);
    }
}

/// Show the overlay (if present) and notify the frontend to handle a chat action.
fn emit_overlay_chat_shortcut(app: &AppHandle, event_name: &str) {
    let Some(window) = app.get_webview_window(window_label::OVERLAY) else {
        return;
    };
    let _ = window.show();
    overlay::apply_click_through_state(app);
    let _ = window.emit(event_name, ());
}

fn on_dictation_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        emit_overlay_chat_shortcut(app, DICTATION_EVENT);
    }
}

fn on_new_chat_shortcut(app: &AppHandle, _shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state() == ShortcutState::Pressed {
        emit_overlay_chat_shortcut(app, NEW_CHAT_EVENT);
    }
}

/// Action name holding `shortcut`, if any action other than `target` uses it.
fn conflicting_action(
    app: &AppHandle,
    target: ShortcutKind,
    shortcut: &str,
) -> Option<&'static str> {
    let registered = app.state::<RegisteredShortcuts>();
    let map = registered.0.lock().ok()?;
    BINDINGS.iter().find_map(|binding| {
        if binding.kind == target {
            return None;
        }
        let current = map.get(&binding.kind)?;
        current
            .eq_ignore_ascii_case(shortcut)
            .then_some(binding.conflict_label)
    })
}

fn apply_shortcut(
    app: &AppHandle,
    binding: &ShortcutBinding,
    shortcut: &str,
) -> Result<(), String> {
    if let Some(action) = conflicting_action(app, binding.kind, shortcut) {
        return Err(format!("shortcut is already used by \"{action}\""));
    }

    let registered = app.state::<RegisteredShortcuts>();
    let previous = registered.get(binding.kind);

    if let Some(ref old) = previous {
        let _ = app.global_shortcut().unregister(old.as_str());
    }

    app.global_shortcut()
        .on_shortcut(shortcut, binding.handler)
        .map_err(|e| {
            if let Some(ref old) = previous {
                let _ = app
                    .global_shortcut()
                    .on_shortcut(old.as_str(), binding.handler);
                registered.set(binding.kind, Some(old.clone()));
            }
            e.to_string()
        })?;

    registered.set(binding.kind, Some(shortcut.to_string()));

    Ok(())
}

fn remap_shortcut(
    app: &AppHandle,
    binding: &ShortcutBinding,
    shortcut: String,
) -> Result<String, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("shortcut must not be empty".into());
    }

    let previous = app.state::<RegisteredShortcuts>().get(binding.kind);

    apply_shortcut(app, binding, trimmed)?;

    if let Err(err) = binding.kind.save(app, trimmed) {
        // Keep the OS registration in sync with disk/UI: undo the remap.
        match previous {
            Some(ref old) => {
                let _ = apply_shortcut(app, binding, old);
            }
            None => {
                let _ = app.global_shortcut().unregister(trimmed);
                app.state::<RegisteredShortcuts>().set(binding.kind, None);
            }
        }
        return Err(err);
    }

    Ok(trimmed.to_string())
}

/// Register every global shortcut from the settings store (startup).
pub(crate) fn register_all(app: &AppHandle) {
    for binding in &BINDINGS {
        let shortcut = binding.kind.load(app);
        if let Err(err) = apply_shortcut(app, binding, &shortcut) {
            eprintln!(
                "failed to register {} shortcut: {err}",
                binding.conflict_label
            );
        }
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

/// Remap the always-on show/hide shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_visibility_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(&app, binding_for(ShortcutKind::OverlayVisibility), shortcut)
}

/// Remap the interactive-mode (click-through) shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_interactive_shortcut(
    app: AppHandle,
    shortcut: String,
) -> Result<String, String> {
    remap_shortcut(
        &app,
        binding_for(ShortcutKind::OverlayInteractive),
        shortcut,
    )
}

/// Remap the dictation toggle shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_dictation_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(&app, binding_for(ShortcutKind::Dictation), shortcut)
}

/// Remap the new-chat shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_new_chat_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(&app, binding_for(ShortcutKind::NewChat), shortcut)
}

// --- Persistence (settings.json, nested under "shortcuts") ---

fn read_shortcut(app: &AppHandle, key: &str, default: &str) -> String {
    let Ok(store) = app.store(SETTINGS_FILE) else {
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
    let store = app.store(SETTINGS_FILE).map_err(|e| e.to_string())?;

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
