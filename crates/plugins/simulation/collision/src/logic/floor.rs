//! What a character stands on at a place: the highest floor, stairs or solid floor, under it (spec player-traversal TF1, PL-M4).

use pz_world::{SquareFlags, SquarePos, StairsTile, WorldView};

use super::stairs::stairs_height;

/// How many levels below the character's own are looked at for a floor. A fall from further up than this does not start.
pub const FLOOR_SEARCH_DEPTH: i32 = 16;

/// The height of the highest standing surface at `place` that is not more than `tolerance` above `z` (a stairs surface at its height
/// along the piece, a square with a solid floor at its level), or `None` when no level within [`FLOOR_SEARCH_DEPTH`] below holds one. A
/// floor higher than that is a ceiling over the character and is passed by.
pub fn floor_under(
	world: &dyn WorldView,
	place: (f64, f64),
	z: f64,
	tolerance: f64,
) -> Option<f64> {
	let (x, y) = (place.0.floor() as i32, place.1.floor() as i32);
	let top = (z + tolerance).floor() as i32;
	let tiles = world.tiles();
	(top - FLOOR_SEARCH_DEPTH..=top).rev().find_map(|level| {
		let square = world.square(SquarePos::new(x, y, level))?;
		let stairs = square.objects().find_map(|object| tiles.walk_facts(object.sprite()).stairs);
		let surface = match stairs {
			Some(tile) => f64::from(level) + stairs_height(tile, place),
			None if square.flags().has(SquareFlags::SOLID_FLOOR) => f64::from(level),
			None => return None,
		};
		(surface <= z + tolerance).then_some(surface)
	})
}

/// Whether the square holds a floor tile of natural ground (grass, dirt, sand): the picture's name begins `blends_natural`.
pub fn floor_is_natural(
	world: &dyn WorldView,
	place: (f64, f64),
	level: i32,
) -> bool {
	const NATURAL_GROUND: &str = "blends_natural";
	let Some(square) =
		world.square(SquarePos::new(place.0.floor() as i32, place.1.floor() as i32, level))
	else {
		return false;
	};
	let tiles = world.tiles();
	square.objects().any(|object| tiles.name(object.sprite()).starts_with(NATURAL_GROUND))
}

/// The floor material the tile definitions give to sand.
const SAND_MATERIAL: &str = "Sand";
const FLOOR_MATERIAL_PROPERTY: &str = "FloorMaterial";

/// Whether the square holds a floor tile whose definition names sand as its floor material (PL-V2, PL-B6: the sand's squares of the
/// stock's captures all carry such a tile, and no other square does).
pub fn floor_is_sand(
	world: &dyn WorldView,
	place: (f64, f64),
	level: i32,
) -> bool {
	let Some(square) =
		world.square(SquarePos::new(place.0.floor() as i32, place.1.floor() as i32, level))
	else {
		return false;
	};
	let tiles = world.tiles();
	square.objects().any(|object| {
		tiles
			.sprite(object.sprite())
			.and_then(|sprite| sprite.property(FLOOR_MATERIAL_PROPERTY))
			.is_some_and(|material| material == SAND_MATERIAL)
	})
}

/// The stairs piece on the square `place` lies on, on `level`, if the square holds one.
pub fn stairs_on(
	world: &dyn WorldView,
	place: (f64, f64),
	level: i32,
) -> Option<StairsTile> {
	let square =
		world.square(SquarePos::new(place.0.floor() as i32, place.1.floor() as i32, level))?;
	let tiles = world.tiles();
	square.objects().find_map(|object| tiles.walk_facts(object.sprite()).stairs)
}

#[cfg(test)]
mod tests {
	use pz_world::FlatWorld;
	use pz_world::fake::{FlatObject, flat_catalog_with_types};

	use super::*;

	/// A stairs climbing north in column 5 (bottom at y 8, middle 7, top 6) on level 0 over a floor, with a floor on level 1 from y 5 north
	/// and a hole above the stairs; a pit of squares at x 9 with floor only on level -2.
	fn stairwell() -> FlatWorld {
		let tiles = flat_catalog_with_types(&[
			("floor_0", None, &["solidfloor"], &[]),
			("stairs_b", Some("stairsBN"), &[], &[]),
			("stairs_m", Some("stairsMN"), &[], &[]),
			("stairs_t", Some("stairsTN"), &[], &[]),
		]);
		let mut world = FlatWorld::new(tiles);
		for y in 0..12 {
			for x in 0..12 {
				world = world.with_square((x, y, 0), &[FlatObject::plain("floor_0")]);
			}
		}
		for (y, name) in [(8, "stairs_b"), (7, "stairs_m"), (6, "stairs_t")] {
			world = world.with_square((5, y, 0), &[FlatObject::plain(name)]);
		}
		for y in 0..6 {
			world = world.with_square((5, y, 1), &[FlatObject::plain("floor_0")]);
		}
		world = world
			.with_square((9, 3, 0), &[])
			.with_square((9, 3, -2), &[FlatObject::plain("floor_0")]);
		world
	}

	#[test]
	fn the_floor_of_plain_ground_is_its_level_and_a_stairs_piece_is_its_surface() {
		let world = stairwell();
		assert_eq!(floor_under(&world, (2.5, 2.5), 0.0, 0.05), Some(0.0));
		let on_middle = floor_under(&world, (5.5, 7.5), 0.6, 0.05).expect("a surface");
		assert!((on_middle - (0.4333 + 0.3333 * 0.5)).abs() < 1e-3, "{on_middle}");
	}

	#[test]
	fn the_top_of_the_stairs_is_the_landing_one_level_up_and_a_surface_above_is_a_ceiling() {
		let world = stairwell();
		// Just past the top piece's high end, the floor of level 1 is within the tolerance above the climbing character.
		assert_eq!(floor_under(&world, (5.5, 5.8), 0.99, 0.05), Some(1.0));
		// The same place standing on the ground of level 0: the floor over its head is not reached.
		assert_eq!(floor_under(&world, (5.5, 5.8), 0.0, 0.05), Some(0.0));
	}

	#[test]
	fn a_character_over_the_hole_of_the_stairwell_finds_the_top_piece_below_it() {
		let world = stairwell();
		let surface = floor_under(&world, (5.5, 6.1), 1.0, 0.05).expect("the top piece");
		assert!(surface > 0.95 && surface <= 1.0, "{surface}");
	}

	#[test]
	fn a_pit_has_its_floor_two_levels_down_and_a_void_has_none() {
		let world = stairwell();
		assert_eq!(floor_under(&world, (9.5, 3.5), 0.0, 0.0), Some(-2.0));
		assert_eq!(floor_under(&world, (30.5, 30.5), 0.0, 0.0), None);
	}

	#[test]
	fn the_stairs_piece_on_a_square_is_found_on_its_own_level_only() {
		let world = stairwell();
		assert!(stairs_on(&world, (5.5, 7.5), 0).is_some());
		assert!(stairs_on(&world, (5.5, 7.5), 1).is_none());
		assert!(stairs_on(&world, (4.5, 7.5), 0).is_none());
	}

	/// PL-B6: a tile whose floor material is sand makes a sand square; grass, a street and a square with no tile do not.
	#[test]
	fn only_a_floor_tile_of_sand_is_sand() {
		use pz_world::fake::flat_catalog_with_values;
		let tiles = flat_catalog_with_values(&[
			("blends_natural_01_5", &[], &[("FloorMaterial", "Sand")]),
			("blends_natural_01_22", &[], &[("FloorMaterial", "Grass_Dark")]),
			("blends_street_01_85", &[], &[]),
		]);
		let world = FlatWorld::new(tiles)
			.with_square((1, 1, 0), &[FlatObject::plain("blends_natural_01_5")])
			.with_square((2, 1, 0), &[FlatObject::plain("blends_natural_01_22")])
			.with_square((3, 1, 0), &[FlatObject::plain("blends_street_01_85")]);
		assert!(floor_is_sand(&world, (1.5, 1.5), 0));
		assert!(!floor_is_sand(&world, (2.5, 1.5), 0));
		assert!(!floor_is_sand(&world, (3.5, 1.5), 0));
		assert!(!floor_is_sand(&world, (4.5, 1.5), 0));
	}
}
