//! Frontend commands: read and remap each shortcut.

use tauri::AppHandle;

use super::kinds::ShortcutKind;
use super::registry::remap_shortcut;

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
    remap_shortcut(&app, ShortcutKind::OverlayVisibility, shortcut)
}

/// Remap the interactive-mode (click-through) shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_overlay_interactive_shortcut(
    app: AppHandle,
    shortcut: String,
) -> Result<String, String> {
    remap_shortcut(&app, ShortcutKind::OverlayInteractive, shortcut)
}

/// Remap the dictation toggle shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_dictation_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(&app, ShortcutKind::Dictation, shortcut)
}

/// Remap the new-chat shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_new_chat_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(&app, ShortcutKind::NewChat, shortcut)
}
