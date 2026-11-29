//! Remappable global shortcuts.
//!
//! Split by concern: `kinds` (settings keys, defaults, persistence),
//! `handlers` (what each press does), `registry` (OS registration, conflict
//! checks, remap rollback), and `commands` (frontend get/set commands).

mod commands;
mod handlers;
mod kinds;
mod registry;

pub use commands::{
    get_new_chat_shortcut, get_overlay_interactive_shortcut, get_overlay_visibility_shortcut,
    resume_shortcuts, set_new_chat_shortcut, set_overlay_interactive_shortcut,
    set_overlay_visibility_shortcut, suspend_shortcuts,
};
pub(crate) use registry::{register_all, RegisteredShortcuts};
