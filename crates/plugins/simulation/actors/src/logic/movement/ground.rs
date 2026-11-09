//! The ground under the feet (spec player-locomotion PL-V2): wet natural ground and sand lower the base speed.

/// PL-V2: the base speed falls by this times the ground-wetness value (0 to 1) on natural ground outdoors. Measured at wetness 0, 0.25,
/// 0.5 and 1 on a field: base 0.8, 0.7375, 0.675, 0.55 (golden `player-loco`, `locomotion_ground.lua`).
pub const BASE_SPEED_LOST_PER_WETNESS: f32 = 0.25;
/// PL-V2: sand takes this much more off the base speed (source only; no sand square was found in the scanned map).
pub const BASE_SPEED_LOST_ON_SAND: f32 = 0.05;

/// What the character stands on.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GroundUnderfoot {
	pub outdoors: bool,
	/// The floor is natural ground (grass, dirt), not road, concrete or an interior floor.
	pub natural_floor: bool,
	/// The rain's wet-ground value, 0 to 1.
	pub wetness: f32,
	pub sand: bool,
}

/// PL-V2: how much the ground takes off the base speed. Only outdoors and only on natural floors; indoors, on a road or on any other
/// floor neither term applies.
pub fn ground_speed_penalty(ground: &GroundUnderfoot) -> f32 {
	if !ground.outdoors || !ground.natural_floor {
		return 0.0;
	}
	let sand = if ground.sand {
		BASE_SPEED_LOST_ON_SAND
	} else {
		0.0
	};
	BASE_SPEED_LOST_PER_WETNESS * ground.wetness + sand
}

#[cfg(test)]
mod tests {
	use super::*;

	fn field(wetness: f32) -> GroundUnderfoot {
		GroundUnderfoot {
			outdoors: true,
			natural_floor: true,
			wetness,
			sand: false,
		}
	}

	/// The golden: base speed 0.8, 0.7375, 0.675 and 0.55 on a field at wetness 0, 0.25, 0.5 and 1.
	#[test]
	fn wet_natural_ground_outdoors_lowers_the_base_speed_as_measured() {
		for (wetness, base) in [(0.0, 0.8), (0.25, 0.7375), (0.5, 0.675), (1.0, 0.55)] {
			assert!((0.8 - ground_speed_penalty(&field(wetness)) - base).abs() < 1e-6);
		}
	}

	/// The golden: the same wetness on a street outdoors and on an interior floor changed nothing (base 0.8).
	#[test]
	fn roads_and_indoors_are_not_slowed() {
		let street = GroundUnderfoot {
			natural_floor: false,
			..field(1.0)
		};
		let indoors = GroundUnderfoot {
			outdoors: false,
			..field(1.0)
		};
		assert_eq!(ground_speed_penalty(&street), 0.0);
		assert_eq!(ground_speed_penalty(&indoors), 0.0);
	}

	#[test]
	fn sand_takes_a_twentieth_more() {
		let sand = GroundUnderfoot {
			sand: true,
			..field(0.5)
		};
		assert!((ground_speed_penalty(&sand) - 0.175).abs() < 1e-6);
	}
}
