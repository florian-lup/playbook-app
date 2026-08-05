//! Overlay focus release for gaming: give OS focus back to the previous app.
//!
//! `set_focusable(false)` only sets `WS_EX_NOACTIVATE` (blocks *future*
//! activation). Restoring the previous foreground HWND is what actually moves
//! input; AttachThreadInput is required so SetFocus can target another process.

use std::sync::Mutex;

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::window_label;

/// Previous foreground window (raw HWND) before the overlay took focus.
/// Managed state.
#[derive(Default)]
pub(crate) struct PrevForeground(Mutex<Option<isize>>);

fn overlay_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(window_label::OVERLAY)
        .ok_or_else(|| "overlay window not found".into())
}

#[cfg(windows)]
fn capture_previous_foreground(app: &AppHandle) {
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    let foreground = unsafe { GetForegroundWindow() };
    if foreground.0.is_null() {
        return;
    }

    // Never save one of our own windows (overlay, auth) as the "game".
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(foreground, Some(&mut pid)) };
    if pid == unsafe { GetCurrentProcessId() } {
        return;
    }

    let state = app.state::<PrevForeground>();
    if let Ok(mut guard) = state.0.lock() {
        *guard = Some(foreground.0 as isize);
    };
}

/// Give foreground + keyboard to another process's window.
#[cfg(windows)]
fn force_foreground(target: windows::Win32::Foundation::HWND) {
    use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows::Win32::UI::Input::KeyboardAndMouse::{SetActiveWindow, SetFocus};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow,
    };

    unsafe {
        let current_thread = GetCurrentThreadId();
        let target_thread = GetWindowThreadProcessId(target, None);

        let foreground = GetForegroundWindow();
        let foreground_thread = if foreground.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(foreground, None)
        };

        let attached_target = target_thread != 0
            && target_thread != current_thread
            && AttachThreadInput(current_thread, target_thread, true).as_bool();
        let attached_foreground = foreground_thread != 0
            && foreground_thread != current_thread
            && foreground_thread != target_thread
            && AttachThreadInput(current_thread, foreground_thread, true).as_bool();

        // Clear our keyboard focus, then activate the game (queues attached).
        let _ = SetFocus(None);
        let _ = SetForegroundWindow(target);
        let _ = SetActiveWindow(target);
        let _ = SetFocus(Some(target));

        if attached_foreground {
            let _ = AttachThreadInput(current_thread, foreground_thread, false);
        }
        if attached_target {
            let _ = AttachThreadInput(current_thread, target_thread, false);
        }
    }
}

#[cfg(windows)]
fn clear_local_focus() {
    use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
    unsafe {
        let _ = SetFocus(None);
    }
}

#[cfg(windows)]
fn restore_previous_foreground(overlay: &WebviewWindow) -> Result<(), String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsWindow};

    let overlay_hwnd = overlay.hwnd().map_err(|e| e.to_string())?;

    // Only force-restore when the overlay actually holds foreground. Otherwise
    // (e.g. the user alt-tabbed elsewhere while hovering) we'd steal focus
    // from an unrelated app.
    if unsafe { GetForegroundWindow() } != overlay_hwnd {
        clear_local_focus();
        return Ok(());
    }

    // Take (not just read) so a consumed handle can't be replayed by a later
    // release that never went through a fresh capture.
    let state = overlay.state::<PrevForeground>();
    let saved = state
        .0
        .lock()
        .ok()
        .and_then(|mut guard| guard.take())
        .filter(|&hwnd| hwnd != 0 && hwnd != overlay_hwnd.0 as isize);

    let Some(raw) = saved else {
        clear_local_focus();
        return Ok(());
    };

    let target = HWND(raw as *mut _);
    if !unsafe { IsWindow(Some(target)).as_bool() } {
        clear_local_focus();
        return Ok(());
    }

    force_foreground(target);
    Ok(())
}

/// Remember the current foreground app (if not us), then enable overlay focus.
#[tauri::command]
pub fn enable_overlay_focus(app: AppHandle) -> Result<(), String> {
    let window = overlay_window(&app)?;

    #[cfg(windows)]
    capture_previous_foreground(&app);

    window.set_focusable(true).map_err(|e| e.to_string())?;
    Ok(())
}

/// Release overlay focus back to the previously focused app (e.g. a game).
#[tauri::command]
pub fn release_overlay_focus(app: AppHandle) -> Result<(), String> {
    let window = overlay_window(&app)?;

    #[cfg(windows)]
    restore_previous_foreground(&window)?;

    window.set_focusable(false).map_err(|e| e.to_string())?;
    Ok(())
}
