//! A tick runs every stage once, in the declared order, and the app counts its ticks.

use pz_entities::{App, Plugin, PluginCtx, ResMut};
use pz_stages::{STAGE_COUNT, SimStage};

#[derive(Default)]
struct StageLog(Vec<SimStage>);

/// Declares one system per stage that writes the stage's name in the log, and the plugin that adds them all.
macro_rules! recorders {
	($($system:ident => $stage:ident),* $(,)?) => {
		$(fn $system(mut log: ResMut<StageLog>) {
			log.0.push(SimStage::$stage);
		})*

		struct Recorders;

		impl Plugin for Recorders {
			fn build(&self, ctx: &mut PluginCtx<'_>) {
				ctx.resources.insert(StageLog::default());
				$(ctx.add_system(SimStage::$stage, $system);)*
			}
		}
	};
}

recorders! {
	in_clock => Clock,
	in_climate => Climate,
	in_world => World,
	in_light => Light,
	in_nav => Nav,
	in_items => Items,
	in_characters => Characters,
	in_movement => Movement,
	in_zombies => Zombies,
	in_animals => Animals,
	in_vehicles => Vehicles,
	in_animation => Animation,
	in_vision => Vision,
	in_audio => Audio,
	in_net => Net,
}

#[test]
fn a_tick_runs_every_stage_once_in_the_declared_order() {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(Recorders);
	let mut runner = app.finish().expect("the plugin plans");
	runner.tick();
	let log = runner.resources.read::<StageLog>().expect("log");
	assert_eq!(log.0, SimStage::ALL.to_vec());
	assert_eq!(SimStage::ALL.len(), STAGE_COUNT);
}

#[test]
fn stepping_counts_ticks() {
	let mut app = App::new(&SimStage::ALL);
	app.add_plugin(Recorders);
	let mut runner = app.finish().expect("the plugin plans");
	assert_eq!(runner.ticks(), 0);
	for _ in 0..3 {
		runner.tick();
	}
	assert_eq!(runner.ticks(), 3);
	let log = runner.resources.read::<StageLog>().expect("log");
	assert_eq!(log.0.len(), 3 * STAGE_COUNT);
}
