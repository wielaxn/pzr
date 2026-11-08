//! Who hears a sound and what the sound is worth to them (spec `sim/noise-hearing.md` N3 to N5, N8; ledger `sim.noise.spread.001`,
//! `sim.zombies.hearing.001`).
//!
//! A zombie that is not busy with a target responds to a sound exactly when the sound is worth something to it. The worth falls
//! with the square of the distance from the full volume at the sound to nothing at the zombie's reach, the sound's radius times the
//! factor of the zombie's hearing statistic, and falls faster across room walls.

use pz_actors::placement::Position;
use pz_core::WorldRng;
use pz_world::{RoomId, SquarePos, WorldView};

use crate::logic::sound::{Sound, SoundSource};
use crate::logic::tunables::HearingTunables;

/// How the places of a sound and a zombie compare (spec N4): outdoors counts as no room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Places {
	/// Both outdoors, or in the same room.
	Same,
	/// In different rooms.
	OtherRoom,
	/// Exactly one of them is in a room.
	RoomAndOutdoors,
}

impl Places {
	/// Compares the room of the sound's square with the room of the zombie's.
	pub fn of_rooms(
		sound: Option<RoomId>,
		zombie: Option<RoomId>,
	) -> Places {
		match (sound, zombie) {
			(None, None) => Places::Same,
			(Some(a), Some(b)) if a == b => Places::Same,
			(Some(_), Some(_)) => Places::OtherRoom,
			_ => Places::RoomAndOutdoors,
		}
	}

	/// Reads the rooms of two squares from the world.
	pub fn in_world(
		world: &dyn WorldView,
		sound: SquarePos,
		zombie: SquarePos,
	) -> Places {
		Places::of_rooms(room_of(world, sound), room_of(world, zombie))
	}

	/// The factor on the squared distance (spec N4: 1, 1.2 and 1.2 x 1.4).
	pub fn factor(
		self,
		tunables: &HearingTunables,
	) -> f64 {
		match self {
			Places::Same => 1.0,
			Places::OtherRoom => tunables.other_room_factor,
			Places::RoomAndOutdoors => {
				tunables.other_room_factor * tunables.room_to_outdoors_factor
			}
		}
	}
}

fn room_of(
	world: &dyn WorldView,
	pos: SquarePos,
) -> Option<RoomId> {
	world.square(pos).and_then(|square| square.room())
}

/// The distance a sound has travelled to a listener: flat distance between the sound's square and the listener, one level of
/// difference counting `tiles_per_level` squares (N4).
pub fn sound_distance(
	tunables: &HearingTunables,
	sound: &Sound,
	listener_x: f64,
	listener_y: f64,
	listener_level: i32,
) -> f64 {
	let flat_x = listener_x - f64::from(sound.x);
	let flat_y = listener_y - f64::from(sound.y);
	let depth = f64::from(listener_level - sound.level) * tunables.tiles_per_level;
	(flat_x * flat_x + flat_y * flat_y + depth * depth).sqrt()
}

/// The reach of a sound for a listener of hearing statistic `stat` (1 to 3): the radius times the statistic's factor.
pub fn reach(
	tunables: &HearingTunables,
	radius: u32,
	stat: u8,
) -> f64 {
	let index = usize::from(stat.clamp(1, 3) - 1);
	f64::from(radius) * tunables.radius_multiplier_by_stat[index]
}

/// What a sound is worth at `distance`: the volume times one minus the places' factor times the squared distance over the squared
/// reach; nothing when that is negative (N4, exact in 336 open-field values and 800 values between rooms).
pub fn worth(
	tunables: &HearingTunables,
	sound: &Sound,
	stat: u8,
	distance: f64,
	places: Places,
) -> f64 {
	let reach = reach(tunables, sound.radius, stat);
	if sound.radius == 0 || reach <= 0.0 {
		return 0.0;
	}
	let left = 1.0 - places.factor(tunables) * distance * distance / (reach * reach);
	if left > 0.0 {
		f64::from(sound.volume) * left
	} else {
		0.0
	}
}

/// Whether a zombie that is not busy responds to the sound: it is worth something to it, judged from the zombie's whole-number
/// square (the floor of its position, N5). A sound made by a zombie never draws one (N9).
pub fn zombie_hears(
	tunables: &HearingTunables,
	world: &dyn WorldView,
	sound: &Sound,
	zombie: Position,
	stat: u8,
) -> bool {
	if sound.source == SoundSource::Zombie {
		return false;
	}
	let (square_x, square_y, level) = zombie.square();
	let distance = sound_distance(tunables, sound, f64::from(square_x), f64::from(square_y), level);
	let places = Places::in_world(
		world,
		SquarePos::new(sound.x, sound.y, sound.level),
		SquarePos::new(square_x, square_y, level),
	);
	worth(tunables, sound, stat, distance, places) > 0.0
}

/// The spot a zombie walks toward after hearing a sound (N8). With a clear line the spot is the sound's square moved by a random
/// amount in each direction, as large as its Manhattan distance over 2.5; without one, a random spot within a few squares of it.
pub fn spot_to_walk_to(
	tunables: &HearingTunables,
	sound: &Sound,
	zombie: Position,
	stat: u8,
	line_is_clear: bool,
	rng: &mut WorldRng,
) -> (i32, i32) {
	let spread = if line_is_clear {
		let manhattan =
			(zombie.x - f64::from(sound.x)).abs() + (zombie.y - f64::from(sound.y)).abs();
		(manhattan * tunables.aim_spread_per_square).floor() as i32
	} else {
		let (smallest, largest) = tunables.blocked_spread_range;
		let by_stat = tunables.blocked_spread_by_stat[usize::from(stat.clamp(1, 3) - 1)];
		by_stat.clamp(smallest, largest)
	};
	(sound.x + offset_within(spread, rng), sound.y + offset_within(spread, rng))
}

fn offset_within(
	spread: i32,
	rng: &mut WorldRng,
) -> i32 {
	rng.int_in_range(i64::from(-spread), i64::from(spread)).map_or(0, |value| value as i32)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::fake::{FlatWorld, flat_catalog};

	fn sound(
		radius: u32,
		volume: u32,
	) -> Sound {
		Sound {
			x: 100,
			y: 100,
			level: 0,
			radius,
			volume,
			source: SoundSource::Player,
		}
	}

	fn open_ground() -> FlatWorld {
		FlatWorld::new(flat_catalog(&[]))
	}

	// spec: noise-hearing N4 open field: radius 13, volume 20, statistic 2 (reach 13): at 6.5 squares a quarter of the distance
	// squared is used, so 20 x (1 - 0.25) = 15.
	#[test]
	fn the_worth_falls_with_the_square_of_the_distance() {
		let tunables = HearingTunables::default();
		let value = worth(&tunables, &sound(13, 20), 2, 6.5, Places::Same);
		assert!((value - 15.0).abs() < 1e-9, "{value}");
	}

	// spec: noise-hearing N3. The same sound at the same distance for the three statistics: radius 10 at 14 squares.
	#[test]
	fn the_hearing_statistic_scales_the_reach() {
		let tunables = HearingTunables::default();
		let s = sound(10, 10);
		assert!(worth(&tunables, &s, 1, 14.0, Places::Same) > 0.0); // reach 30
		assert_eq!(worth(&tunables, &s, 2, 14.0, Places::Same), 0.0); // reach 10
		assert_eq!(worth(&tunables, &s, 3, 4.6, Places::Same), 0.0); // reach 4.5
		assert!(worth(&tunables, &s, 3, 4.4, Places::Same) > 0.0);
	}

	// spec: noise-hearing N4 table: k is 1, 1.2 and 1.68.
	#[test]
	fn the_places_change_the_worth_by_the_measured_factors() {
		let tunables = HearingTunables::default();
		let s = sound(10, 100);
		let at = |places| worth(&tunables, &s, 2, 5.0, places);
		assert!((at(Places::Same) - 75.0).abs() < 1e-9);
		assert!((at(Places::OtherRoom) - 70.0).abs() < 1e-9);
		assert!((at(Places::RoomAndOutdoors) - 58.0).abs() < 1e-9);
	}

	// spec: noise-hearing N4: a level counts 3 squares, so one level up at flat distance 4 is 5 squares away.
	#[test]
	fn a_level_counts_three_squares() {
		let tunables = HearingTunables::default();
		let distance = sound_distance(&tunables, &sound(10, 10), 104.0, 100.0, 1);
		assert!((distance - 5.0).abs() < 1e-12);
	}

	// spec: noise-hearing N5/Ranges: a zombie exactly at the reach hears nothing; the square of the zombie decides, not its exact position.
	#[test]
	fn a_zombie_is_judged_from_its_whole_number_square() {
		let tunables = HearingTunables::default();
		let world = open_ground();
		let s = sound(10, 10);
		let at = |x: f64| {
			zombie_hears(
				&tunables,
				&world,
				&s,
				Position {
					x,
					y: 100.5,
					level: 0,
				},
				2,
			)
		};
		assert!(!at(110.0), "exactly at the reach");
		assert!(at(109.99), "the square is 109, one square inside");
		assert!(!at(110.99), "the square is 110");
		assert!(!at(90.99), "the square 90 is exactly 10 away");
		assert!(at(91.0));
	}

	// spec: noise-hearing N9: a sound made by a zombie never attracts a zombie; radius 0 makes no sound.
	#[test]
	fn zombie_made_and_zero_radius_sounds_draw_nobody() {
		let tunables = HearingTunables::default();
		let world = open_ground();
		let here = Position {
			x: 100.5,
			y: 100.5,
			level: 0,
		};
		let mut thump = sound(20, 20);
		thump.source = SoundSource::Zombie;
		assert!(!zombie_hears(&tunables, &world, &thump, here, 1));
		assert!(!zombie_hears(&tunables, &world, &sound(0, 50), here, 1));
	}

	// spec: noise-hearing N4: outdoors counts as no room; a zombie in a room hears an outdoor sound with the factor 1.68.
	#[test]
	fn rooms_are_read_from_the_world() {
		let tunables = HearingTunables::default();
		let inside = SquarePos::new(105, 100, 0);
		let world = FlatWorld::new(flat_catalog(&[]))
			.with_square(inside, &[])
			.with_square(SquarePos::new(100, 100, 0), &[])
			.with_room(inside, RoomId(7));
		let s = sound(10, 10);
		// distance 5, reach 10: worth 10 x (1 - 1.68 x 0.25) = 5.8 > 0
		assert!(zombie_hears(
			&tunables,
			&world,
			&s,
			Position {
				x: 105.5,
				y: 100.5,
				level: 0
			},
			2
		));
		// distance 8: outdoors it is 10 x (1 - 0.64) > 0, inside 10 x (1 - 1.68 x 0.64) < 0
		let far_inside = SquarePos::new(108, 100, 0);
		let walled = FlatWorld::new(flat_catalog(&[]))
			.with_square(far_inside, &[])
			.with_square(SquarePos::new(100, 100, 0), &[])
			.with_room(far_inside, RoomId(7));
		let zombie = Position {
			x: 108.5,
			y: 100.5,
			level: 0,
		};
		assert!(!zombie_hears(&tunables, &walled, &s, zombie, 2));
		assert!(zombie_hears(&tunables, &open_ground(), &s, zombie, 2));
	}

	// spec: noise-hearing N8: with a clear line the spot lies within the Manhattan distance over 2.5 of the sound.
	#[test]
	fn the_spot_is_near_the_sound_in_proportion_to_the_distance() {
		let tunables = HearingTunables::default();
		let s = sound(30, 30);
		let mut rng = WorldRng::from_seed(3);
		let zombie = Position {
			x: 120.5,
			y: 100.5,
			level: 0,
		};
		for _ in 0..500 {
			let (x, y) = spot_to_walk_to(&tunables, &s, zombie, 2, true, &mut rng);
			assert!((x - 100).abs() <= 8 && (y - 100).abs() <= 8);
		}
		let next_to = Position {
			x: 100.5,
			y: 101.5,
			level: 0,
		};
		assert_eq!(spot_to_walk_to(&tunables, &s, next_to, 2, true, &mut rng), (100, 100));
	}

	// spec: noise-hearing N8/zombie-behaviour B7: without a clear line a random spot within 2 squares, 4 for poor hearing.
	#[test]
	fn a_blocked_line_gives_a_small_random_spot() {
		let tunables = HearingTunables::default();
		let s = sound(30, 30);
		let mut rng = WorldRng::from_seed(5);
		let far = Position {
			x: 130.5,
			y: 100.5,
			level: 0,
		};
		for _ in 0..500 {
			let (x, y) = spot_to_walk_to(&tunables, &s, far, 2, false, &mut rng);
			assert!((x - 100).abs() <= 2 && (y - 100).abs() <= 2);
			let (x, y) = spot_to_walk_to(&tunables, &s, far, 3, false, &mut rng);
			assert!((x - 100).abs() <= 4 && (y - 100).abs() <= 4);
		}
	}
}
