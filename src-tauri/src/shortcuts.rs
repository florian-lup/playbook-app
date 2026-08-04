use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

use crate::overlay;
use crate::settings::ShortcutKind;
use crate::window_label;

/// Frontend listens for these on the overlay webview.
const DICTATION_EVENT: &str = "shortcut-dictation";
const NEW_CHAT_EVENT: &str = "shortcut-new-chat";

static REGISTERED_VISIBILITY_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_INTERACTIVE_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_DICTATION_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);
static REGISTERED_NEW_CHAT_SHORTCUT: Mutex<Option<String>> = Mutex::new(None);

type ShortcutHandler = fn(&AppHandle, &Shortcut, ShortcutEvent);

/// One remappable global shortcut: store key, OS registration, and press handler.
struct ShortcutBinding {
    kind: ShortcutKind,
    /// Human-readable name used in conflict errors.
    conflict_label: &'static str,
    registered: &'static Mutex<Option<String>>,
    handler: ShortcutHandler,
}

const BINDINGS: [ShortcutBinding; 4] = [
    ShortcutBinding {
        kind: ShortcutKind::OverlayVisibility,
        conflict_label: "Show / hide overlay",
        registered: &REGISTERED_VISIBILITY_SHORTCUT,
        handler: on_overlay_visibility_shortcut,
    },
    ShortcutBinding {
        kind: ShortcutKind::OverlayInteractive,
        conflict_label: "Interactive mode",
        registered: &REGISTERED_INTERACTIVE_SHORTCUT,
        handler: on_overlay_interactive_shortcut,
    },
    ShortcutBinding {
        kind: ShortcutKind::Dictation,
        conflict_label: "Dictation",
        registered: &REGISTERED_DICTATION_SHORTCUT,
        handler: on_dictation_shortcut,
    },
    ShortcutBinding {
        kind: ShortcutKind::NewChat,
        conflict_label: "New chat",
        registered: &REGISTERED_NEW_CHAT_SHORTCUT,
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
fn conflicting_action(target: &ShortcutBinding, shortcut: &str) -> Option<&'static str> {
    BINDINGS.iter().find_map(|binding| {
        if binding.kind == target.kind {
            return None;
        }
        let current = binding
            .registered
            .lock()
            .ok()
            .and_then(|guard| guard.clone())?;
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
    if let Some(action) = conflicting_action(binding, shortcut) {
        return Err(format!("shortcut is already used by \"{action}\""));
    }

    let previous = binding
        .registered
        .lock()
        .ok()
        .and_then(|guard| guard.clone());

    if let Some(ref old) = previous {
        let _ = app.global_shortcut().unregister(old.as_str());
    }

    let shortcut_owned = shortcut.to_string();
    app.global_shortcut()
        .on_shortcut(shortcut, binding.handler)
        .map_err(|e| {
            if let Some(ref old) = previous {
                let _ = app
                    .global_shortcut()
                    .on_shortcut(old.as_str(), binding.handler);
                if let Ok(mut guard) = binding.registered.lock() {
                    *guard = Some(old.clone());
                }
            }
            e.to_string()
        })?;

    if let Ok(mut guard) = binding.registered.lock() {
        *guard = Some(shortcut_owned);
    }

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

    let previous = binding
        .registered
        .lock()
        .ok()
        .and_then(|guard| guard.clone());

    apply_shortcut(app, binding, trimmed)?;

    if let Err(err) = binding.kind.save(app, trimmed) {
        // Keep the OS registration in sync with disk/UI: undo the remap.
        match previous {
            Some(ref old) => {
                let _ = apply_shortcut(app, binding, old);
            }
            None => {
                let _ = app.global_shortcut().unregister(trimmed);
                if let Ok(mut guard) = binding.registered.lock() {
                    *guard = None;
                }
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
