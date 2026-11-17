//! The climb through a window on the install's data against the stock's per-update rows (player-traversal TV10 to TV12, world-interaction WI16): the
//! window of the stock's capture, on the west edge of a square, climbed from the room and from outdoors, from standing at the sill and from a walk.
//! The stock's rows are read from `.local/golden` at run time; the tests skip when there is none.

mod support;

use pz_actors::WindowClimb;
use pz_actors::placement::Position;
use pz_actors::{PathGoal, PathProgress};
use pz_core::local_config::repo_root;
use pz_entities::{Commands, Plugin, PluginCtx, ResMut};
use pz_player::types::WindowContext;
use pz_player::{ContextRequest, ContextRequests, PathFollowPlugin, PlayerKeys, PlayerSpeedSource};
use pz_stages::SimStage;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
use pz_world::{ObjectKind, SquarePos, Terrain, WindowState, window_at};
use support::player_game::{Game, game_in_world};

const SIDE: i32 = 40;
/// The window's square in our world: the window is on its west edge. The stock's window is on the west edge of (10725, 10266); a stock position becomes
/// ours by subtracting the edge and the middle line of the window's square.
const WINDOW_SQUARE: (i32, i32) = (10, 10);
const STOCK_EDGE: f64 = 10725.0;
const STOCK_MIDDLE: f64 = 10266.5;

/// The world with a wall along the whole west edge of column 10 but for the window's square: the only way through is the window.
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

/// One row of the stock's recorder: where the player was and in which state.
#[derive(Debug, Clone)]
struct StockRow {
	x: f64,
	y: f64,
	state: String,
}

/// The rows of the trial `tag` of the stock's run that holds it, or none when there is no such run.
fn stock_rows(
	folder: &str,
	tag: &str,
) -> Vec<StockRow> {
	let root = repo_root().join(folder);
	let Ok(entries) = std::fs::read_dir(&root) else {
		return Vec::new();
	};
	for run in entries.filter_map(Result::ok).map(|entry| entry.path()) {
		let Ok(text) = std::fs::read_to_string(run.join("mod_output.jsonl")) else {
			continue;
		};
		if !text.contains(&format!("\"tag\": \"{tag}\"")) {
			continue;
		}
		return text
			.lines()
			.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
			.filter(|row| row["kind"] == "row" && row["tag"] == tag)
			.filter_map(|row| {
				let player = &row["p"];
				Some(StockRow {
					x: player["x"].as_f64()?,
					y: player["y"].as_f64()?,
					state: player["st"].as_str()?.to_owned(),
				})
			})
			.collect();
	}
	Vec::new()
}

fn is_climbing(row: &StockRow) -> bool {
	row.state == "ClimbThroughWindowState"
}

/// The update at which the stock entered the climb state, and the one at which it left it.
fn stock_span(rows: &[StockRow]) -> Option<(usize, usize)> {
	let begin = rows.iter().position(is_climbing)?;
	let end = begin + rows[begin..].iter().position(|row| !is_climbing(row))?;
	Some((begin, end))
}

fn ours_of(row: &StockRow) -> (f64, f64) {
	(
		f64::from(WINDOW_SQUARE.0) + (row.x - STOCK_EDGE),
		f64::from(WINDOW_SQUARE.1) + 0.5 + (row.y - STOCK_MIDDLE),
	)
}

/// The host's answer to the interact key at an open window (the Lua's `climbThroughWindow` call): the player is told to climb through it.
fn host_answers(
	mut requests: ResMut<ContextRequests>,
	mut commands: Commands,
) {
	for request in requests.0.drain(..) {
		if let ContextRequest::Window {
			player,
			context: WindowContext::ClimbThrough,
			square,
			index,
		} = request
		{
			commands
				.insert_one(player, WindowClimb::new([square.x, square.y, square.z], index, false));
		}
	}
}

struct Host;

impl Plugin for Host {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Animation, host_answers);
	}
}

struct Climb {
	game: Game,
}

impl Climb {
	fn new(
		start: (f64, f64),
		facing: f64,
	) -> Option<Climb> {
		let game = game_in_world(PlayerSpeedSource::ClipTravel, facing, world(), |app| {
			app.add_plugin(PathFollowPlugin);
			app.add_plugin(Host);
		})?;
		let mut climb = Climb {
			game,
		};
		climb.open_window();
		{
			let mut position = climb
				.game
				.runner
				.world
				.get::<&mut Position>(climb.game.player)
				.expect("a position");
			position.x = start.0;
			position.y = start.1;
		}
		for _ in 0..30 {
			climb.game.tick();
		}
		Some(climb)
	}

	fn open_window(&mut self) {
		let found = {
			let terrain = self.game.runner.resources.read::<Terrain>().expect("the terrain");
			let view = terrain.view();
			window_at(&*view, SquarePos::new(WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0), 1)
				.expect("the window")
		};
		let state = WindowState {
			open: true,
			..WindowState::default()
		};
		let mut commands = pz_world::edit::WorldCommands::new();
		commands.record(pz_world::set_window_state_edit(&found, state));
		let mut terrain = self.game.runner.resources.write::<Terrain>().expect("the terrain");
		terrain.apply(&mut commands, &mut self.game.runner.world);
	}

	fn tell_to_climb(&mut self) {
		let climb = WindowClimb::new([WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0], 1, false);
		self.game.runner.world.insert_one(self.game.player, climb).expect("the player");
	}

	/// Ticks until the climb state is entered and then until it is left (at most `limit`); the places of the updates from the first one in the state.
	fn path(
		&mut self,
		limit: usize,
	) -> Vec<((f64, f64), String)> {
		let mut path = Vec::new();
		let mut entered = false;
		for _ in 0..limit {
			self.game.tick();
			let state = self.game.state();
			entered |= state == "climbwindow";
			if entered {
				path.push((self.game.place(), state.clone()));
				if state != "climbwindow" {
					break;
				}
			}
		}
		path
	}
}

/// One stock trial: ours starts where the stock entered the state, is told to climb, and is compared update by update from there.
fn compare(
	folder: &str,
	tag: &str,
	facing: f64,
) {
	let rows = stock_rows(folder, tag);
	let Some((begin, end)) = stock_span(&rows) else {
		eprintln!("skipped: no stock rows for {tag} under {folder}");
		return;
	};
	let start = ours_of(&rows[begin]);
	let Some(mut climb) = Climb::new(start, facing) else {
		return;
	};
	climb.tell_to_climb();
	let path = climb.path(300);
	let ours_updates = path.len();
	let stock_updates = end - begin + 1;
	let mut worst = (0.0_f64, 0);
	for (k, (place, _)) in path.iter().enumerate().take(stock_updates) {
		let stock = ours_of(&rows[begin + k]);
		let apart = (place.0 - stock.0).hypot(place.1 - stock.1);
		if apart > worst.0 {
			worst = (apart, k);
		}
	}
	eprintln!(
		"{tag}: stock {stock_updates} updates in the state, ours {ours_updates}; worst apart {:.4} at update {}; ours ends at {:?}, stock at {:?}",
		worst.0,
		worst.1,
		path.last().map(|(place, _)| *place),
		ours_of(&rows[end])
	);
	assert!(
		ours_updates.abs_diff(stock_updates) <= 2,
		"{tag}: the climb lasted {ours_updates} updates against the stock's {stock_updates}"
	);
	assert!(
		worst.0 <= 0.02,
		"{tag}: ours is {:.4} tile from the stock at update {}",
		worst.0,
		worst.1
	);
}

const INTERACT_RUN: &str = ".local/golden/world_interaction";
const TRAVERSAL_RUNS_SILL: &str = ".local/golden/traversal";

#[test]
fn from_the_room_at_the_sill_the_climb_matches_the_stock() {
	compare(INTERACT_RUN, "win_open_room_e45", 0.0);
}

#[test]
fn from_outdoors_at_the_sill_the_climb_matches_the_stock() {
	compare(INTERACT_RUN, "win_open_outdoor_e45", std::f64::consts::PI);
}

const TRAVERSAL_RUNS: &str = TRAVERSAL_RUNS_SILL;

/// The climbs of the window capture `winclimb`, from a stand at the sill and after the menu's walk to the window: the same path whatever the glass.
#[test]
fn the_climbs_of_the_second_capture_match_the_stock_in_each_state_of_the_window() {
	for (tag, facing) in [
		("win_sill_open_in", 0.0),
		("win_sill_open_out", std::f64::consts::PI),
		("win_smashed_in_e45", 0.0),
		("win_smashed_out_e45", std::f64::consts::PI),
		("win_glassout_in_e45", 0.0),
		("win_glassout_out_e45", std::f64::consts::PI),
		("win_curtain_in_e45", 0.0),
		("win_menu_open_in_far", 0.0),
		("win_menu_open_out_far", std::f64::consts::PI),
		("win_walkto_open_in", 0.0),
		("win_walkto_open_out", std::f64::consts::PI),
	] {
		compare(TRAVERSAL_RUNS_SILL, tag, facing);
	}
}

/// One stock trial of a walk at the open window with E held: ours starts where the stock's player stood, holds the same keys, and the climb it makes is
/// compared with the stock's: how many updates after the walk began the climb began (within 2), how long it lasted (within 2), where it began (within 0.15
/// tile: the stock's keys reach the game two or three updates after the press, which is 0.1 tile of walking, and ours reach it at once) and where it ended (within 0.06).
fn compare_walk_with_e(
	tag: &str,
	compass: &str,
	facing: f64,
) {
	let rows = stock_rows(TRAVERSAL_RUNS, tag);
	let Some((begin, end)) = stock_span(&rows) else {
		eprintln!("skipped: no stock rows for {tag} under {TRAVERSAL_RUNS}");
		return;
	};
	let moving =
		rows.iter().position(|row| row.state == "PlayerMovementState").expect("the walk began");
	let start = ours_of(&rows[0]);
	let Some(mut climb) = Climb::new(start, facing) else {
		return;
	};
	climb.game.keys(compass, false, false);
	climb.game.runner.resources.write::<PlayerKeys>().expect("keys").interact = true;
	let mut entered_after = None;
	let mut path = Vec::new();
	for tick in 1..400_usize {
		climb.game.tick();
		let climbing = climb.game.state() == "climbwindow";
		if climbing && entered_after.is_none() {
			entered_after = Some(tick);
		}
		if entered_after.is_some() {
			path.push(climb.game.place());
			if !climbing {
				break;
			}
		}
	}
	let entered_after = entered_after.expect("the climb began");
	let stock_wait = begin - moving;
	let stock_entry = ours_of(&rows[begin]);
	let stock_exit = ours_of(&rows[end]);
	let (entry, exit) = (path[0], *path.last().expect("a path"));
	eprintln!(
		"{tag}: stock walked {stock_wait} updates before the climb, ours {entered_after}; stock in the state {}, ours {}; entry x {:.3} against {:.3}; exit x {:.3} against {:.3}",
		end - begin + 1,
		path.len(),
		entry.0,
		stock_entry.0,
		exit.0,
		stock_exit.0
	);
	assert!(
		entered_after.abs_diff(stock_wait + 1) <= 2,
		"{tag}: the climb began {entered_after} updates after the keys, the stock's {stock_wait}"
	);
	assert!(
		path.len().abs_diff(end - begin + 1) <= 2,
		"{tag}: the climb lasted {} updates against {}",
		path.len(),
		end - begin + 1
	);
	assert!(
		(entry.0 - stock_entry.0).abs() <= 0.15,
		"{tag}: the climb began at x {:.3}, the stock's {:.3}",
		entry.0,
		stock_entry.0
	);
	assert!(
		(exit.0 - stock_exit.0).abs() <= 0.06,
		"{tag}: the climb ended at x {:.3}, the stock's {:.3}",
		exit.0,
		stock_exit.0
	);
}

#[test]
fn walking_into_the_open_window_from_the_room_with_e_held_climbs_through_it_as_in_the_stock() {
	compare_walk_with_e("win_walk_open_in", "E", 0.0);
}

#[test]
fn walking_into_the_open_window_from_outdoors_with_e_held_climbs_through_it_as_in_the_stock() {
	compare_walk_with_e("win_walk_open_out", "W", std::f64::consts::PI);
}

#[test]
fn the_climb_goes_with_its_state_and_leaves_nothing_behind() {
	let Some(mut climb) = Climb::new((9.6, 10.5), 0.0) else {
		return;
	};
	climb.tell_to_climb();
	let path = climb.path(300);
	assert_eq!(path.last().map(|(_, state)| state.as_str()), Some("idle"));
	let player = climb.game.player;
	let world = &climb.game.runner.world;
	assert!(world.get::<&WindowClimb>(player).is_err(), "the climb is taken away with the state");
	assert!(world.get::<&pz_player::Locomotion>(player).expect("locomotion").vault.is_none());
	let variables = world.get::<&pz_animation::AnimationVariables>(player).expect("variables");
	assert!(variables.text("ClimbWindowOutcome").is_empty());
	assert!(!variables.flag("ClimbWindowStarted") && !variables.flag("ClimbWindowFinished"));
	drop(variables);
	let (x, y) = climb.game.place();
	assert!(x > 10.0 && x < 10.4, "the character ended just past the window's line: {x}");
	assert!((y - 10.5).abs() < 1e-3, "and on the window's middle line: {y}");
}

#[test]
fn a_climb_a_running_player_is_given_is_dropped_with_nothing_moved() {
	let Some(mut climb) = Climb::new((9.0, 10.5), 0.0) else {
		return;
	};
	climb.game.keys("E", true, false);
	for _ in 0..40 {
		climb.game.tick();
	}
	assert_eq!(climb.game.state(), "run");
	climb.tell_to_climb();
	for _ in 0..3 {
		climb.game.tick();
	}
	assert_eq!(
		climb.game.state(),
		"run",
		"the group lets only the standing and walking states climb"
	);
	let player = climb.game.player;
	assert!(climb.game.runner.world.get::<&WindowClimb>(player).is_err());
}

/// The walk action across the window (the stock's `win_walkto_open_in`): the route goes through the open window, the walk stops on the square's middle before
/// it, climbs through it and walks on to the goal.
#[test]
fn a_walk_across_an_open_window_climbs_through_it_and_goes_on() {
	let Some(mut climb) = Climb::new((8.5, 10.5), 0.0) else {
		return;
	};
	let player = climb.game.player;
	climb
		.game
		.runner
		.world
		.insert_one(player, PathGoal::to_location(13.0, 10.0, 0))
		.expect("a goal");
	let (mut began, mut ended, mut over) = (None, None, None);
	let mut entry = (0.0, 0.0);
	for tick in 1..800_usize {
		climb.game.tick();
		let state = climb.game.state();
		if state == "climbwindow" && began.is_none() {
			began = Some(tick);
			entry = climb.game.place();
		}
		if began.is_some() && ended.is_none() && state != "climbwindow" {
			ended = Some(tick);
		}
		let progress = climb.game.runner.world.get::<&PathGoal>(player).expect("a goal").progress;
		if progress != PathProgress::Working {
			over = Some((tick, progress));
			break;
		}
	}
	eprintln!(
		"walk to the window: began {began:?}, ended {ended:?}, over {over:?}, at {:?}",
		climb.game.place()
	);
	let (began, ended) = (began.expect("the climb began"), ended.expect("the climb ended"));
	eprintln!(
		"walk to the window: climb began at {began} from {entry:?}, ended at {ended}, over {over:?}, at {:?}",
		climb.game.place()
	);
	assert!(
		(entry.0 - 9.5).abs() < 0.01,
		"the climb began on the middle of the square before the window: {entry:?}"
	);
	assert!((ended - began).abs_diff(83) <= 3, "the climb lasted {} updates", ended - began);
	let (tick, progress) = over.expect("the walk ended");
	assert!(tick > ended, "the walk went on after the climb");
	assert_eq!(progress, PathProgress::Succeeded);
	let (x, y) = climb.game.place();
	assert!(
		(x - 13.5).abs() < 0.01 && (y - 10.5).abs() < 0.01,
		"the walk ended on the goal square: {x}, {y}"
	);
}
