//! The curtains a golden run found drawn shut are drawn shut in the world, shut for the light as well, and shown as the map has them when the next
//! picture asks for none (`spec/render/lighting.md` Li19, Li20; harness option `--stock-curtains` of the offscreen example). Needs the install:
//! skipped, with a note, when the machine has none.

use pz_core::local_config::{oracle_install, repo_root};
use pz_light::EdgeLight;
use pz_render_shared::world::{
	ErosionSetup, RenderTables, RenderWorld, SquareArea, WorldLoad, WorldSeed, draw_curtains_shut,
	open_world,
};

/// The curtain of the garage's window in the attached garage of the stock's scene `r_gar_a_n_d1`: the map draws it open, the stock's world had it shut.
const CURTAIN_SQUARE: (i32, i32, i32) = (10716, 9549, 0);
const SHUT_PICTURE: &str = "fixtures_windows_curtains_02_25";
const OPEN_PICTURE: &str = "fixtures_windows_curtains_02_29";

fn edge_east_of_the_curtain(world: &pz_world::WorldMap, tables: &RenderTables) -> Option<EdgeLight> {
	let render_world = RenderWorld::new(world, tables);
	let (x, y, z) = CURTAIN_SQUARE;
	let facts = render_world.chunk_light_facts((x.div_euclid(8), y.div_euclid(8)), z);
	Some(facts.east(x.rem_euclid(8), y.rem_euclid(8)))
}

#[test]
fn a_curtain_drawn_shut_stops_the_light_and_is_shown_open_again_when_not_asked_for() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let mut world =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
			.expect("the world opens");
	world.ensure_area(SquareArea::new((10700, 9540), (10730, 9565)));
	let tables = RenderTables::open(&install);
	assert_eq!(edge_east_of_the_curtain(&world, &tables), Some(EdgeLight::Passes), "the map draws it open");

	let mut changed = Vec::new();
	let shut = [(CURTAIN_SQUARE, SHUT_PICTURE.to_owned())];
	assert_eq!(draw_curtains_shut(&mut world, &shut, &mut changed), 1);
	assert_eq!(
		edge_east_of_the_curtain(&world, &tables),
		Some(EdgeLight::ThroughShutCurtain),
		"shut for sight and light"
	);
	assert_eq!(changed, vec![(CURTAIN_SQUARE, OPEN_PICTURE.to_owned())]);
	assert_eq!(draw_curtains_shut(&mut world, &shut, &mut changed), 1, "asked again: the same one");

	assert_eq!(draw_curtains_shut(&mut world, &[], &mut changed), 0);
	assert_eq!(edge_east_of_the_curtain(&world, &tables), Some(EdgeLight::Passes), "as the map has it");
}
