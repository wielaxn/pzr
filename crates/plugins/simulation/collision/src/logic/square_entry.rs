//! Whether the objects on a square stop a character from walking onto it (spec `sim/object-collision.md`, OB1 and OB2).
//!
//! A `solid` square always stops. A `solidtrans` square (furniture, bins, boulders: filled but see-through) stops too, unless a low
//! fence or a window sits where a character could climb through: a low fence on the square itself, on the square south of it or on the
//! square east of it, a window on the square itself, a north-edge window on the square south of it, or a west-edge window on the
//! square east of it. The edge test of the step (OB3) is made afterwards and is not part of this rule.

use crate::types::joined_walk_facts::JoinedWalkFacts;

/// Whether the target square stops a character, from its own facts and those of the squares south and east of it.
pub fn square_stops_walking(
	own: JoinedWalkFacts,
	south: JoinedWalkFacts,
	east: JoinedWalkFacts,
) -> bool {
	own.solid || (own.solid_trans && !has_way_through(own, south, east))
}

fn has_way_through(
	own: JoinedWalkFacts,
	south: JoinedWalkFacts,
	east: JoinedWalkFacts,
) -> bool {
	let low_fence_near = own.low_fence || south.low_fence || east.low_fence;
	let own_window = own.window_north || own.window_west;
	low_fence_near || own_window || south.window_north || east.window_west
}

#[cfg(test)]
mod tests {
	use super::*;

	const NOTHING: JoinedWalkFacts = JoinedWalkFacts {
		solid: false,
		solid_trans: false,
		low_fence: false,
		window_north: false,
		window_west: false,
	};

	fn bin() -> JoinedWalkFacts {
		JoinedWalkFacts {
			solid_trans: true,
			..NOTHING
		}
	}

	fn fence() -> JoinedWalkFacts {
		JoinedWalkFacts {
			low_fence: true,
			..NOTHING
		}
	}

	fn north_window() -> JoinedWalkFacts {
		JoinedWalkFacts {
			window_north: true,
			..NOTHING
		}
	}

	fn west_window() -> JoinedWalkFacts {
		JoinedWalkFacts {
			window_west: true,
			..NOTHING
		}
	}

	fn joined(
		a: JoinedWalkFacts,
		b: JoinedWalkFacts,
	) -> JoinedWalkFacts {
		JoinedWalkFacts {
			solid: a.solid || b.solid,
			solid_trans: a.solid_trans || b.solid_trans,
			low_fence: a.low_fence || b.low_fence,
			window_north: a.window_north || b.window_north,
			window_west: a.window_west || b.window_west,
		}
	}

	#[test]
	fn ob1_a_plain_see_through_solid_square_stops_and_an_empty_one_does_not() {
		assert!(square_stops_walking(bin(), NOTHING, NOTHING));
		assert!(!square_stops_walking(NOTHING, NOTHING, NOTHING));
	}

	#[test]
	fn ob2_a_low_fence_on_the_square_south_of_it_lets_it_pass() {
		assert!(!square_stops_walking(bin(), fence(), NOTHING));
	}

	#[test]
	fn ob2_a_low_fence_on_the_square_east_of_it_lets_it_pass() {
		assert!(!square_stops_walking(bin(), NOTHING, fence()));
	}

	#[test]
	fn ob2_a_low_fence_on_the_square_itself_lets_it_pass() {
		assert!(!square_stops_walking(joined(bin(), fence()), NOTHING, NOTHING));
	}

	#[test]
	fn ob2_a_window_on_the_square_itself_lets_it_pass() {
		assert!(!square_stops_walking(joined(bin(), north_window()), NOTHING, NOTHING));
		assert!(!square_stops_walking(joined(bin(), west_window()), NOTHING, NOTHING));
	}

	#[test]
	fn ob2_a_north_window_on_the_square_south_of_it_lets_it_pass() {
		assert!(!square_stops_walking(bin(), north_window(), NOTHING));
	}

	#[test]
	fn ob2_a_west_window_on_the_square_east_of_it_lets_it_pass() {
		assert!(!square_stops_walking(bin(), NOTHING, west_window()));
	}

	#[test]
	fn ob2_the_other_edge_window_of_a_neighbour_does_not_help() {
		assert!(square_stops_walking(bin(), west_window(), NOTHING));
		assert!(square_stops_walking(bin(), NOTHING, north_window()));
	}

	#[test]
	fn ob2_a_solid_square_has_no_exception() {
		let solid = JoinedWalkFacts {
			solid: true,
			..NOTHING
		};
		assert!(square_stops_walking(solid, fence(), fence()));
		assert!(square_stops_walking(joined(solid, bin()), fence(), north_window()));
	}
}
