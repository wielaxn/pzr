//! A sprint key held at heavy-load level 2 runs and never sprints (player-locomotion PL-G4a; stock `ld2_st_sprint_*` of the turning audit: `defaultRun` from the first
//! moving update, 3.34 to 3.40 tiles a second, 200 updates from standing on flat ground). Level 1 and level 4 agree with a rule that reads either variable.

mod support;

use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::ItemStore;
use pz_player::PlayerSpeedSource;
use support::player_game::{Game, game_with_plugins};

/// The share of the carrying limit each heavy-load level asks for (the levels step at 1, 1.25, 1.5 and 1.75 times the limit).
const LOAD_SHARE: [f32; 5] = [0.0, 1.02, 1.27, 1.52, 1.77];
const SPRINT_STEADY_LEVEL_2: (f64, f64) = (3.30, 3.45);
const SPRINT_STEADY_LEVEL_1: (f64, f64) = (4.70, 4.90);

fn load_to(
	game: &mut Game,
	level: usize,
) {
	game.tick();
	let install = oracle_install().expect("an install");
	let scripts = ItemEnvironment::load_install(&install).expect("the item scripts");
	let inventory =
		game.runner.world.get::<&pz_actors::Inventory>(game.player).expect("inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("items");
	for _ in 0..400 {
		let want = LOAD_SHARE[level] * items.max_weight(inventory);
		let carried = items.carried_weight(inventory);
		if carried >= want {
			break;
		}
		let kind = if carried + 3.0 <= want { "Base.Axe" } else { "Base.Pencil" };
		let item = scripts.make_item(&mut items, kind).expect("an item");
		items.add_item(inventory, item);
	}
}

/// The speed over the last second of 200 updates with the sprint key held, and the gaits seen.
fn sprint_speed_at(level: usize) -> Option<(f64, bool)> {
	if oracle_install().is_err() {
		return None;
	}
	let mut game = game_with_plugins(PlayerSpeedSource::ClipTravel, 0.0, None, |_| {})?;
	load_to(&mut game, level);
	for _ in 0..60 {
		game.tick();
	}
	game.hold(false, true);
	let mut sprinted = false;
	for _ in 0..140 {
		game.tick();
		sprinted |= game.state().eq_ignore_ascii_case("sprint");
	}
	let speed = game.speed_after(1);
	Some((speed, sprinted))
}

#[test]
fn a_sprint_at_heavy_load_level_2_runs_at_the_runs_speed() {
	let Some((speed, sprinted)) = sprint_speed_at(2) else {
		return;
	};
	assert!(!sprinted, "the stock never sprints at level 2");
	assert!((SPRINT_STEADY_LEVEL_2.0..=SPRINT_STEADY_LEVEL_2.1).contains(&speed), "{speed:.3} tiles a second");
}

#[test]
fn a_sprint_at_heavy_load_level_1_still_sprints() {
	let Some((speed, sprinted)) = sprint_speed_at(1) else {
		return;
	};
	assert!(sprinted);
	assert!((SPRINT_STEADY_LEVEL_1.0..=SPRINT_STEADY_LEVEL_1.1).contains(&speed), "{speed:.3} tiles a second");
}
