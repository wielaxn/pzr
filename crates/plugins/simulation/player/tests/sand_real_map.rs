//! The sand squares of the stock's captures on the real map (PL-B6): every square where the stock read the walk variable 0.05 under the
//! fresh value has a floor tile of sand, and the squares next to them, which read no deficit, do not. Skipped without the install.

use pz_collision::floor_is_sand;
use pz_core::WorldSeed;
use pz_core::local_config::{oracle_install, repo_root};
use pz_world::{BasementSource, ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};

const SEED: &str = "pzr";
/// How far round each square the map is made.
const AREA_RADIUS: i32 = 2;

/// The squares the stock's variable read under the fresh value by 0.05 (by 0.15 on the wounded character of PL-B7), found by the square the place
/// was on one update before: the squares of PL-B6's table, less the first square of each run (the table lists the square of the update the
/// variable first changed in, one update after the place entered it).
const SAND: [(i32, i32); 18] = [
	(10961, 9639), (10961, 9640), // objcol_barrel_1_walk
	(10971, 9654), (10971, 9655), // objcol_barrel_3_walk
	(10719, 9465), (10720, 9465), (10721, 9465), // objcol_bench_oak_3_walk
	(10663, 9434), (10664, 9434), (10665, 9434), (10665, 9433), // objcol_sign_streetname_1_walk and _2_walk
	(10985, 9681), (10986, 9681), // furn_lightroundtabl_nocont_TL_1_walk
	(10983, 9733), (10984, 9733), // furn2_inc_recreational_sports_43_1_walk
	(10718, 9384), (10719, 9384), (10720, 9384), // objcol_bush_berry_2_walk, the wounded character
];

/// Squares the same captures walked with no deficit: grass, dirt, a street, an indoor floor.
const NOT_SAND: [(i32, i32); 7] = [
	(10961, 9638), (10722, 9465), (10666, 9434), (10662, 9434), (10984, 9681), (10982, 9733), (10981, 9733),
];

fn real_terrain() -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut recipe = WorldRecipe::new(install, setup);
	recipe.seed = WorldSeed::new(SEED);
	recipe.basements = BasementSource::FromSeed;
	let mut map = WorldBuilder::build(recipe).ok()?;
	for (x, y) in SAND.iter().chain(NOT_SAND.iter()) {
		map.ensure_area(SquareArea::around(*x, *y, AREA_RADIUS));
	}
	Some(Terrain::new(map))
}

#[test]
fn the_squares_where_the_stock_read_a_deficit_are_sand_and_their_neighbours_are_not() {
	let Some(terrain) = real_terrain() else {
		println!("skipped: no install");
		return;
	};
	let world = terrain.view();
	let place = |(x, y): (i32, i32)| (f64::from(x) + 0.5, f64::from(y) + 0.5);
	for square in SAND {
		assert!(floor_is_sand(&*world, place(square), 0), "{square:?} should be sand");
	}
	for square in NOT_SAND {
		assert!(!floor_is_sand(&*world, place(square), 0), "{square:?} should not be sand");
	}
}
