//! Generic window plumbing: create from `tauri.conf.json` config, show,
//! reveal, and switch between the two app windows.
//!
//! This module knows nothing about the overlay beyond its label (used to
//! decide focus-on-show). Overlay-specific creation lives in `overlay`.

use std::time::Duration;

use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};
use tokio::sync::Mutex;

use crate::window_label;

/// Serialize create/show/hide/close so concurrent `show_auth` / `show_overlay`
/// invokes cannot race past the "window exists?" check and open duplicates.
static WINDOW_SWITCH_LOCK: Mutex<()> = Mutex::const_new(());

type WindowBuilder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

fn window_config(
    app: &AppHandle,
    label: &str,
) -> Result<tauri::utils::config::WindowConfig, String> {
    app.config()
        .app
        .windows
        .iter()
        .find(|w| w.label == label)
        .cloned()
        .ok_or_else(|| format!("window config not found for label '{label}'"))
}

/// Build a window from its `tauri.conf.json` config, unless it already exists.
/// `configure` lets the caller adjust the builder (visibility, focus, …).
/// Returns the window only when it was created by this call.
pub(crate) fn create_from_config<'a>(
    app: &'a AppHandle,
    label: &str,
    configure: impl FnOnce(WindowBuilder<'a>) -> WindowBuilder<'a>,
) -> Result<Option<WebviewWindow>, String> {
    if app.get_webview_window(label).is_some() {
        return Ok(None);
    }

    let config = window_config(app, label)?;
    let builder = WebviewWindowBuilder::from_config(app, &config).map_err(|e| e.to_string())?;
    let window = configure(builder).build().map_err(|e| e.to_string())?;
    Ok(Some(window))
}

/// Create a window exactly as configured (used for auth).
pub(crate) fn create_window(app: &AppHandle, label: &str) -> Result<(), String> {
    create_from_config(app, label, |builder| builder).map(|_| ())
}

/// Show a window. Overlay never steals focus (gaming); auth does.
fn show_window(window: &WebviewWindow, focus: bool) -> Result<(), String> {
    window.show().map_err(|e| e.to_string())?;
    if focus {
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn should_focus(label: &str) -> bool {
    label != window_label::OVERLAY
}

/// Best-effort unminimize + show (tray / single-instance). Overlay stays unfocused.
pub(crate) fn try_reveal_window(window: &WebviewWindow) {
    let _ = window.unminimize();
    let _ = show_window(window, should_focus(window.label()));
}

/// Close `close_label` and show `open_label`, creating the target first via
/// `create_hidden` if needed. `create_hidden` must build the window invisible
/// so a slow create (WebView2) does not flash beside the window we are about
/// to close.
pub(crate) async fn switch_to(
    app: AppHandle,
    open_label: &str,
    close_label: &str,
    create_hidden: impl FnOnce(&AppHandle) -> Result<(), String>,
) -> Result<(), String> {
    let guard = WINDOW_SWITCH_LOCK.lock().await;

    // Warm the target while still hidden so a cold WebView create cannot sit
    // on screen next to the outgoing window (sign-out recreate is the slow path).
    if app.get_webview_window(open_label).is_none() {
        create_hidden(&app)?;
    }

    let to_close = app.get_webview_window(close_label);
    if let Some(ref window) = to_close {
        // Hide first so an always-on-top overlay cannot linger above auth.
        // Keep the webview alive briefly so the invoke response can still land.
        window.hide().map_err(|e| e.to_string())?;
    }

    if let Some(window) = app.get_webview_window(open_label) {
        show_window(&window, should_focus(open_label))?;
    }

    drop(guard);

    if to_close.is_some() {
        let app = app.clone();
        let close_label = close_label.to_string();
        tauri::async_runtime::spawn(async move {
            // Let the command complete and deliver IPC while the caller is only hidden.
            tokio::time::sleep(Duration::from_millis(50)).await;
            let _guard = WINDOW_SWITCH_LOCK.lock().await;
            if let Some(window) = app.get_webview_window(&close_label) {
                // A later opposite switch may have re-shown this window — leave it alone.
                if matches!(window.is_visible(), Ok(false)) {
                    let _ = window.close();
                }
            }
        });
    }

    Ok(())
}

#[tauri::command]
pub async fn show_auth(app: AppHandle) -> Result<(), String> {
    switch_to(app, window_label::AUTH, window_label::OVERLAY, |app| {
        create_from_config(app, window_label::AUTH, |builder| builder.visible(false)).map(|_| ())
    })
    .await
}
