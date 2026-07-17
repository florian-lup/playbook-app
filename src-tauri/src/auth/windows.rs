use tauri::{AppHandle, Manager, WebviewWindowBuilder};

const AUTH_LABEL: &str = "auth";
const OVERLAY_LABEL: &str = "overlay";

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

pub fn create_window(app: &AppHandle, label: &str) -> Result<(), String> {
    if app.get_webview_window(label).is_some() {
        return Ok(());
    }

    let config = window_config(app, label)?;
    WebviewWindowBuilder::from_config(app, &config)
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?;
    Ok(())
}

async fn switch_to(app: AppHandle, open_label: &str, close_label: &str) -> Result<(), String> {
    // Create/show the target window first. Closing the caller window before the
    // invoke resolves aborts the webview and surfaces a generic frontend error.
    if let Some(window) = app.get_webview_window(open_label) {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    } else {
        create_window(&app, open_label)?;
    }

    if let Some(window) = app.get_webview_window(close_label) {
        window.close().map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn show_auth(app: AppHandle) -> Result<(), String> {
    switch_to(app, AUTH_LABEL, OVERLAY_LABEL).await
}

#[tauri::command]
pub async fn show_overlay(app: AppHandle) -> Result<(), String> {
    if !super::has_stored_session() {
        return Err("cannot show overlay without a stored session".into());
    }
    switch_to(app, OVERLAY_LABEL, AUTH_LABEL).await
}
