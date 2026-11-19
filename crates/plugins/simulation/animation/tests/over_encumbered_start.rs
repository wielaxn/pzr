//! A start from standing while carrying more than the character can bear (items-containers W7, animation-state AS37): the entry from rest into the run has
//! no start clip then, so the run is under way at once and its speed is the loaded speed from the sixth update, with no climb to the unloaded run's
//! overshoot. The stock's rows are `ld2_st_sprint_d` of the turning audit (heavy-load level 2, the sprint key from standing: the run from the first update).
//! After a window climb the sprint key at level 2 never passes the loaded speed (the owner's report: moving faster as a sprint after climbing out of a window,
//! then slowing).

mod support;

use pz_actors::WindowClimb;
use pz_actors::placement::Position;
use pz_core::local_config::{oracle_install, repo_root};
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::ItemStore;
use pz_player::{PathFollowPlugin, PlayerSpeedSource};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
use pz_world::{ObjectKind, SquarePos, Terrain, WindowState, window_at};
use support::player_game::{Game, game_in_world};

const SIDE: i32 = 40;
const WINDOW_SQUARE: (i32, i32) = (10, 10);
/// The share of the carrying limit that is heavy-load level 2 (the levels step at 1, 1.25, 1.5 and 1.75 times the limit).
const LEVEL_2_SHARE: f32 = 1.27;
/// The steady run speed at heavy-load level 2, in tiles a second (the stock's 3.34 to 3.40).
const LEVEL_2_STEADY: (f64, f64) = (3.30, 3.45);
const STOCK_ROWS: &str = ".local/turnaudit/stock/C/ld2_st_sprint_d.jsonl";
/// The stock's speed at the first updates of the start differs from one run to the next by this much (its position is rounded and its frames are real time).
const STOCK_TOLERANCE: f64 = 0.15;
/// The updates of the start compared with the stock's rows: after the sixth it holds the steady speed and a single spike (4.48 at the seventh of one run) is
/// the stock's frame jitter.
const COMPARED_UPDATES: usize = 7;
const WATCHED_UPDATES: usize = 90;

fn world() -> FlatWorld {
	let catalog = flat_catalog_with_values(&[
		("floor_0", &["solidfloor"], &[]),
		("win_w_0", &["WindowW", "collideW"], &[("OpenTileOffset", "2")]),
		("wall_w_0", &["collideW", "cutW"], &[]),
	]);
	let mut world = FlatWorld::new(catalog);
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if (x, y) == WINDOW_SQUARE {
				objects.push(FlatObject::of_kind("win_w_0", ObjectKind::Window));
			} else if x == WINDOW_SQUARE.0 {
				objects.push(FlatObject::plain("wall_w_0"));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world.with_rooms(&[("bedroom", 0, vec![[4, 4, 10, 14]])])
}

fn game_at(
	x: f64,
	y: f64,
) -> Option<Game> {
	oracle_install().ok()?;
	let game = game_in_world(PlayerSpeedSource::ClipTravel, 0.0, world(), |app| {
		app.add_plugin(PathFollowPlugin);
	})?;
	{
		let mut position = game.runner.world.get::<&mut Position>(game.player).expect("a position");
		position.x = x;
		position.y = y;
	}
	Some(game)
}

/// Gives the character axes (and pencils for the rest) until it carries `share` times what it can bear.
fn load_to(
	game: &mut Game,
	share: f32,
) {
	game.tick();
	let install = oracle_install().expect("an install");
	let scripts = ItemEnvironment::load_install(&install).expect("the item scripts");
	let inventory =
		game.runner.world.get::<&pz_actors::Inventory>(game.player).expect("inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("items");
	for _ in 0..400 {
		let want = share * items.max_weight(inventory);
		let carried = items.carried_weight(inventory);
		if carried >= want {
			break;
		}
		let kind = if carried + 3.0 <= want { "Base.Axe" } else { "Base.Pencil" };
		let item = scripts.make_item(&mut items, kind).expect("an item");
		items.add_item(inventory, item);
	}
}

fn open_the_window(game: &mut Game) {
	let found = {
		let terrain = game.runner.resources.read::<Terrain>().expect("the terrain");
		let view = terrain.view();
		window_at(&*view, SquarePos::new(WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0), 1).expect("the window")
	};
	let state = WindowState {
		open: true,
		..WindowState::default()
	};
	let mut commands = pz_world::edit::WorldCommands::new();
	commands.record(pz_world::set_window_state_edit(&found, state));
	let mut terrain = game.runner.resources.write::<Terrain>().expect("the terrain");
	terrain.apply(&mut commands, &mut game.runner.world);
}

/// What each update of a start with the sprint key held did: the speed in tiles a second, the state the machine was in, the weight of the run node.
struct Update {
	speed: f64,
	state: String,
}

/// The sprint key held for `updates` updates with the character standing at the start.
fn start_with_the_sprint_key(
	game: &mut Game,
	updates: usize,
) -> Vec<Update> {
	game.keys("E", false, true);
	let mut last = game.place();
	(0..updates)
		.map(|_| {
			game.tick();
			let now = game.place();
			let speed = (now.0 - last.0).hypot(now.1 - last.1) * 60.0;
			last = now;
			Update {
				speed,
				state: game.state(),
			}
		})
		.collect()
}

fn started_loaded(share: f32) -> Option<Game> {
	let mut game = game_at(20.5, 10.5)?;
	if share > 0.0 {
		load_to(&mut game, share);
	}
	for _ in 0..60 {
		game.tick();
	}
	Some(game)
}

fn stock_start() -> Vec<f64> {
	let Ok(text) = std::fs::read_to_string(repo_root().join(STOCK_ROWS)) else {
		return Vec::new();
	};
	text.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["kind"] == "update")
		.filter_map(|row| row["speed"].as_f64())
		.collect()
}

#[test]
fn the_variable_is_set_while_the_character_carries_more_than_it_can_bear() {
	let (Some(mut light), Some(mut heavy)) = (started_loaded(0.0), started_loaded(LEVEL_2_SHARE)) else {
		return;
	};
	for _ in 0..5 {
		light.tick();
		heavy.tick();
	}
	assert!(!light.flag("isOverEncumbered"));
	assert!(heavy.flag("isOverEncumbered"));
}

// ledger: sim.player.loco.speed.overencumbered.001
#[test]
fn a_sprint_key_start_at_heavy_load_level_2_runs_at_the_loaded_speed_from_the_sixth_update() {
	let Some(mut game) = started_loaded(LEVEL_2_SHARE) else {
		return;
	};
	let updates = start_with_the_sprint_key(&mut game, WATCHED_UPDATES);
	let speeds: Vec<f64> = updates.iter().map(|update| update.speed).collect();
	eprintln!("ours   {:?}", &speeds[..COMPARED_UPDATES]);
	assert!(updates.iter().all(|update| update.state != "sprint"), "the character never sprints at level 2");
	assert!(speeds[5] > 3.0, "the sixth update is at the loaded speed: {:.2}", speeds[5]);
	for (update, speed) in speeds.iter().enumerate().skip(6) {
		assert!(
			(LEVEL_2_STEADY.0..=LEVEL_2_STEADY.1).contains(speed),
			"update {update}: {speed:.2} tiles a second is not the steady {LEVEL_2_STEADY:?}"
		);
	}
	let stock = stock_start();
	if stock.is_empty() {
		eprintln!("no stock rows under {STOCK_ROWS}: the per-update comparison is skipped");
		return;
	}
	eprintln!("stock  {:?}", &stock[..COMPARED_UPDATES]);
	for update in 0..COMPARED_UPDATES - 1 {
		assert!(
			(speeds[update] - stock[update]).abs() <= STOCK_TOLERANCE,
			"update {update}: ours {:.3}, the stock's {:.3}",
			speeds[update],
			stock[update]
		);
	}
}

// ledger: sim.player.loco.speed.overencumbered.001
#[test]
fn a_sprint_key_start_after_climbing_out_of_a_window_at_heavy_load_level_2_never_passes_the_loaded_speed() {
	let Some(mut climber) = game_at(9.6, 10.5) else {
		return;
	};
	open_the_window(&mut climber);
	load_to(&mut climber, LEVEL_2_SHARE);
	for _ in 0..60 {
		climber.tick();
	}
	climber
		.runner
		.world
		.insert_one(climber.player, WindowClimb::new([WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0], 1, false))
		.expect("the player");
	let mut climbing = false;
	for _ in 0..400 {
		climber.tick();
		if climber.state() == "climbwindow" {
			climbing = true;
		} else if climbing {
			break;
		}
	}
	assert!(climbing, "the climb began");
	let after = start_with_the_sprint_key(&mut climber, WATCHED_UPDATES);
	assert!(after.iter().all(|update| update.state != "sprint"), "no sprint after the climb at level 2");
	let speeds: Vec<f64> = after.iter().map(|update| update.speed).collect();
	eprintln!("after the climb {:?}", &speeds[..24]);
	for (update, speed) in speeds.iter().enumerate() {
		assert!(*speed <= LEVEL_2_STEADY.1, "update {update} after the climb: {speed:.2} tiles a second is over the loaded speed");
	}
	let first_steady = speeds.iter().position(|speed| (LEVEL_2_STEADY.0..=LEVEL_2_STEADY.1).contains(speed)).expect("it reached the steady speed");
	assert!(first_steady <= 20, "the loaded speed is reached {first_steady} updates after the climb");
	assert!(speeds[first_steady..].iter().all(|speed| (LEVEL_2_STEADY.0..=LEVEL_2_STEADY.1).contains(speed)), "the speed stays steady");
}
