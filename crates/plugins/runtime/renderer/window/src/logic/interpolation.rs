//! Drawing a moving thing between its last two updates.
//!
//! pzr:dev D050 the picture draws the player between the last two updates (one update behind), where the original draws once per update
//!
//! The game steps 60 times a second and a display may show more pictures than that. A thing the player watches move is kept as two
//! places, where it was after the update before the last and where it is after the last one, and each picture draws it a fraction of
//! the way from the first to the second, the fraction of an update the picture is made after the last one. The picture is thus one update
//! behind the game and never ahead of it: it is interpolation, nothing is guessed. The local player uses it; zombies and other players
//! can use the same two functions.

use pz_render_shared::projection::FollowedPosition;

/// A step longer than this many squares in one update is a jump (the spawn, a teleport), not walking: it is not drawn as a glide.
pub const MOST_SQUARES_PER_UPDATE: f64 = 2.0;

/// A change of height of more than this many levels in one update is a jump (a rope or ladder climbed a level, a teleport to another
/// floor), not a stairs or a fall: it is not drawn as a glide. A stairs lifts the character by under a fiftieth of a level an update
/// and the fastest fall by under a tenth.
pub const MOST_LEVELS_PER_UPDATE: f64 = 0.5;

/// The value `blend` of the way from `previous` to `current` (0 gives `previous`, 1 gives `current`).
pub fn blend_between(
	previous: f64,
	current: f64,
	blend: f64,
) -> f64 {
	previous + (current - previous) * blend.clamp(0.0, 1.0)
}

/// The angle `blend` of the way from `previous` to `current` the short way round (radians; the result stays within a half turn of
/// `previous`).
pub fn blend_angle(
	previous: f64,
	current: f64,
	blend: f64,
) -> f64 {
	let mut difference = (current - previous).rem_euclid(std::f64::consts::TAU);
	if difference > std::f64::consts::PI {
		difference -= std::f64::consts::TAU;
	}
	previous + difference * blend.clamp(0.0, 1.0)
}

/// The place `blend` of the way from `previous` to `current`, its height (the level, fraction included) too: a character on a stairs or
/// in a fall is drawn between its heights.
pub fn blend_place(
	previous: FollowedPosition,
	current: FollowedPosition,
	blend: f64,
) -> FollowedPosition {
	FollowedPosition {
		x: blend_between(previous.x, current.x, blend),
		y: blend_between(previous.y, current.y, blend),
		level: blend_between(previous.level, current.level, blend),
	}
}

/// Where a thing was after the update before the last and where it is after the last one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastTwoUpdates {
	pub previous: FollowedPosition,
	pub current: FollowedPosition,
}

impl LastTwoUpdates {
	/// A thing that has not moved yet: both places are `at`.
	pub fn standing_at(at: FollowedPosition) -> LastTwoUpdates {
		LastTwoUpdates {
			previous: at,
			current: at,
		}
	}

	/// Takes the place after a frame that ran `updates_run` updates. No update leaves the places as they are. One update makes the old
	/// current place the previous one. Several (a slow frame) put the previous place one update back on the straight line from the old
	/// place to the new one, which is exact for walking. A jump is not drawn as a glide.
	pub fn after_updates(
		&mut self,
		now: FollowedPosition,
		updates_run: u32,
	) {
		if updates_run == 0 {
			return;
		}
		let (dx, dy) = (now.x - self.current.x, now.y - self.current.y);
		let dz = now.level - self.current.level;
		let each = f64::from(updates_run);
		// pzr:dev D050 a change of height of over half a level in one update (a climbed rope or ladder, a teleport) is a jump, drawn at once like a jump in x and y
		let jumped = dx.hypot(dy) > MOST_SQUARES_PER_UPDATE * each
			|| dz.abs() > MOST_LEVELS_PER_UPDATE * each;
		self.previous = if jumped {
			now
		} else {
			FollowedPosition {
				x: now.x - dx / each,
				y: now.y - dy / each,
				level: now.level - dz / each,
			}
		};
		self.current = now;
	}

	/// The place `blend` of the way through the update after the last one's.
	pub fn blended(
		&self,
		blend: f64,
	) -> FollowedPosition {
		blend_place(self.previous, self.current, blend)
	}
}

/// Where a thing faced after the update before the last and after the last one, in radians of the direction `(east, south)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastTwoFacings {
	pub previous: f64,
	pub current: f64,
}

impl LastTwoFacings {
	/// A thing that has not turned yet: both facings are `angle`.
	pub fn standing_at(angle: f64) -> LastTwoFacings {
		LastTwoFacings {
			previous: angle,
			current: angle,
		}
	}

	/// Takes the facing after a frame that ran `updates_run` updates: no update leaves the facings as they are, any number makes the old
	/// current facing the previous one.
	pub fn after_updates(
		&mut self,
		now: f64,
		updates_run: u32,
	) {
		if updates_run == 0 {
			return;
		}
		self.previous = self.current;
		self.current = now;
	}

	/// The facing `blend` of the way through the update after the last one's, the short way round.
	pub fn blended(
		&self,
		blend: f64,
	) -> f64 {
		blend_angle(self.previous, self.current, blend)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn at(
		x: f64,
		y: f64,
	) -> FollowedPosition {
		FollowedPosition {
			x,
			y,
			level: 0.0,
		}
	}

	#[test]
	fn a_blend_of_zero_is_the_previous_place_and_of_one_the_current() {
		assert_eq!(blend_place(at(1.0, 2.0), at(3.0, 6.0), 0.0), at(1.0, 2.0));
		assert_eq!(blend_place(at(1.0, 2.0), at(3.0, 6.0), 1.0), at(3.0, 6.0));
		assert_eq!(blend_place(at(1.0, 2.0), at(3.0, 6.0), 0.25), at(1.5, 3.0));
	}

	#[test]
	fn a_blend_outside_zero_to_one_never_goes_past_the_places() {
		assert_eq!(blend_between(10.0, 20.0, 1.7), 20.0);
		assert_eq!(blend_between(10.0, 20.0, -0.3), 10.0);
	}

	#[test]
	fn a_blended_place_is_between_the_two_heights() {
		let higher = FollowedPosition {
			level: 0.04,
			..at(0.0, 0.0)
		};
		assert!((blend_place(at(0.0, 0.0), higher, 0.5).level - 0.02).abs() < 1e-12);
	}

	#[test]
	fn a_change_of_floor_by_climbing_is_not_drawn_as_a_glide() {
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		let upstairs = FollowedPosition {
			level: 1.0,
			..at(0.0, 0.0)
		};
		places.after_updates(upstairs, 1);
		assert_eq!(places.blended(0.5).level, 1.0);
	}

	#[test]
	fn a_stairs_lifts_by_equal_steps_with_the_place() {
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		let lifted = |walked: f64, lift: f64| FollowedPosition {
			level: lift,
			..at(walked, 0.0)
		};
		places.after_updates(lifted(0.03, 0.01), 1);
		places.after_updates(lifted(0.06, 0.02), 1);
		let shown = places.blended(0.5);
		assert!((shown.level - 0.015).abs() < 1e-12);
	}

	#[test]
	fn one_update_makes_the_old_place_the_previous_one() {
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		places.after_updates(at(0.03, 0.0), 1);
		assert_eq!((places.previous, places.current), (at(0.0, 0.0), at(0.03, 0.0)));
		places.after_updates(at(0.06, 0.0), 1);
		assert_eq!((places.previous, places.current), (at(0.03, 0.0), at(0.06, 0.0)));
	}

	#[test]
	fn a_frame_without_an_update_keeps_both_places_so_the_blend_moves_along_them() {
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		places.after_updates(at(0.03, 0.0), 1);
		places.after_updates(at(0.03, 0.0), 0);
		assert_eq!((places.previous, places.current), (at(0.0, 0.0), at(0.03, 0.0)));
		assert!((places.blended(0.5).x - 0.015).abs() < 1e-12);
	}

	#[test]
	fn two_updates_in_a_frame_put_the_previous_place_one_update_back() {
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		places.after_updates(at(0.06, -0.02), 2);
		assert!((places.previous.x - 0.03).abs() < 1e-12);
		assert!((places.previous.y + 0.01).abs() < 1e-12);
		assert_eq!(places.current, at(0.06, -0.02));
	}

	#[test]
	fn a_jump_is_not_drawn_as_a_glide() {
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		places.after_updates(at(500.0, 300.0), 1);
		assert_eq!(places.previous, at(500.0, 300.0));
		assert_eq!(places.blended(0.5), at(500.0, 300.0));
	}

	/// A walk of equal steps drawn at a display faster than the updates: every picture moves, by the same amount.
	#[test]
	fn pictures_between_updates_move_by_equal_steps() {
		const STEP: f64 = 0.0267;
		let mut places = LastTwoUpdates::standing_at(at(0.0, 0.0));
		let mut shown = Vec::new();
		let mut walked = 0.0;
		let mut carried = 0.0;
		for _ in 0..300 {
			carried += 60.0 / 144.0;
			let mut updates = 0;
			while carried >= 1.0 {
				carried -= 1.0;
				updates += 1;
				walked += STEP;
			}
			places.after_updates(at(walked, 0.0), updates);
			shown.push(places.blended(carried).x);
		}
		let steps: Vec<f64> = shown.windows(2).skip(5).map(|pair| pair[1] - pair[0]).collect();
		let ideal = STEP * 60.0 / 144.0;
		for step in steps {
			assert!((step - ideal).abs() < 1e-9, "step {step} against {ideal}");
		}
	}

	#[test]
	fn an_angle_blends_the_short_way_round_a_half_turn_mark() {
		use std::f64::consts::PI;
		let across = blend_angle(PI - 0.1, -PI + 0.1, 0.5);
		assert!((across - PI).abs() < 1e-9, "{across}");
		assert!((blend_angle(0.0, 1.0, 0.25) - 0.25).abs() < 1e-12);
		assert_eq!(blend_angle(0.5, 2.0, 7.0), 2.0);
	}

	#[test]
	fn facings_after_a_frame_with_no_update_stay() {
		let mut facings = LastTwoFacings::standing_at(0.0);
		facings.after_updates(1.0, 0);
		assert_eq!(facings, LastTwoFacings::standing_at(0.0));
		facings.after_updates(1.0, 1);
		assert_eq!((facings.previous, facings.current), (0.0, 1.0));
	}
}
