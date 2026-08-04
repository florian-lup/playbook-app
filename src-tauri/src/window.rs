use std::time::Duration;

use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};
use tokio::sync::Mutex;

use crate::{auth, placement, settings, window_label};

/// Serialize create/show/hide/close so concurrent `show_auth` / `show_overlay`
/// invokes cannot race past the "window exists?" check and open duplicates.
static WINDOW_SWITCH_LOCK: Mutex<()> = Mutex::const_new(());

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

pub(crate) fn create_window(app: &AppHandle, label: &str) -> Result<(), String> {
    if app.get_webview_window(label).is_some() {
        return Ok(());
    }

    let config = window_config(app, label)?;
    let mut builder = WebviewWindowBuilder::from_config(app, &config).map_err(|e| e.to_string())?;

    if label == window_label::OVERLAY {
        // Never steal game focus on create (startup, shortcut, post-auth).
        // `launchHidden` only affects cold start; switch_to shows after create.
        builder = builder
            .always_on_top(settings::always_on_top(app))
            .focused(false)
            .visible(!settings::launch_hidden(app));
    }

    let window = builder.build().map_err(|e| e.to_string())?;

    if label == window_label::OVERLAY {
        // Start in the released state: the overlay only becomes focusable on
        // hover (enable_overlay_focus), so a click before the first mouseenter
        // can never steal game focus.
        if let Err(err) = window.set_focusable(false) {
            eprintln!("failed to make overlay non-focusable: {err}");
        }
        if let Err(err) = placement::apply_overlay_placement(app, &window) {
            eprintln!("failed to apply overlay placement: {err}");
        }
        placement::attach_placement_listener(&window);
    }

    Ok(())
}

async fn switch_to(app: AppHandle, open_label: &str, close_label: &str) -> Result<(), String> {
    let guard = WINDOW_SWITCH_LOCK.lock().await;

    // Create/show the target first so the UI can switch before the caller goes away.
    if let Some(window) = app.get_webview_window(open_label) {
        show_window(&window, should_focus(open_label))?;
    } else {
        create_window(&app, open_label)?;
        // Explicit show so launch-hidden does not apply to post-auth / intentional opens.
        if let Some(window) = app.get_webview_window(open_label) {
            show_window(&window, should_focus(open_label))?;
        }
    }

    let to_close = app.get_webview_window(close_label);
    if let Some(ref window) = to_close {
        // Hide (don't destroy) so the invoke response can still reach the caller.
        window.hide().map_err(|e| e.to_string())?;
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
    switch_to(app, window_label::AUTH, window_label::OVERLAY).await
}

#[tauri::command]
pub async fn show_overlay(app: AppHandle) -> Result<(), String> {
    if !auth::has_stored_session() {
        return Err("cannot show overlay without a stored session".into());
    }
    switch_to(app, window_label::OVERLAY, window_label::AUTH).await
}
