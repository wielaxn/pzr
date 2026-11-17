//! What stops a walk or a sprint at a tall fence (spec `sim/player-collision.md` PK8): a tall wooden fence carries the wall flags and counts as a wall, a tall metal (chain
//! link) fence carries the see-through wall flags and does not (the stock's sprint into one: `ob_tallmetal_sprint_*` of the turning audit, 4 of 4 stayed on their feet; into a
//! tall wooden fence the character is thrown down). Both stop the walk. The real-map test is skipped with a message without the install.

use pz_collision::{Blocker, CollisionView, TerrainCollision};
use pz_core::local_config::{oracle_install, repo_root};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};

fn flat_fences() -> FlatWorld {
	let catalog = flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("tall_wood_n_0", &["collideN", "cutN", "TallHoppableN", "WallN"], &[]),
		("tall_metal_n_0", &["collideN", "cutN", "TallHoppableN", "transparentN", "WallNTrans"], &[]),
		("low_wood_n_0", &["collideN", "cutN", "HoppableN", "transparentN", "WallNTrans"], &[]),
	]);
	FlatWorld::new(catalog)
		.with_square((0, 0, 0), &[FlatObject::plain("floor_0")])
		.with_square((1, 0, 0), &[FlatObject::plain("floor_0")])
		.with_square((2, 0, 0), &[FlatObject::plain("floor_0")])
		.with_square((0, 1, 0), &[FlatObject::plain("floor_0"), FlatObject::plain("tall_wood_n_0")])
		.with_square((1, 1, 0), &[FlatObject::plain("floor_0"), FlatObject::plain("tall_metal_n_0")])
		.with_square((2, 1, 0), &[FlatObject::plain("floor_0"), FlatObject::plain("low_wood_n_0")])
}

#[test]
fn a_tall_wooden_fence_is_a_wall_a_tall_metal_one_is_not_and_a_low_one_is_vaulted() {
	let world = flat_fences();
	let view = TerrainCollision::new(&world, 0);
	assert_eq!(view.edge_blocker((0, 1), (0, 0)), Some(Blocker::Wall));
	assert_eq!(view.edge_blocker((1, 1), (1, 0)), Some(Blocker::TallFence));
	assert_eq!(view.edge_blocker((2, 1), (2, 0)), Some(Blocker::LowFence));
	assert_eq!(view.edge_blocker((1, 0), (1, 1)), Some(Blocker::TallFence), "the same from the other side");
}

#[test]
fn the_start_maps_tall_metal_and_tall_wooden_fences_are_told_apart() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let Ok(mut map) = WorldBuilder::build(WorldRecipe::new(&install, setup)) else {
		return;
	};
	// the targets of the object-collision scenarios: the north edge of a tall metal piece at (10728, 9405) and of a tall wooden piece at (10705, 9390)
	map.ensure_area(SquareArea::around(10716, 9398, 20));
	let terrain = Terrain::new(map);
	let world = terrain.view();
	let view = TerrainCollision::new(&*world, 0);
	assert_eq!(view.edge_blocker((10728, 9405), (10728, 9404)), Some(Blocker::TallFence));
	assert_eq!(view.edge_blocker((10705, 9390), (10705, 9389)), Some(Blocker::Wall));
}
