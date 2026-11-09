//! The aim input the host holds for the local player.

/// What the local player's aim input is doing. The host sets it before it runs the ticks owed, from the camera's sampled aim input (the
/// aim key or the right mouse button: one sample, shared with the pan) and the mouse point in the world at the height of the player's chest.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlayerAim {
	/// The aim key or the right mouse button is down (PL-A1).
	pub held: bool,
	/// A weapon is in hand. Only read when the aim rules ask for one; the hands are a later slice, so the host says `false`.
	pub armed: bool,
	/// The world point (east, south) the mouse is over at the height of the aim origin; `None` when the host has none.
	pub point: Option<(f64, f64)>,
}
