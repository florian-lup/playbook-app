mod auth;
mod game;
mod hardware_acceleration;
mod overlay;
mod settings_store;
mod shortcuts;
mod tray;
mod window;
mod window_label;

use auth::{clear_session, get_session, has_stored_session, save_session};
use game::get_detected_game;
use hardware_acceleration::{
    get_applied_hardware_acceleration, get_hardware_acceleration, set_hardware_acceleration,
};
use overlay::{
    enable_overlay_focus, get_always_on_top, get_launch_hidden, get_overlay_monitor, list_monitors,
    release_overlay_focus, set_always_on_top, set_launch_hidden, set_overlay_monitor, show_overlay,
};
use shortcuts::{
    get_dictation_shortcut, get_new_chat_shortcut, get_overlay_interactive_shortcut,
    get_overlay_visibility_shortcut, set_dictation_shortcut, set_new_chat_shortcut,
    set_overlay_interactive_shortcut, set_overlay_visibility_shortcut,
};
use window::show_auth;

pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(shortcuts::RegisteredShortcuts::default())
        .manage(overlay::ClickThrough::default())
        .manage(overlay::PrevForeground::default());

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
            hardware_acceleration::apply_hardware_acceleration(app.handle());

            if has_stored_session() {
                overlay::create_overlay_window(app.handle(), false)?;
            } else {
                window::create_window(app.handle(), window_label::AUTH)?;
            }

            #[cfg(desktop)]
            {
                shortcuts::register_all(app.handle());
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
