mod auth;
mod focus;
mod game;
mod placement;
mod settings;
mod shortcuts;
mod tray;

use auth::{
    clear_session, create_window, get_session, has_stored_session, save_session, show_auth,
    show_overlay,
};
use focus::{enable_overlay_focus, release_overlay_focus};
use game::get_detected_game;
use placement::{get_overlay_monitor, list_monitors, set_overlay_monitor};
use settings::{
    get_always_on_top, get_applied_hardware_acceleration, get_dictation_shortcut,
    get_hardware_acceleration, get_launch_hidden, get_new_chat_shortcut,
    get_overlay_interactive_shortcut, get_overlay_visibility_shortcut, set_always_on_top,
    set_hardware_acceleration, set_launch_hidden,
};
use shortcuts::{
    set_dictation_shortcut, set_new_chat_shortcut, set_overlay_interactive_shortcut,
    set_overlay_visibility_shortcut,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_process::init());

    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_global_shortcut::Builder::new().build())
            .plugin(tauri_plugin_autostart::Builder::new().build())
            .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
                tray::show_window(app);
            }));
    }

    builder
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            save_session,
            clear_session,
            get_session,
            show_auth,
            show_overlay,
            get_detected_game,
            get_always_on_top,
            set_always_on_top,
            get_launch_hidden,
            set_launch_hidden,
            get_hardware_acceleration,
            set_hardware_acceleration,
            get_applied_hardware_acceleration,
            list_monitors,
            get_overlay_monitor,
            set_overlay_monitor,
            get_overlay_visibility_shortcut,
            get_overlay_interactive_shortcut,
            get_dictation_shortcut,
            get_new_chat_shortcut,
            set_overlay_visibility_shortcut,
            set_overlay_interactive_shortcut,
            set_dictation_shortcut,
            set_new_chat_shortcut,
            enable_overlay_focus,
            release_overlay_focus,
        ])
        .setup(|app| {
            tray::setup(app)?;

            // WebView GPU flags must be set before any window is created.
            settings::apply_hardware_acceleration(app.handle());

            let label = if has_stored_session() {
                "overlay"
            } else {
                "auth"
            };
            create_window(app.handle(), label)?;

            #[cfg(desktop)]
            {
                if let Err(err) = shortcuts::register_overlay_visibility_shortcut(app.handle()) {
                    eprintln!("failed to register overlay visibility shortcut: {err}");
                }
                if let Err(err) = shortcuts::register_overlay_interactive_shortcut(app.handle()) {
                    eprintln!("failed to register overlay interactive shortcut: {err}");
                }
                if let Err(err) = shortcuts::register_dictation_shortcut(app.handle()) {
                    eprintln!("failed to register dictation shortcut: {err}");
                }
                if let Err(err) = shortcuts::register_new_chat_shortcut(app.handle()) {
                    eprintln!("failed to register new-chat shortcut: {err}");
                }
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
