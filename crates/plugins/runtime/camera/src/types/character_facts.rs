//! The facts about the followed character the camera's rules look at.

use pz_render_shared::projection::FollowedPosition;

use crate::types::vehicle_facts::VehicleFacts;

/// The facts about the followed character the camera's rules look at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterFacts {
	/// Where the character is drawn, in squares; `level` is its height in levels (continuous on stairs).
	pub place: FollowedPosition,
	/// The character climbs a rope or a ladder (F4).
	pub climbing: bool,
	pub vehicle: Option<VehicleFacts>,
	/// The character's render offset, 0 in stock play (F5).
	pub render_offset: f32,
	/// The player is aiming (P3).
	pub aiming: bool,
	/// The player is blocked from moving, which also blocks the pan key (P4).
	pub movement_blocked: bool,
	pub dead: bool,
	/// The square has a roof or a room (Z4).
	pub indoors: bool,
	pub hunting_zombie_near: bool,
	pub targeted_recently: bool,
	pub running_or_sprinting: bool,
}

impl CharacterFacts {
	/// A character standing at `place` doing nothing the camera cares about.
	pub fn standing_at(place: FollowedPosition) -> CharacterFacts {
		CharacterFacts {
			place,
			climbing: false,
			vehicle: None,
			render_offset: 0.0,
			aiming: false,
			movement_blocked: false,
			dead: false,
			indoors: false,
			hunting_zombie_near: false,
			targeted_recently: false,
			running_or_sprinting: false,
		}
	}
}
