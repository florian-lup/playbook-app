//! Generic window plumbing: create from `tauri.conf.json` config, show,
//! reveal, and switch between the two app windows.
//!
//! This module knows nothing about the overlay beyond its label (used to
//! decide focus-on-show). Overlay-specific creation lives in `overlay`.

use std::sync::PoisonError;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};

use crate::window_label;

/// How long a replaced window stays alive, hidden, before it is closed. Its
/// webview started the switch and still has to receive the command's reply.
const RETIRE_DELAY: Duration = Duration::from_millis(50);

/// How long to wait for a closed window to be gone before giving up.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(2);

/// How often to look whether a closed window is gone.
const CLOSE_POLL: Duration = Duration::from_millis(10);

/// Coordinates the two app windows. Managed state.
#[derive(Default)]
pub(crate) struct WindowSwitch {
    /// Held for a whole switch, and afterwards until the window it replaced
    /// is gone, so the create / show / hide / close steps of two switches
    /// never interleave and cannot open duplicates.
    lock: tokio::sync::Mutex<()>,
    /// The window a switch has replaced: hidden now, closed shortly after.
    /// `None` once it is gone, or once a switch back has put it in use again.
    retiring: std::sync::Mutex<Option<&'static str>>,
}

impl WindowSwitch {
    fn retiring(&self) -> Option<&'static str> {
        *self.retiring.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_retiring(&self, label: Option<&'static str>) {
        *self.retiring.lock().unwrap_or_else(PoisonError::into_inner) = label;
    }
}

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

/// Runs `action` on a window that is in use: it exists, no switch is
/// underway, and no switch has replaced it. Otherwise returns `None` without
/// running it. A switch that starts meanwhile waits until `action` returns.
///
/// For everything that touches a window from outside a switch (shortcuts,
/// tray). It never waits for the lock, so it is safe on the main thread,
/// which a switch itself needs in order to create its window.
pub(crate) fn with_window_in_use<T>(
    app: &AppHandle,
    label: &str,
    action: impl FnOnce(&WebviewWindow) -> T,
) -> Option<T> {
    let switch = app.state::<WindowSwitch>();
    let _guard = switch.lock.try_lock().ok()?;
    if switch.retiring() == Some(label) {
        return None;
    }
    let window = app.get_webview_window(label)?;
    Some(action(&window))
}

/// Close `close_label` and show `open_label`, creating the target first via
/// `create_hidden` if needed. `create_hidden` must build the window invisible
/// so a slow create (WebView2) does not flash beside the window we are about
/// to close.
pub(crate) async fn switch_to(
    app: AppHandle,
    open_label: &'static str,
    close_label: &'static str,
    create_hidden: impl FnOnce(&AppHandle) -> Result<(), String>,
) -> Result<(), String> {
    let switch = app.state::<WindowSwitch>();
    let guard = switch.lock.lock().await;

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

    // The target is in use from here, even if an earlier switch had replaced
    // it and not closed it yet; the outgoing window is the one on its way out.
    switch.set_retiring(to_close.as_ref().map(|_| close_label));
    drop(guard);

    if to_close.is_some() {
        tauri::async_runtime::spawn(close_retiring(app.clone(), close_label));
    }

    Ok(())
}

/// Closes the window a switch replaced, unless a later switch back has put
/// it in use again.
async fn close_retiring(app: AppHandle, label: &'static str) {
    tokio::time::sleep(RETIRE_DELAY).await;

    let switch = app.state::<WindowSwitch>();
    let _guard = switch.lock.lock().await;
    if switch.retiring() != Some(label) {
        return;
    }

    if let Some(window) = app.get_webview_window(label) {
        // `destroy` rather than `close`: nothing gets to veto it.
        if let Err(err) = window.destroy() {
            eprintln!("failed to close window '{label}': {err}");
        }
    }

    // `destroy` only asks the event loop. The window is gone once Tauri no
    // longer lists it, and the lock is kept until then: a switch that started
    // sooner would find the dying window, show it instead of creating a new
    // one, and be left with no window at all.
    let deadline = Instant::now() + CLOSE_TIMEOUT;
    while app.get_webview_window(label).is_some() && Instant::now() < deadline {
        tokio::time::sleep(CLOSE_POLL).await;
    }

    if app.get_webview_window(label).is_some() {
        // Still marked as retiring, so nothing shows it by accident. The
        // next switch either reuses it or tries to close it again.
        eprintln!("window '{label}' was not closed in time");
        return;
    }
    switch.set_retiring(None);
}

#[tauri::command]
pub async fn show_auth(app: AppHandle) -> Result<(), String> {
    switch_to(app, window_label::AUTH, window_label::OVERLAY, |app| {
        create_from_config(app, window_label::AUTH, |builder| builder.visible(false)).map(|_| ())
    })
    .await
}
