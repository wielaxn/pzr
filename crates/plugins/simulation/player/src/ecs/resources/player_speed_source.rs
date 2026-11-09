//! Where the player's walking speed comes from.

/// Where the speed of the player's step comes from. The stock moves the player by the clips it plays (animation-clips AC17), and the
/// clips of the animation plugin reproduce its start-up, steady speed and stops (the recorded movement of every update of the walk, run
/// and sprint to 1e-5 tile; the rose runs' windows within 0.45 tiles a second and the 70-update distance within 3 percent), so they are
/// the default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PlayerSpeedSource {
	/// The travel of the clips the animator plays.
	// pzr:dev D097 a player the animation plugin does not animate (no animation data loaded, or the plugin absent) moves by the fitted lines of client-rates G2 and G4, not by clips
	#[default]
	ClipTravel,
	/// The lines of client-rates G2 with the start-up curves of G4, whatever the animation says.
	FittedLines,
}
