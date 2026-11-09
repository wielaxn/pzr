//! What the player's hands did this frame, read once.

use crate::types::window_size::WindowSize;

/// What the player's hands did this frame, read once (spec O1: the first step of the camera's frame).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampled {
	/// The pointer pair the game reads, in window pixels (P10).
	pub mouse: (f32, f32),
	/// The wheel: -1 in (wheel up), +1 out, 0 none. A burst of notches in one poll is one step (Z7a).
	pub wheel_del: i32,
	/// The zoom keys, on the press edge: -1 in, +1 out, 0 none (Z7b).
	pub key_del: i32,
	/// The aim input: the aim key, or the right mouse button once it has been down 0.15 s (P3a). The pan key is not aiming (P4).
	pub aim_held: bool,
	/// The pan key (P4).
	pub pan_key_held: bool,
	pub window: WindowSize,
	/// The wall clock in milliseconds since the run began.
	pub now_ms: f64,
	/// How long the frame took in seconds.
	pub frame_seconds: f32,
}
