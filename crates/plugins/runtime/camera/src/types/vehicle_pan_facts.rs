//! What the vehicle pan needs to know of the vehicle.

/// P7: what the camera knows of the vehicle the player is in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VehiclePanFacts {
	/// The vehicle's speed in km/h (forward only).
	pub speed_kmh: f32,
	/// The vehicle's heading as a world direction.
	pub heading: (f32, f32),
	/// The smoothed heading kept from the earlier update.
	pub smoothed_heading: (f32, f32),
	/// The multiplayer correction of the speed (1 in single player, which is the default).
	pub speed_factor: f32,
	/// The player's screen position is within 75 zoom units of the picture's edge.
	pub near_picture_edge: bool,
}

impl Default for VehiclePanFacts {
	fn default() -> VehiclePanFacts {
		VehiclePanFacts {
			speed_kmh: 0.0,
			heading: (0.0, 0.0),
			smoothed_heading: (0.0, 0.0),
			speed_factor: 1.0,
			near_picture_edge: false,
		}
	}
}
