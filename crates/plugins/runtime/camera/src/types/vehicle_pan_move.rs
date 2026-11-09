//! How the vehicle pan moves in one update.

/// P7: how the pan moves this update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VehiclePanMove {
	/// The scaled speed is under 5: the pan returns toward the centre with the fraction `6.875 dt * strength`.
	ReturnSlowly {
		strength: f32,
	},
	/// The pan moves toward `target` by a fixed length per update ([`approach_length`]), by integer parts.
	Approach {
		target: (f32, f32),
		near_picture_edge: bool,
	},
}
