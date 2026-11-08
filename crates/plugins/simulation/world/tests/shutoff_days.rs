//! The startup draw of the shutoff days reaches the app as a resource (spec `data/sandbox-options.md` D5, `sim/electricity-generators.md` E1).

use pz_entities::App;
use pz_stages::SimStage;
use pz_world::fake::{FlatWorld, flat_catalog};
use pz_world::{ShutoffDays, ShutoffModes, Terrain, WorldPlugin, WorldSeed};

const MODES: ShutoffModes = ShutoffModes {
	water: 3,
	electricity: 5,
	alarm_decay: 2,
};

fn terrain() -> Terrain {
	Terrain::new(FlatWorld::new(flat_catalog(&[("floor", &["solidfloor"], &[])])))
}

fn runner_with(plugin: WorldPlugin) -> pz_entities::Runner {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(plugin);
	app.finish().expect("the world plugin plans")
}

#[test]
fn the_days_drawn_at_startup_are_a_resource_of_the_app() {
	let seed = WorldSeed::new("grid");
	let runner =
		runner_with(WorldPlugin::with_terrain(terrain()).drawing_shutoff_days(MODES, &seed));
	let days = *runner.resources.read::<ShutoffDays>().expect("the days were drawn");
	assert_eq!(days, ShutoffDays::draw(MODES, &seed));
	assert!((14..=359).contains(&days.electricity));
}

#[test]
fn a_world_made_without_the_draw_has_no_days() {
	let runner = runner_with(WorldPlugin::with_terrain(terrain()));
	assert!(runner.resources.read::<ShutoffDays>().is_none());
}

#[test]
fn a_host_that_set_the_days_itself_keeps_them() {
	let mut app = App::new(&SimStage::ALL);
	let fixed = ShutoffDays {
		water: 1,
		electricity: 2,
		alarm_decay: 3,
	};
	app.resources.insert(fixed);
	app.add_plugin(
		WorldPlugin::with_terrain(terrain()).drawing_shutoff_days(MODES, &WorldSeed::default()),
	);
	let runner = app.finish().expect("plans");
	assert_eq!(*runner.resources.read::<ShutoffDays>().expect("days"), fixed);
}
