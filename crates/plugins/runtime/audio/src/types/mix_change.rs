//! What the game asks of the mix as a whole: shared parameters, volumes and pause.

use std::borrow::Cow;

/// One change to the mix. Names and paths are `Cow`s: a fixed one is borrowed and costs no allocation.
#[derive(Debug, Clone, PartialEq)]
pub enum MixChange {
	/// Set a parameter every event shares (weather, time of day, season, zone, room, music state).
	SetGlobal {
		/// The parameter's name.
		name: Cow<'static, str>,
		/// Its value.
		value: f32,
	},
	/// Set a user-volume handle of the mix (`vca:/Settings_Music`).
	SetVca {
		/// The handle's path.
		path: Cow<'static, str>,
		/// The volume, 0 and up.
		volume: f32,
	},
	/// Set the volume of a bus of the mix (`bus:/InGame`).
	SetBusVolume {
		/// The bus's path.
		path: Cow<'static, str>,
		/// The volume, 0 and up.
		volume: f32,
	},
	/// Set the master volume; numbers outside 0 to 1 are clamped.
	SetMasterVolume(f32),
	/// The window lost or regained focus: everything pauses until it is back.
	PauseForFocus(bool),
}
