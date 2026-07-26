mod auth;
mod game;
mod settings;
mod tray;

use auth::{
    clear_session, create_window, get_session, has_stored_session, save_session, show_auth,
    show_overlay,
};
use game::get_detected_game;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_process::init());

    #[cfg(desktop)]
    {
        builder = builder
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
        ])
        .setup(|app| {
            tray::setup(app)?;

            let label = if has_stored_session() {
                "overlay"
            } else {
                "auth"
            };
            create_window(app.handle(), label)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
