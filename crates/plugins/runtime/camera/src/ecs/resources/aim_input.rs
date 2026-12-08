//! The aim input the camera sampled, for the player that aims.

/// The aim input of the last camera frame: the aim key is held or the right mouse button has been held 0.15 s (camera P3a), and the pointer
/// pair the game reads in window pixels (camera P10). The camera samples it once a frame for the pan; the player reads this copy and does
/// not sample the mouse again. It is one frame old by the time a tick reads it, the same lag the pan has (D057).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AimInput {
	pub held: bool,
	pub mouse: (f32, f32),
	/// The left mouse button is down in this frame; whether it swings is decided by the player's aim state at each update.
	pub attack_held: bool,
}
