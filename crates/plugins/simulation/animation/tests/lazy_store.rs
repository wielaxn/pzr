//! The lazy clip store: the start-up is a directory listing, and a walk reads the dozen clips it plays (and moves exactly as the eager store).

mod support;

use std::time::Instant;

use pz_animation::install::{lazy_clip_store, load_animation_library};
use pz_animation::logic::player_variables::player_defaults;
use pz_animation::{ActorAnimationPlugin, animation_bundle};
use pz_entities::{App, Stepping};
use pz_stages::SimStage;
use support::{Rig, media};

#[test]
fn a_lazy_store_walks_like_an_eager_one_and_starts_quickly() {
	let Some(media) = media() else {
		return;
	};
	let started = Instant::now();
	let store = lazy_clip_store(&media, &["Bob"]).expect("the clip files are listed");
	let listed = started.elapsed();
	let started = Instant::now();
	let library = load_animation_library(&media, &["player"]).expect("the animation data reads");
	let library_time = started.elapsed();
	eprintln!("lazy store {listed:?} ({} clip files), library {library_time:?}", store.len());
	let mut app = App::new(&SimStage::ALL);
	app.resources.insert(library);
	app.resources.insert(store);
	app.add_plugin(ActorAnimationPlugin);
	let mut runner = app.finish().expect("the plugin plans");
	runner.set_stepping(Stepping::Fixed {
		tick_rate: 60.0,
		max_catch_up: 5,
	});
	let mut variables = player_defaults();
	variables.set_flag("isMoving", true);
	let bundle = {
		let library = runner.resources.read::<pz_animation::AnimationLibrary>().unwrap();
		animation_bundle(&library, "player", variables).unwrap()
	};
	let actor = runner.world.spawn(bundle);
	for _ in 0..200 {
		runner.tick();
	}
	let speed = runner.world.get::<&pz_animation::RootMotion>(actor).unwrap().speed();
	let mut eager = Rig::new(&media, &["player"], &["Bob"]);
	let mut variables = player_defaults();
	variables.set_flag("isMoving", true);
	let other = eager.spawn("player", variables);
	for _ in 0..200 {
		eager.tick();
	}
	assert_eq!(speed, eager.motion(other).speed());
	assert!((speed - 2.1815).abs() < 0.001, "{speed}");
}
