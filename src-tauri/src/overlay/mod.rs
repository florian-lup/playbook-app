//! Overlay runtime behavior (visibility, click-through, focus, placement).
//!
//! Geometry apply lives in `placement`; prefs persistence in `settings`.

mod click_through;
mod focus;
mod placement;
mod visibility;

pub(crate) use click_through::{apply_click_through_state, toggle_interactive_mode};
pub use focus::{enable_overlay_focus, release_overlay_focus};
pub(crate) use placement::{apply_overlay_placement, attach_placement_listener};
pub use placement::{get_overlay_monitor, list_monitors, set_overlay_monitor};
pub(crate) use visibility::toggle_visibility;
