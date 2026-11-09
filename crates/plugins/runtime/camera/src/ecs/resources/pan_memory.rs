//! What the pan keeps from update to update.

use crate::logic::pan_motion::{PanClock, PanState};

/// The pan's state, its clock and the vehicle heading it smooths.
#[derive(Debug, Clone, Copy, Default)]
pub struct PanMemory {
	pub state: PanState,
	pub clock: PanClock,
	/// P7: the smoothed heading of the vehicle.
	pub smoothed_heading: (f32, f32),
	/// The aim input as the previous frame read it: the pan moves by the aiming state of the frame before (see D057).
	pub previous_aim_input: bool,
}
