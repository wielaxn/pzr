//! The vehicle the camera's character sits in.

use crate::types::vehicle_pan_facts::VehiclePanFacts;

/// The vehicle the character sits in.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct VehicleFacts {
	/// The height of the vehicle's body in levels: the camera looks from here instead of the character's height (F4).
	pub body_level: f32,
	/// What the vehicle pan needs (P7).
	pub pan: VehiclePanFacts,
}
