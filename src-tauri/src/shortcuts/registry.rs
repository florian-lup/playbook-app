//! OS registration: the kind ↔ handler bindings, conflict detection, apply
//! with rollback, remap, and startup registration.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;

use super::handlers::{
    on_dictation_shortcut, on_new_chat_shortcut, on_overlay_interactive_shortcut,
    on_overlay_visibility_shortcut, ShortcutHandler,
};
use super::kinds::ShortcutKind;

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

/// One remappable global shortcut: kind, conflict label, and press handler.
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

/// Re-register `kind` under a new accelerator and persist it, rolling back
/// the OS registration if the save fails.
pub(super) fn remap_shortcut(
    app: &AppHandle,
    kind: ShortcutKind,
    shortcut: String,
) -> Result<String, String> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Err("shortcut must not be empty".into());
    }

    let binding = binding_for(kind);
    let previous = app.state::<RegisteredShortcuts>().get(kind);

    apply_shortcut(app, binding, trimmed)?;

    if let Err(err) = kind.save(app, trimmed) {
        // Keep the OS registration in sync with disk/UI: undo the remap.
        match previous {
            Some(ref old) => {
                let _ = apply_shortcut(app, binding, old);
            }
            None => {
                let _ = app.global_shortcut().unregister(trimmed);
                app.state::<RegisteredShortcuts>().set(kind, None);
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
