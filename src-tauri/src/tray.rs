use std::time::Duration;

use tauri::{
    menu::{MenuBuilder, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

use crate::window::{try_reveal_window, with_window_in_use};
use crate::window_label;

const WINDOW_LABELS: [&str; 2] = [window_label::OVERLAY, window_label::AUTH];

/// The overlay listens for this, finishes saving chat, then exits the app.
const QUIT_REQUESTED_EVENT: &str = "quit-requested";

/// How long the overlay gets to finish saving before the app exits anyway.
/// Longer than the frontend's own flush timeout.
const QUIT_GRACE: Duration = Duration::from_millis(2500);

pub(crate) fn setup(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = MenuBuilder::new(app).item(&quit).build()?;

    let icon = app
        .default_window_icon()
        .ok_or("missing default window icon")?
        .clone();

    let _tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("Playbook")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            if event.id().as_ref() == "quit" {
                request_quit(app);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

/// Quit from the tray. With the overlay open, ask it to finish saving chat
/// first; it exits the app itself when done. Exit regardless after
/// `QUIT_GRACE`, so a busy or broken webview cannot keep the app alive.
fn request_quit(app: &AppHandle) {
    let asked = app
        .get_webview_window(window_label::OVERLAY)
        .is_some_and(|overlay| overlay.emit(QUIT_REQUESTED_EVENT, ()).is_ok());
    if !asked {
        app.exit(0);
        return;
    }

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(QUIT_GRACE).await;
        app.exit(0);
    });
}

/// Reveal the window in use. During a switch there is nothing to do: the
/// switch shows its own target.
pub(crate) fn show_window(app: &AppHandle) {
    for label in WINDOW_LABELS {
        if with_window_in_use(app, label, try_reveal_window).is_some() {
            return;
        }
    }
}
