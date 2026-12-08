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
	/// The aim input (default left control; the right mouse button aims too).
	Aim,
	/// The pan key; unbound by default, as in the original.
	PanCamera,
	ResetView,
	Quit,
	/// The run key (default left shift), held while the player moves.
	Run,
	/// The sprint key (default left alt), held while the player moves.
	Sprint,
	/// The sneak key (default C): each press flips the sneaking flag.
	Sneak,
	/// The interact key (default E): doors, windows and what is next to the player.
	Interact,
	/// The shove key (the stock binding Melee, default space): a shove with the bare hands, or a stomp at a zombie on the floor.
	Shove,
}

action_enum!(ClientAction);
