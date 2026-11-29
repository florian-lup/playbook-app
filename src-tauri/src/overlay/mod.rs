//! Overlay feature: window creation, visibility, click-through, focus,
//! placement, and prefs. Owns its settings keys; depends on `window` for the
//! generic builder (never the other way around).

mod click_through;
mod create;
mod focus;
mod placement;
mod prefs;
mod visibility;

pub(crate) use click_through::{apply_click_through_state, toggle_interactive_mode, ClickThrough};
pub(crate) use create::create_overlay_window;
pub use create::show_overlay;
pub(crate) use focus::external_foreground_pid;
pub(crate) use focus::PrevForeground;
pub use focus::{enable_overlay_focus, release_overlay_focus};
pub(crate) use placement::window_state_plugin;
pub use placement::{get_overlay_monitor, list_monitors, set_overlay_monitor};
pub use prefs::{get_always_on_top, get_launch_hidden, set_always_on_top, set_launch_hidden};
pub(crate) use visibility::toggle_visibility;
