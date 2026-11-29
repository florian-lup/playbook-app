//! Frontend commands: read and remap each shortcut.

use tauri::AppHandle;

use super::kinds::ShortcutKind;
use super::registry::{
    remap_shortcut, resume_shortcuts as resume_registered, suspend_shortcuts as suspend_registered,
};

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

/// Remap the new-chat shortcut. Does not enable/disable the feature.
#[tauri::command]
pub fn set_new_chat_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    remap_shortcut(&app, ShortcutKind::NewChat, shortcut)
}

/// Unregister every global shortcut while the user is recording a new one.
#[tauri::command]
pub fn suspend_shortcuts(app: AppHandle) -> Result<(), String> {
    suspend_registered(&app)
}

/// Register the shortcuts again after recording ends.
#[tauri::command]
pub fn resume_shortcuts(app: AppHandle) -> Result<(), String> {
    resume_registered(&app)
}
