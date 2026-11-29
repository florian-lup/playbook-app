//! Overlay window creation and the `show_overlay` command.
//!
//! Wraps the generic builder in `window` with overlay-specific behavior:
//! never steal game focus, respect always-on-top / launch-hidden prefs, and
//! apply saved placement.

use tauri::AppHandle;

use crate::auth;
use crate::autostart;
use crate::window;
use crate::window_label;

use super::click_through::reset_click_through;
use super::placement;
use super::prefs;

/// Create the overlay window if it does not exist yet.
///
/// `start_hidden`: build the webview invisible so a slow create (WebView2)
/// does not flash beside a window we are about to close; caller must `show`
/// it. When false (cold start), the overlay is shown unless the `launchHidden`
/// pref is on and the OS started the app at system startup.
pub(crate) fn create_overlay_window(app: &AppHandle, start_hidden: bool) -> Result<(), String> {
    // A launch by the user always shows the overlay.
    let hidden_launch = prefs::launch_hidden(app) && autostart::launched_at_startup();
    let visible = !start_hidden && !hidden_launch;

    let created = window::create_from_config(app, window_label::OVERLAY, |builder| {
        // Never steal game focus on create (startup, shortcut, post-auth).
        builder
            .always_on_top(prefs::always_on_top(app))
            .focused(false)
            .visible(visible)
    })?;

    let Some(window) = created else {
        return Ok(());
    };

    // The click-through flag belongs to the window before this one. Left
    // set, it would disagree with the new window, which takes clicks.
    reset_click_through(app);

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

    Ok(())
}

#[tauri::command]
pub async fn show_overlay(app: AppHandle) -> Result<(), String> {
    if !auth::has_stored_session() {
        return Err("cannot show overlay without a stored session".into());
    }
    window::switch_to(app, window_label::OVERLAY, window_label::AUTH, |app| {
        create_overlay_window(app, true)
    })
    .await
}
