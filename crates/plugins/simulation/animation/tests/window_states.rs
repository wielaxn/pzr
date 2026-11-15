//! The open-window and close-window states of the player on the install's data: their timeline in updates against the stock's capture, the
//! struggle at a locked window, the end on a movement key (world-interaction WI12, WI16).

mod support;

use pz_actors::{WindowFlips, WindowTask, WindowTaskKind};
use pz_animation::{ActionMachine, AnimationEvent, AnimationVariables, FiredEvents};
use pz_entities::{In, Plugin, PluginCtx, ResMut};
use pz_player::{PlayerKeys, PlayerSpeedSource};
use pz_stages::SimStage;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
use pz_world::{ObjectKind, SquarePos, Terrain, WindowState, window_at};
use support::player_game::{Game, game_in_world};

#[derive(Default)]
struct Heard(Vec<(usize, AnimationEvent)>);

#[derive(Default)]
struct Ticks(usize);

fn listen(
	fired: In<FiredEvents>,
	mut heard: ResMut<Heard>,
	mut ticks: ResMut<Ticks>,
) {
	let tick = ticks.0;
	ticks.0 += 1;
	heard.0.extend(fired.0.iter().cloned().map(|event| (tick, event)));
}

struct Listener;

impl Plugin for Listener {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(Heard::default());
		ctx.resources.insert(Ticks::default());
		ctx.add_system(SimStage::Vision, listen);
	}
}

const SIDE: i32 = 40;
/// The window's square: the window is on its west edge; the player stands on it, east of the window (outdoors).
const WINDOW_SQUARE: (i32, i32) = (10, 10);

fn world() -> FlatWorld {
	let catalog = flat_catalog_with_values(&[
		("floor_0", &["solidfloor"], &[]),
		("win_w_0", &["WindowW"], &[("OpenTileOffset", "2")]),
		("win_w_2", &["WindowW"], &[("OpenTileOffset", "2")]),
	]);
	let mut world = FlatWorld::new(catalog);
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if (x, y) == WINDOW_SQUARE {
				objects.push(FlatObject::of_kind("win_w_0", ObjectKind::Window));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	// the squares west of the window are a room
	world.with_rooms(&[("bedroom", 0, vec![[4, 4, 6, 14]])])
}

struct Trial {
	game: Game,
}

impl Trial {
	/// The player stands east of the window (outdoors) and faces west; the window starts in `window`.
	fn new(window: WindowState) -> Option<Trial> {
		let game =
			game_in_world(PlayerSpeedSource::ClipTravel, std::f64::consts::PI, world(), |app| {
				app.add_plugin(Listener);
			})?;
		let mut trial = Trial {
			game,
		};
		trial.set_window(window);
		trial.ticks(30);
		Some(trial)
	}

	fn tick(&mut self) {
		self.game.runner.tick();
	}

	fn ticks(
		&mut self,
		count: usize,
	) {
		for _ in 0..count {
			self.tick();
		}
	}

	fn window_square() -> SquarePos {
		SquarePos::new(WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0)
	}

	fn window(&self) -> pz_world::WindowFound {
		let terrain = self.game.runner.resources.read::<Terrain>().expect("the terrain");
		let view = terrain.view();
		window_at(&*view, Trial::window_square(), 1).expect("the window")
	}

	fn set_window(
		&mut self,
		state: WindowState,
	) {
		let window = self.window();
		let edit = pz_world::set_window_state_edit(&window, state);
		let mut commands = pz_world::edit::WorldCommands::new();
		commands.record(edit);
		let mut terrain = self.game.runner.resources.write::<Terrain>().expect("the terrain");
		terrain.apply(&mut commands, &mut self.game.runner.world);
	}

	fn state(&self) -> String {
		self.game
			.runner
			.world
			.get::<&ActionMachine>(self.game.player)
			.expect("machine")
			.0
			.current
			.clone()
	}

	fn variables(&self) -> AnimationVariables {
		(*self.game.runner.world.get::<&AnimationVariables>(self.game.player).expect("variables"))
			.clone()
	}

	/// Tells the player to open or shut the window, as the Lua call does.
	fn begin(
		&mut self,
		kind: WindowTaskKind,
	) {
		let task = WindowTask::new(kind, [WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0], 1, false);
		self.game.runner.world.insert_one(self.game.player, task).expect("the player");
	}

	fn has_task(&self) -> bool {
		self.game.runner.world.get::<&WindowTask>(self.game.player).is_ok()
	}

	fn heard(
		&self,
		name: &str,
	) -> Vec<usize> {
		let heard = self.game.runner.resources.read::<Heard>().expect("the listener");
		heard.0.iter().filter(|(_, event)| event.name == name).map(|(tick, _)| *tick).collect()
	}

	fn now(&self) -> usize {
		self.game.runner.resources.read::<Ticks>().expect("the listener").0
	}

	/// Runs a task to its end, and says when the state began, when the window changed state (`open` after the flip) and when the state ended, as ticks
	/// counted from the task's start. `limit` ticks at most.
	fn timeline(
		&mut self,
		kind: WindowTaskKind,
		limit: usize,
	) -> Timeline {
		let was_open = self.window().state.open;
		self.begin(kind);
		let start = self.now();
		let mut timeline = Timeline::default();
		for _ in 0..limit {
			self.tick();
			let at = self.now() - start;
			let in_state = self.state().eq_ignore_ascii_case(crate::state_name(kind));
			if in_state && timeline.began.is_none() {
				timeline.began = Some(at);
			}
			if timeline.flipped.is_none() && self.window().state.open != was_open {
				timeline.flipped = Some(at);
			}
			if timeline.began.is_some() && !in_state {
				timeline.ended = Some(at);
				break;
			}
		}
		timeline
	}
}

fn state_name(kind: WindowTaskKind) -> &'static str {
	match kind {
		WindowTaskKind::Open => "openwindow",
		WindowTaskKind::Close => "closewindow",
	}
}

#[derive(Debug, Default)]
struct Timeline {
	began: Option<usize>,
	flipped: Option<usize>,
	ended: Option<usize>,
}

/// The stock's capture (`wi-interact`, the trials `win_*` of `tests/oracle/world_interaction/interact_report.py`) counted from the update the state began:
/// the window opened 56 to 64 updates after it began and the state ended 86 to 107 after (one trial at 86, the others 99 to 107); a window shut 66 after
/// and the state ended 126 after. The stock's animation counts real time, so its rows spread by a few updates; ours counts whole updates.
const OPEN_FLIP: std::ops::RangeInclusive<usize> = 56..=66;
const OPEN_END: std::ops::RangeInclusive<usize> = 86..=108;
const CLOSE_FLIP: std::ops::RangeInclusive<usize> = 62..=70;
const CLOSE_END: std::ops::RangeInclusive<usize> = 120..=130;
/// The first attempt of a struggle: the stock's locked trials ended 73 to 125 updates after the state began, the first at the first attempt.
const FIRST_ATTEMPT: std::ops::RangeInclusive<usize> = 70..=80;

fn after_begin(
	timeline: &Timeline,
	at: Option<usize>,
) -> usize {
	at.expect("it happened") - timeline.began.expect("the state began")
}

#[test]
fn opening_an_unlocked_window_flips_it_in_the_middle_of_the_animation_and_ends_standing() {
	let Some(mut trial) = Trial::new(WindowState::default()) else {
		return;
	};
	let timeline = trial.timeline(WindowTaskKind::Open, 300);
	assert_eq!(timeline.began, Some(1), "the state begins in the update the task is given");
	let flip = after_begin(&timeline, timeline.flipped);
	let end = after_begin(&timeline, timeline.ended);
	assert!(OPEN_FLIP.contains(&flip), "the window opened {flip} updates after the state began");
	assert!(OPEN_END.contains(&end), "the state ended {end} updates after it began");
	assert!(trial.window().state.open);
	assert_eq!(trial.state(), "idle");
	assert!(!trial.has_task(), "the task goes with the state");
	let variables = trial.variables();
	assert!(!variables.flag("bOpenWindow") && variables.text("OpenWindowOutcome").is_empty());
	let flips = trial.game.runner.resources.read::<WindowFlips>().expect("the list");
	assert_eq!(flips.0.len(), 1, "the Lua is told once");
	let heard = (trial.heard("WindowOpenSuccess"), trial.heard("WindowAnimLooped"));
	assert_eq!(heard.0.len(), 1);
	assert_eq!(heard.1.len(), 2, "the start clip's end and the success clip's end");
}

#[test]
fn shutting_an_open_window_takes_longer_than_opening_it() {
	let open = WindowState {
		open: true,
		..WindowState::default()
	};
	let Some(mut trial) = Trial::new(open) else {
		return;
	};
	let timeline = trial.timeline(WindowTaskKind::Close, 300);
	let flip = after_begin(&timeline, timeline.flipped);
	let end = after_begin(&timeline, timeline.ended);
	assert!(CLOSE_FLIP.contains(&flip), "the window shut {flip} updates after the state began");
	assert!(CLOSE_END.contains(&end), "the state ended {end} updates after it began");
	assert!(!trial.window().state.open);
	assert_eq!(trial.state(), "idle");
}

#[test]
fn a_locked_window_seen_from_outdoors_is_a_struggle_and_the_first_attempt_comes_after_the_start_and_one_loop()
 {
	let locked = WindowState {
		locked: true,
		..WindowState::default()
	};
	let Some(mut trial) = Trial::new(locked) else {
		return;
	};
	let start = trial.now();
	trial.begin(WindowTaskKind::Open);
	trial.ticks(40);
	assert_eq!(
		trial.variables().text("OpenWindowOutcome"),
		"struggle",
		"the start clip's end decides"
	);
	trial.ticks(60);
	let attempts = trial.heard("WindowOpenAttempt");
	let first = attempts.first().expect("an attempt") - start;
	assert!(FIRST_ATTEMPT.contains(&first), "the first attempt {first} updates after the task");
	assert!(
		trial.window().state.locked || trial.window().state.open,
		"the struggle has not touched the lock yet"
	);
}

#[test]
fn a_perma_locked_window_fails_at_the_first_attempt_and_stays_as_it_was() {
	let perma = WindowState {
		permanently_locked: true,
		..WindowState::default()
	};
	let Some(mut trial) = Trial::new(perma) else {
		return;
	};
	let timeline = trial.timeline(WindowTaskKind::Open, 400);
	let end = after_begin(&timeline, timeline.ended);
	assert!(
		(120..=135).contains(&end),
		"the state ended {end} updates after it began: start, one loop, the fail clip"
	);
	assert_eq!(timeline.flipped, None);
	assert_eq!(trial.window().state, perma);
}

#[test]
fn a_locked_window_seen_from_the_room_opens_and_loses_its_lock() {
	let locked = WindowState {
		locked: true,
		..WindowState::default()
	};
	let game = game_in_world(PlayerSpeedSource::ClipTravel, 0.0, world(), |app| {
		app.add_plugin(Listener);
	});
	let Some(game) = game else {
		return;
	};
	let mut trial = Trial {
		game,
	};
	trial.set_window(locked);
	// the player steps west of the window, into the room
	trial
		.game
		.runner
		.world
		.get::<&mut pz_actors::placement::Position>(trial.game.player)
		.expect("a position")
		.x = 9.5;
	trial.ticks(30);
	let timeline = trial.timeline(WindowTaskKind::Open, 300);
	assert!(timeline.flipped.is_some(), "no struggle from the room side");
	assert_eq!(
		trial.window().state,
		WindowState {
			open: true,
			..WindowState::default()
		}
	);
}

#[test]
fn a_movement_key_ends_the_state_and_the_window_stays_as_it_was() {
	let Some(mut trial) = Trial::new(WindowState::default()) else {
		return;
	};
	trial.begin(WindowTaskKind::Open);
	trial.ticks(40);
	assert_eq!(trial.state(), "openwindow");
	trial.game.keys("N", false, false);
	trial.ticks(3);
	assert_eq!(trial.state(), "movement", "the key ended it and the player walks");
	assert!(!trial.has_task());
	assert!(!trial.window().state.open, "it was not yet half open");
}

#[test]
fn a_task_the_machine_does_not_take_is_dropped_and_its_flag_goes_off() {
	let Some(mut trial) = Trial::new(WindowState::default()) else {
		return;
	};
	// a running player: the group lets `idle` start the state only
	trial.game.keys("N", true, false);
	trial.ticks(90);
	assert_eq!(trial.state(), "run");
	trial.begin(WindowTaskKind::Open);
	trial.ticks(3);
	assert_eq!(trial.state(), "run");
	assert!(!trial.has_task());
	assert!(!trial.variables().flag("bOpenWindow"));
}

#[test]
fn a_hammered_interact_key_smashes_the_window_and_the_player_climbs_through() {
	let Some(mut trial) = Trial::new(WindowState::default()) else {
		return;
	};
	trial.begin(WindowTaskKind::Open);
	trial.ticks(20);
	for press in 0..24 {
		trial.game.runner.resources.write::<PlayerKeys>().expect("keys").interact = press % 2 == 0;
		trial.tick();
	}
	assert!(trial.window().state.smashed, "twelve presses in 24 updates");
	trial.ticks(3);
	assert_eq!(trial.state(), "climbwindow");
}
