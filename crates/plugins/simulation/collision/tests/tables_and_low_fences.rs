//! Whether a table, a counter or a desk can be walked into where a low fence or a window sits beside it (spec `sim/object-collision.md` OB2 and OB16): the
//! squares of the stock's measured walks `tbl_*` (50 walks, run `tbl-20261117T075818Z-0e078c`, ours equal in 50 of 50). A table is a `solidtrans` square that
//! a character enters only when a low fence or a window lies on, south of or east of the square, and the low fence of a square does not count on an edge
//! where a wall also stands. The real-map test is skipped with a message without the install.

use pz_collision::{CollisionView, TerrainCollision};
use pz_core::local_config::{oracle_install, repo_root};
use pz_world::{ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};

/// The squares the stock refused to walk into, with a low fence or low wall piece south or east of them that shares its edge with a wall (a rail in front of a
/// service counter wall, a low house wall under a motel window) or, for the chair, on its own square beside a wall.
const REFUSED: [(i32, i32, &str); 5] = [
	(11663, 8284, "a long metal table with a service-counter wall and its rail piece on its south neighbour"),
	(11667, 8286, "a counter with a wall and a rail piece on the west edge of its south neighbour"),
	(10653, 9832, "a trailer table with a low house wall and a wall piece on the west edge of its east neighbour"),
	(10644, 9833, "a low table with a low house wall and a wall piece on the north edge of its south neighbour"),
	(10867, 10034, "a waiting-room chair that is itself hoppable on its north edge, with a wall piece on that edge"),
];

/// The squares the stock entered: a rail, a low wall or a window sits alone on the edge.
const ENTERED: [(i32, i32, &str); 6] = [
	(10627, 9510, "a counter with a rail piece alone on the north edge of its south neighbour"),
	(10619, 9310, "a table with a rail piece alone on the west edge of its east neighbour"),
	(10707, 10246, "a crafted table with a wooden wall frame alone south of it"),
	(10983, 9681, "a round table with a rail piece alone on its south neighbour"),
	(10699, 9424, "a table with a window on the west edge of its east neighbour"),
	(10693, 9386, "a counter with a window on the north edge of its south neighbour"),
];

/// A table with nothing beside it.
const PLAIN: (i32, i32) = (10695, 9385);

fn real_terrain() -> Option<Terrain> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut map = WorldBuilder::build(WorldRecipe::new(&install, setup)).ok()?;
	for (x, y, _) in REFUSED.iter().chain(ENTERED.iter()) {
		map.ensure_area(SquareArea::around(*x, *y, 3));
	}
	map.ensure_area(SquareArea::around(PLAIN.0, PLAIN.1, 3));
	Some(Terrain::new(map))
}

#[test]
fn the_tables_the_stock_refused_are_refused_and_the_ones_it_entered_are_entered() {
	let Some(terrain) = real_terrain() else {
		eprintln!("skipped: no install");
		return;
	};
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	for (x, y, what) in REFUSED {
		assert!(view.square_blocked((x, y)), "({x}, {y}) must refuse a walk: {what}");
	}
	for (x, y, what) in ENTERED {
		assert!(!view.square_blocked((x, y)), "({x}, {y}) must be entered: {what}");
	}
	assert!(view.square_blocked(PLAIN), "a plain table refuses a walk");
}
