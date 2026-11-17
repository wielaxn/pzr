//! The ground under the played player's feet as the speed variables read it (PL-V2, PL-B5, PL-B6): whether the square is outdoors, whether
//! its floor is natural ground, whether it is sand, and the climate's wet-ground value.

use pz_actors::logic::movement::GroundUnderfoot;
use pz_collision::{floor_is_natural, floor_is_sand};
use pz_world::{SquarePos, WorldView};

/// The ground at `place` on `level`, with `wetness` the climate's wet-ground value (0 to 1). Outdoors means no room round the square.
pub fn ground_at(
	world: &dyn WorldView,
	place: (f64, f64),
	level: i32,
	wetness: f32,
) -> GroundUnderfoot {
	let square = SquarePos::new(place.0.floor() as i32, place.1.floor() as i32, level);
	GroundUnderfoot {
		outdoors: world.room_at(square).is_none(),
		natural_floor: floor_is_natural(world, place, level),
		wetness,
		sand: floor_is_sand(world, place, level),
	}
}

#[cfg(test)]
mod tests {
	use pz_actors::logic::movement::ground_speed_penalty;
	use pz_world::FlatWorld;
	use pz_world::fake::{FlatObject, flat_catalog_with_values};

	use super::*;

	/// A row of squares: sand, grass, grass in a room, a street.
	fn row() -> FlatWorld {
		let tiles = flat_catalog_with_values(&[
			("blends_natural_01_5", &["solidfloor"], &[("FloorMaterial", "Sand")]),
			("blends_natural_01_22", &["solidfloor"], &[("FloorMaterial", "Grass_Dark")]),
			("blends_street_01_85", &["solidfloor"], &[]),
		]);
		FlatWorld::new(tiles)
			.with_square((0, 0, 0), &[FlatObject::plain("blends_natural_01_5")])
			.with_square((1, 0, 0), &[FlatObject::plain("blends_natural_01_22")])
			.with_square((2, 0, 0), &[FlatObject::plain("blends_natural_01_22")])
			.with_square((3, 0, 0), &[FlatObject::plain("blends_street_01_85")])
			.with_rooms(&[("kitchen", 0, vec![[2, 0, 1, 1]])])
	}

	fn penalty(
		world: &FlatWorld,
		x: f64,
		wetness: f32,
	) -> f32 {
		ground_speed_penalty(&ground_at(world, (x, 0.5), 0, wetness))
	}

	/// PL-V2: dry grass takes nothing, wet grass a quarter of the wetness, sand 0.05 more.
	#[test]
	fn sand_takes_a_twentieth_and_wet_grass_a_quarter_of_the_wetness() {
		let world = row();
		assert_eq!(penalty(&world, 1.5, 0.0), 0.0);
		assert!((penalty(&world, 1.5, 0.4) - 0.1).abs() < 1e-6);
		assert!((penalty(&world, 0.5, 0.0) - 0.05).abs() < 1e-6);
		assert!((penalty(&world, 0.5, 0.4) - 0.15).abs() < 1e-6);
	}

	/// PL-V2: neither term applies in a room or on a street.
	#[test]
	fn a_room_and_a_street_take_nothing_off() {
		let world = row();
		assert_eq!(penalty(&world, 2.5, 1.0), 0.0);
		assert_eq!(penalty(&world, 3.5, 1.0), 0.0);
	}
}
