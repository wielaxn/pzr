//! The canvas the scene holds.

use crate::types::canvas::HeldCanvas;

/// The canvas drawn last and the map of its sprites, which the next camera is compared with.
#[derive(Default)]
pub struct HeldSlot {
	pub held: Option<HeldCanvas>,
	/// The canvases drawn so far.
	pub drawn: u64,
}
