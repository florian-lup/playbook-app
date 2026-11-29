/// Every command in `lib.rs` `invoke_handler`. Tauri generates an
/// `allow-<command>` permission for each (underscores become dashes); the
/// sets in `permissions/` group them and `capabilities/` grants the sets.
/// A command missing here cannot be called from any window.
const COMMANDS: &[&str] = &[
    "save_session",
    "clear_session",
    "get_session",
    "show_auth",
    "show_overlay",
    "get_detected_game",
    "get_game_detection",
    "set_game_detection",
    "get_auto_launch",
    "set_auto_launch",
    "get_always_on_top",
    "set_always_on_top",
    "get_launch_hidden",
    "set_launch_hidden",
    "list_monitors",
    "get_overlay_monitor",
    "set_overlay_monitor",
    "get_overlay_visibility_shortcut",
    "get_overlay_interactive_shortcut",
    "get_new_chat_shortcut",
    "set_overlay_visibility_shortcut",
    "set_overlay_interactive_shortcut",
    "set_new_chat_shortcut",
    "suspend_shortcuts",
    "resume_shortcuts",
    "enable_overlay_focus",
    "release_overlay_focus",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run tauri-build");
}
