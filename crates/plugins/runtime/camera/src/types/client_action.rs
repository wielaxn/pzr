//! The things the player can ask the camera to do.

use pz_input::action_enum;

/// The client's actions. Their bindings are in the controls plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientAction {
	PanUp,
	PanDown,
	PanLeft,
	PanRight,
	ZoomIn,
	ZoomOut,
	ResetView,
	Quit,
}

action_enum!(ClientAction);
