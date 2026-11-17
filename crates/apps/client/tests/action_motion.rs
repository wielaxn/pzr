//! The character's movement and animation while a timed action runs, in the played game, against the stock's rows of
//! `tests/oracle/player_motion/action_move.lua` (spec/sim/action-animations.md AA-M1 to AA-M6, AA-A, AA-D): no action slows the walk; a walk stops
//! only the jacket and the book, a run stops every kind; the action's node plays on a layer above the legs with the stock's clip and weight ramp.
//!
//! Each case is the Lua file's: the shipped action is queued while the character walks or runs on real key input (queued at update 40 of a steady
//! walk) or while it stands (the keys go down 30 updates later). With `PZR_ACTION_LOG=DIR` every case is also written to `DIR/mod_output.jsonl` in the
//! rows of the stock's log, so `action_move_report.py` reads ours like the stock's. Needs the local install; says so and passes without.

use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

use pz_actors::placement::Position;
use pz_animation::{ActionMachine, AnimationVariables, Animator};
use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;
use serde_json::{Value, json};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);

/// The open ground of the motion oracle, 88 squares of it to the east.
const LINE: (f64, f64) = (10856.5, 10050.5);
/// Updates of a case after the keys go down.
const WINDOW: u32 = 160;
/// Updates of steady movement before an action is queued, and updates an action runs standing before the keys go down.
const STEADY: u32 = 40;
const STANDING: u32 = 30;
const AFTER: u32 = 30;
/// Squares per update of an unhindered walk and run on real keys (stock rows `k_none_*`), and the tolerance of the means.
const WALK_SPEED: f64 = 0.0340;
const RUN_SPEED: f64 = 0.0634;
const SPEED_TOLERANCE: f64 = 0.0012;
/// Updates a walk from standing takes to reach its speed (stock rows, AA-M4: about 20), with a margin.
const START_RAMP: usize = 25;
const MIN_SPEED_UPDATES: usize = 10;
/// An action's end may differ by one update from the stock's: the stock counts its progress by the real frame time (a multiplier a millionth off 1), ours by the
/// fixed step, so an action whose last update lands on the boundary ends an update earlier or later.
const END_TOLERANCE: usize = 1;

const PRESS_NEXT_CHUNK: &str = r#"
local main = MainScreen.instance
local function press(screen)
	if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
end
if press(WorldSelect and WorldSelect.instance) then return end
if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
if press(main.charCreationProfession) then return end
press(main.charCreationMain)
"#;
const START_CHUNK: &str = r#"
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
solo:onItemClick(solo.panels[1], 0, 0)
solo:clickPlay()
"#;

/// The text of the per-update row's Lua part: whether the queue holds an action, its progress, and the action animation variables.
const ROW_CHUNK: &str = r#"
local p = getSpecificPlayer(0)
local q = ISTimedActionQueue.getTimedActionQueue(p)
local a = q and q.queue and q.queue[1]
local jd = ""
if a and a.action and a.action.getJobDelta then jd = tostring(a.action:getJobDelta()) end
return table.concat({ tostring(ISTimedActionQueue.isPlayerDoingAction(p)), jd, p:getVariableString("PerformingAction"),
	p:getVariableString("FoodType"), tostring(p:getVariableFloat("WalkSpeed", -9)) }, "|")
"#;

/// The kinds of the Lua file: each queues the shipped action.
const KINDS: [(&str, &str); 9] = [
	(
		"eat",
		"local it = p:getInventory():AddItem('Base.Apple') ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1))",
	),
	(
		"drink",
		"local it = p:getInventory():AddItem('Base.WaterBottle') ISTimedActionQueue.add(ISDrinkFluidAction:new(p, it, 1))",
	),
	(
		"pills",
		"local it = p:getInventory():AddItem('Base.Pills') ISTimedActionQueue.add(ISTakePillAction:new(p, it))",
	),
	(
		"read",
		"local it = p:getInventory():AddItem('Base.BookCarpentry1') ISTimedActionQueue.add(ISReadABook:new(p, it))",
	),
	(
		"equip",
		"local it = p:getInventory():AddItem('Base.Axe') ISTimedActionQueue.add(ISEquipWeaponAction:new(p, it, 100, true, true))",
	),
	(
		"unequip",
		"local it = p:getInventory():AddItem('Base.Axe') p:setPrimaryHandItem(it) p:setSecondaryHandItem(it) ISTimedActionQueue.add(ISUnequipAction:new(p, it, 100))",
	),
	(
		"wear_jacket",
		"local it = p:getInventory():AddItem('Base.Jacket_Black') ISTimedActionQueue.add(ISWearClothing:new(p, it))",
	),
	(
		"wear_hat",
		"local it = p:getInventory():AddItem('Base.Hat_BaseballCap') ISTimedActionQueue.add(ISWearClothing:new(p, it))",
	),
	(
		"drop",
		"local it = p:getInventory():AddItem('Base.Hammer') local floor = ItemContainer.new('floor', nil, nil) ISTimedActionQueue.add(ISInventoryTransferAction:new(p, it, p:getInventory(), floor))",
	),
];

const CLEAN_CHUNK: &str = r#"
local p = getSpecificPlayer(0)
pcall(function() ISTimedActionQueue.clear(p) end)
pcall(function() p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil) end)
pcall(function() p:clearWornItems() p:getInventory():clear() end)
pcall(function() p:getBodyDamage():RestoreToFullHealth() end)
pcall(function() p:getStats():set(CharacterStat.ENDURANCE, 1.0) end)
"#;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Gait {
	Walk,
	Run,
}

impl Gait {
	fn name(self) -> &'static str {
		match self {
			Gait::Walk => "walk",
			Gait::Run => "run",
		}
	}

	/// The keys `s` and `d` (a walk along +x), and shift for the run.
	fn input(self) -> (HeldDirections, HeldGaitKeys) {
		let held = HeldDirections {
			down: true,
			right: true,
			..HeldDirections::default()
		};
		let gait = HeldGaitKeys {
			run: self == Gait::Run,
			..HeldGaitKeys::default()
		};
		(held, gait)
	}
}

/// One update of a case, as the stock's log has it.
#[derive(Clone, Debug)]
pub struct Row {
	pub i: u32,
	pub x: f64,
	pub y: f64,
	pub doing: bool,
	pub progress: Option<f64>,
	pub performing: String,
	pub food_type: String,
	pub walk_speed: f64,
	pub machine_state: String,
	/// The character turns (the animation variable `isTurning`).
	pub turning: bool,
	/// The child states of the action machine and the states the animator's layers play.
	pub children: String,
	pub layer_states: String,
	/// Every track of every layer: layer, clip, time, weight (the node's weight times the track's share).
	pub tracks: Vec<(usize, String, f64, f64)>,
}

/// What one case did, as the report of the Lua file reads it.
#[derive(Debug)]
pub struct Case {
	pub tag: String,
	/// The first row in which the gait's speed has settled: 0 for a case that moves from its start, else the keys' update plus the start's ramp.
	pub steady_from: usize,
	pub rows: Vec<Row>,
}

impl Case {
	fn speeds(&self) -> Vec<f64> {
		self.rows
			.windows(2)
			.map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y))
			.collect()
	}

	/// The index of the first row with the action queued, and of the first row after it that has none.
	fn action_span(&self) -> (Option<usize>, Option<usize>) {
		let start = self.rows.iter().position(|row| row.doing);
		let stop = start.and_then(|start| (start..self.rows.len()).find(|&i| !self.rows[i].doing));
		(start, stop)
	}

	/// The mean speed over the updates in which the action runs and the character has settled into its gait; `None` when fewer than
	/// [`MIN_SPEED_UPDATES`] such updates exist (the action ended first, or the gait never began).
	fn mean_speed_while_acting(&self) -> Option<f64> {
		let (start, stop) = self.action_span();
		let walk_ends = self.rows.len() - AFTER as usize;
		let from = start?.max(self.steady_from) + 5;
		let end = stop.unwrap_or(walk_ends).min(walk_ends);
		let speeds = self.speeds();
		let during = speeds.get(from..end).filter(|window| window.len() >= MIN_SPEED_UPDATES)?;
		Some(during.iter().sum::<f64>() / during.len() as f64)
	}
}

struct Game {
	menu: LuaMenu,
	step: u32,
	cache: PathBuf,
	log: Option<std::fs::File>,
}

impl Game {
	fn frames_holding(
		&mut self,
		count: u32,
		held: HeldDirections,
		gait: HeldGaitKeys,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held,
					gait,
					elapsed: ONE_UPDATE,
					..PlayInput::default()
				});
			}
		}
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		self.frames_holding(count, HeldDirections::default(), HeldGaitKeys::default());
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=action-motion").expect("the chunk runs");
	}

	fn text(
		&self,
		chunk: &str,
	) -> String {
		let values = self.menu.host().lua().eval(chunk, "=action-motion").expect("the chunk runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	/// The menu, the creation screens, the build, the loading screen and the click that starts the game.
	fn play(&mut self) {
		self.frames(30);
		self.lua(START_CHUNK);
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		self.frames(LOADING_FRAMES);
		self.menu.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
		assert_eq!(self.menu.host().screen(), Screen::InGame);
	}

	/// The row of the update that just ran.
	fn row(
		&self,
		i: u32,
	) -> Row {
		let lua = self.text(ROW_CHUNK);
		let mut parts = lua.split('|');
		let mut next = || parts.next().unwrap_or_default().to_owned();
		let (doing, progress, performing, food_type, walk_speed) =
			(next(), next(), next(), next(), next());
		let game = self.menu.current_game().expect("the game");
		let player = game.player();
		let (position, machine_state, children, layer_states, turning, tracks) = game
			.with_world(|world, _| {
				let position = *world.get::<&Position>(player).expect("a position");
				let machine = world.get::<&ActionMachine>(player).expect("an action machine");
				let animator = world.get::<&Animator>(player).expect("an animator");
				let layer_states = animator
					.layers
					.iter()
					.map(|layer| layer.state.clone().unwrap_or_default())
					.collect::<Vec<_>>()
					.join("+");
				let turning = world
					.get::<&AnimationVariables>(player)
					.is_ok_and(|variables| variables.flag("isTurning"));
				(
					position,
					machine.0.current.clone(),
					machine.0.children.join("+"),
					layer_states,
					turning,
					tracks_of(&animator),
				)
			})
			.expect("the world");
		Row {
			i,
			x: position.x,
			y: position.y,
			doing: doing == "true",
			progress: progress.parse().ok(),
			performing,
			food_type,
			walk_speed: walk_speed.parse().unwrap_or(-9.0),
			machine_state,
			turning,
			children,
			layer_states,
			tracks,
		}
	}

	fn log_row(
		&mut self,
		tag: &str,
		row: &Row,
		x0: f64,
	) {
		let Some(file) = self.log.as_mut() else {
			return;
		};
		let tracks: Vec<Value> = row.tracks.iter().map(|t| json!([t.0, t.1, t.2, t.3])).collect();
		let value = json!({
			"ev": "u", "tag": tag, "i": row.i, "x": row.x, "y": row.y, "dx": row.x - x0, "st": row.machine_state, "act": row.children, "an": row.layer_states, "doing": row.doing, "jd": row.progress, "perf": row.performing, "ws": row.walk_speed,
			"run": false, "spr": false, "mov": false, "ft": row.food_type, "tr": tracks,
		});
		writeln!(file, "{value}").expect("the log is written");
	}
}

/// Every track of the animator's layers with its effective weight.
fn tracks_of(animator: &Animator) -> Vec<(usize, String, f64, f64)> {
	let mut out = Vec::new();
	for (layer_index, layer) in animator.layers.iter().enumerate() {
		for node in &layer.nodes {
			for track in &node.tracks {
				let weight = f64::from(node.weight()) * f64::from(track.share);
				out.push((layer_index, track.clip.clone(), f64::from(track.time), weight));
			}
		}
	}
	out
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started() -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-action-motion-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let log = std::env::var("PZR_ACTION_LOG").ok().map(|dir| {
		std::fs::create_dir_all(&dir).expect("the log folder");
		std::fs::File::create(PathBuf::from(dir).join("mod_output.jsonl")).expect("the log file")
	});
	let mut game = Game {
		menu,
		step: 0,
		cache,
		log,
	};
	game.play();
	Some(game)
}

/// The case's state before its first update: nothing queued, nothing held or worn, the character placed on the line.
fn place(game: &mut Game) {
	game.lua(CLEAN_CHUNK);
	game.frames(2);
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({}) p:setY({})", LINE.0, LINE.1));
	game.frames(60);
}

/// One case of the Lua file: `moving` queues the action at update 40 of a steady movement, otherwise it runs standing and the keys go down 30
/// updates later. `kind` is an index of [`KINDS`], or `None` for the baseline without an action.
fn run_case(
	game: &mut Game,
	kind: Option<usize>,
	gait: Gait,
	moving: bool,
) -> Case {
	let name = kind.map_or("none", |k| KINDS[k].0);
	let tag = format!(
		"k_{name}_{}_{}",
		gait.name(),
		if moving {
			"moving"
		} else {
			"standing"
		}
	);
	place(game);
	let x0 = game.menu.current_game().and_then(|g| g.player_at()).map_or(LINE.0, |at| at.x);
	let mut case = Case {
		tag: tag.clone(),
		steady_from: if moving {
			0
		} else {
			STANDING as usize + START_RAMP
		},
		rows: Vec::new(),
	};
	let (held, keys) = gait.input();
	let queue = |game: &Game| {
		if let Some(k) = kind {
			game.lua(&format!("local p = getSpecificPlayer(0) {}", KINDS[k].1));
		}
	};
	let step = |game: &mut Game, moving_now: bool, case: &mut Case| {
		if moving_now {
			game.frames_holding(1, held, keys);
		} else {
			game.frames(1);
		}
		let row = game.row(case.rows.len() as u32 + 1);
		game.log_row(&tag, &row, x0);
		case.rows.push(row);
	};
	if moving {
		for _ in 0..STEADY {
			step(game, true, &mut case);
		}
		queue(game);
	} else {
		queue(game);
		for _ in 0..STANDING {
			step(game, false, &mut case);
		}
	}
	for _ in 0..WINDOW {
		step(game, true, &mut case);
	}
	for _ in 0..AFTER {
		step(game, false, &mut case);
	}
	game.lua(CLEAN_CHUNK);
	case
}

/// What the stock's rows say of a case: the index of the first row with the action and of the first one after it without (`None`: never, or
/// still going at the end of the window).
#[derive(Clone, Copy, Debug)]
struct Expected {
	start: Option<usize>,
	stop: Option<usize>,
}

const fn runs(
	start: usize,
	stop: usize,
) -> Expected {
	Expected {
		start: Some(start),
		stop: Some(stop),
	}
}

const NEVER: Expected = Expected {
	start: None,
	stop: None,
};
/// Started at update 0 or 40, never ends inside the case.
const fn lasts(start: usize) -> Expected {
	Expected {
		start: Some(start),
		stop: None,
	}
}

/// Stock rows of the real-key run (`action_keys-20261116T101835Z-170cb7`): (kind, gait, moving, expected).
fn stock_rows() -> Vec<(&'static str, Gait, bool, Expected)> {
	use Gait::{Run, Walk};
	vec![
		("eat", Walk, true, lasts(40)),
		("eat", Walk, false, lasts(0)),
		("eat", Run, true, NEVER),
		("eat", Run, false, runs(0, 30)),
		("drink", Walk, true, lasts(40)),
		("drink", Walk, false, lasts(0)),
		("drink", Run, true, NEVER),
		("drink", Run, false, runs(0, 30)),
		("pills", Walk, true, lasts(40)),
		("pills", Walk, false, runs(0, 206)),
		("pills", Run, true, NEVER),
		("pills", Run, false, runs(0, 30)),
		("read", Walk, true, NEVER),
		("read", Walk, false, runs(0, 30)),
		("read", Run, true, NEVER),
		("read", Run, false, runs(0, 30)),
		("equip", Walk, true, runs(40, 165)),
		("equip", Walk, false, runs(0, 125)),
		("equip", Run, true, NEVER),
		("equip", Run, false, runs(0, 30)),
		("unequip", Walk, true, runs(40, 165)),
		("unequip", Walk, false, runs(0, 124)),
		("unequip", Run, true, NEVER),
		("unequip", Run, false, runs(0, 30)),
		("wear_jacket", Walk, true, NEVER),
		("wear_jacket", Walk, false, runs(0, 30)),
		("wear_jacket", Run, true, NEVER),
		("wear_jacket", Run, false, runs(0, 30)),
		("wear_hat", Walk, true, runs(40, 102)),
		("wear_hat", Walk, false, runs(0, 62)),
		("wear_hat", Run, true, NEVER),
		("wear_hat", Run, false, runs(0, 30)),
		("drop", Walk, true, runs(40, 53)),
		("drop", Walk, false, runs(0, 8)),
		("drop", Run, true, NEVER),
		("drop", Run, false, runs(0, 8)),
	]
}

/// The action's first row equal, its end within [`END_TOLERANCE`] updates.
fn same_span(
	found: (Option<usize>, Option<usize>),
	expected: Expected,
) -> bool {
	let near = |a: usize, b: usize| a.abs_diff(b) <= END_TOLERANCE;
	found.0 == expected.start
		&& match (found.1, expected.stop) {
			(None, None) => true,
			(Some(a), Some(b)) => near(a, b),
			_ => false,
		}
}

fn kind_index(name: &str) -> usize {
	KINDS.iter().position(|(kind, _)| *kind == name).expect("a kind")
}

#[test]
fn the_actions_start_and_end_in_the_stocks_updates_and_the_walk_speed_is_never_slowed() {
	let Some(mut game) = started() else {
		return;
	};
	let mut problems = Vec::new();
	for gait in [Gait::Walk, Gait::Run] {
		let baseline = run_case(&mut game, None, gait, true);
		let want = if gait == Gait::Walk {
			WALK_SPEED
		} else {
			RUN_SPEED
		};
		let speeds = baseline.speeds();
		let mean = speeds[60..speeds.len() - AFTER as usize].iter().sum::<f64>()
			/ (speeds.len() - AFTER as usize - 60) as f64;
		if (mean - want).abs() > SPEED_TOLERANCE {
			problems.push(format!("{}: speed {mean:.4}, stock {want:.4}", baseline.tag));
		}
	}
	let only = std::env::var("PZR_ACTION_CASES").unwrap_or_default();
	for (name, gait, moving, expected) in
		stock_rows().into_iter().filter(|row| row.0.contains(only.as_str()))
	{
		let case = run_case(&mut game, Some(kind_index(name)), gait, moving);
		let (start, stop) = case.action_span();
		if !same_span((start, stop), expected) {
			problems.push(format!(
				"{}: action from {start:?} to {stop:?}, stock {:?} to {:?}",
				case.tag, expected.start, expected.stop
			));
		}
		let want = if gait == Gait::Walk {
			WALK_SPEED
		} else {
			RUN_SPEED
		};
		if let Some(during) =
			case.mean_speed_while_acting().filter(|during| (during - want).abs() > SPEED_TOLERANCE)
		{
			problems.push(format!("{}: speed {during:.4} while acting, stock {want:.4}", case.tag));
		}
	}
	assert!(problems.is_empty(), "differences from the stock rows:\n{}", problems.join("\n"));
}

/// What one action did while the character stood: the variables it set, the clips above the legs that rose above a hundredth of weight, and the update it ended in.
#[derive(Debug)]
struct Observed {
	performing: String,
	food_type: String,
	clips: Vec<String>,
	ended_at: Option<usize>,
	tracks_while_acting: usize,
}

fn observe(
	game: &mut Game,
	setup: &str,
	updates: u32,
) -> Observed {
	place(game);
	game.lua(&format!("local p = getSpecificPlayer(0) {setup}"));
	let mut observed = Observed {
		performing: String::new(),
		food_type: String::new(),
		clips: Vec::new(),
		ended_at: None,
		tracks_while_acting: 0,
	};
	for i in 0..updates as usize {
		game.frames(1);
		let row = game.row(i as u32 + 1);
		if row.doing && observed.performing.is_empty() {
			observed.performing = row.performing.clone();
			observed.food_type = row.food_type.clone();
		}
		if !row.doing && observed.ended_at.is_none() && i > 0 {
			observed.ended_at = Some(i);
		}
		for (layer, clip, _, weight) in &row.tracks {
			if *layer >= 1 && *weight > 0.01 && !observed.clips.contains(clip) {
				observed.clips.push(clip.clone());
			}
		}
		observed.tracks_while_acting +=
			usize::from(row.doing && row.tracks.iter().any(|t| t.0 >= 1 && t.3 > 0.001));
	}
	game.lua(CLEAN_CHUNK);
	observed
}

/// (name, the Lua that queues the shipped action, the clips the install's node table gives for the variables the action sets).
const OTHER_ACTIONS: [(&str, &str, &[&str]); 11] = [
	(
		"eat_open_beans",
		"local it = p:getInventory():AddItem('Base.OpenBeans') ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1))",
		&["Bob_IdleDrinkTinCan"],
	),
	(
		"eat_burger",
		"local it = p:getInventory():AddItem('Base.Burger') ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1))",
		&["Bob_IdleEating2Hand"],
	),
	(
		"eat_pizza",
		"local it = p:getInventory():AddItem('Base.PizzaWhole') ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1))",
		&["Bob_IdleEatingPizza"],
	),
	(
		"take_off_jacket",
		"local it = p:getInventory():AddItem('Base.Jacket_Black') p:setWornItem(it:getBodyLocation(), it) ISTimedActionQueue.add(ISUnequipAction:new(p, it, 50))",
		&["Bob_BandageUpperBody"],
	),
	(
		"wear_shoes",
		"local it = p:getInventory():AddItem('Base.Shoes_Black') ISTimedActionQueue.add(ISWearClothing:new(p, it))",
		&["Bob_BandageLeftLeg"],
	),
	(
		"wear_trousers",
		"local it = p:getInventory():AddItem('Base.Trousers_Denim') ISTimedActionQueue.add(ISWearClothing:new(p, it))",
		&["Bob_BandageLeftLeg"],
	),
	(
		"wear_tshirt",
		"local it = p:getInventory():AddItem('Base.Tshirt_DefaultTEXTURE') ISTimedActionQueue.add(ISWearClothing:new(p, it))",
		&["Bob_BandageUpperBody"],
	),
	(
		"read_newspaper",
		"local it = p:getInventory():AddItem('Base.Newspaper') ISTimedActionQueue.add(ISReadABook:new(p, it))",
		&["Bob_IdleReadNewsPaper"],
	),
	(
		"transfer_to_bag",
		"local inv = p:getInventory() local bag = inv:AddItem('Base.Bag_Schoolbag') local it = inv:AddItem('Base.Nails') ISTimedActionQueue.add(ISInventoryTransferAction:new(p, it, inv, bag:getInventory()))",
		&["Bob_IdleLooting_Mid"],
	),
	(
		"drop_to_floor_standing",
		"local it = p:getInventory():AddItem('Base.Hammer') ISTimedActionQueue.add(ISInventoryTransferAction:new(p, it, p:getInventory(), ItemContainer.new('floor', nil, nil)))",
		&["Bob_IdleLooting_Low"],
	),
	(
		"drink_popcan",
		"local it = p:getInventory():AddItem('Base.Pop') ISTimedActionQueue.add(ISDrinkFluidAction:new(p, it, 1))",
		&["Bob_IdleDrinkPopCan"],
	),
];

#[test]
fn the_other_first_slice_actions_choose_their_nodes_by_the_variables_they_set() {
	let Some(mut game) = started() else {
		return;
	};
	let mut problems = Vec::new();
	for (name, setup, expected) in OTHER_ACTIONS {
		let seen = observe(&mut game, setup, 90);
		if seen.tracks_while_acting == 0
			|| !expected.iter().all(|clip| seen.clips.contains(&(*clip).to_owned()))
		{
			problems.push(format!(
				"{name}: clips {:?} (variables {} / {}), wanted {expected:?}",
				seen.clips, seen.performing, seen.food_type
			));
		}
	}
	assert!(
		problems.is_empty(),
		"differences from the node table of the install:\n{}",
		problems.join("\n")
	);
}

/// The door of the stock's capture, a way to close and unlock it, and the world menu's "Open Door" entry the shipped interface offers.
const DOOR_LUA: &str = r#"
function PZR_DOOR()
	local objs = getCell():getGridSquare(10722, 10275, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
function PZR_CLOSE_CHARACTER_WINDOW()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
end
local function find(ctx, label)
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o.name == label then return o end
		if o.subOption then
			local found = find(ctx:getSubMenu(o.subOption), label)
			if found then return found end
		end
	end
end
function PZR_PICK_DOOR_ENTRY(label)
	local sq = PZR_DOOR():getSquare()
	local sx, sy = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, sq:getZ())
	local ctx = ISContextManager.getInstance().createWorldMenu(0, PZR_DOOR(), { PZR_DOOR() }, sx, sy)
	local o = find(ctx, label)
	if not o then return "no entry " .. label end
	o.onSelect(o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10)
	ctx:hideAndChildren()
	return "picked"
end
PZR_DOOR():setKeyId(4242) PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(false)
if PZR_DOOR():IsOpen() then PZR_DOOR():ToggleDoorSilent() end
PZR_CLOSE_CHARACTER_WINDOW()
"#;

/// The shipped "Open Door" entry sets no animation variable and shows no action clip of its own: the character plays nothing above its legs but the turn
/// toward the door (spec action-animations AA-W1).
#[test]
fn a_door_toggle_plays_no_character_action_animation() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10272.5)");
	game.frames(90);
	game.lua(DOOR_LUA);
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10274.5)");
	game.frames(10);
	assert_eq!(game.text("return PZR_PICK_DOOR_ENTRY('Open Door')"), "picked");
	let mut rows = Vec::new();
	for i in 0..120 {
		game.frames(1);
		rows.push(game.row(i));
	}
	assert_eq!(game.text("return tostring(PZR_DOOR():IsOpen())"), "true", "the door opened");
	assert!(
		rows.iter().all(|row| row.performing.is_empty()),
		"the door's action sets no animation variable"
	);
	let acting_clip =
		|row: &&Row| row.tracks.iter().any(|t| t.0 >= 1 && t.3 > 0.001 && !t.1.contains("Turn"));
	assert!(!rows.iter().any(|row| acting_clip(&row)), "no clip above the legs but a turn");
}

/// The window of the stock's capture, on the west edge of (10725, 10266); its west side is the room.
const WINDOW_LUA: &str = r#"
function PZR_WINDOW()
	local objs = getCell():getGridSquare(10725, 10266, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoWindow") then return objs:get(i) end
	end
end
local w = PZR_WINDOW()
if w:IsOpen() then w:ToggleWindow(getSpecificPlayer(0)) end
w:setIsLocked(false) w:setPermaLocked(false)
"#;

/// The interact key at a window while the character eats: the window opens in the character's own window state, with no action clip of its own, and the
/// shipped queue starts the interrupted eating again afterwards, at the progress it had (spec action-animations AA-W1, AA-W2; the retrigger is not measured).
#[test]
fn the_interact_key_at_a_window_interrupts_the_eating_which_starts_again_afterwards() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(WINDOW_LUA);
	game.lua("local p = getSpecificPlayer(0) local it = p:getInventory():AddItem('Base.Apple') ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1))");
	let facing_east = HeldDirections {
		down: true,
		right: true,
		..HeldDirections::default()
	};
	game.frames_holding(4, facing_east, HeldGaitKeys::default());
	game.frames(20);
	let eating_before = game.row(0);
	assert!(
		eating_before.doing && eating_before.performing == "Eat",
		"the character eats before the key: {eating_before:?}"
	);
	let key = HeldGaitKeys {
		interact: true,
		..HeldGaitKeys::default()
	};
	let mut rows = Vec::new();
	for update in 0..260 {
		game.frames_holding(
			1,
			HeldDirections::default(),
			if update < 8 {
				key
			} else {
				HeldGaitKeys::default()
			},
		);
		rows.push(game.row(update));
	}
	assert_eq!(game.text("return tostring(PZR_WINDOW():IsOpen())"), "true", "the window opened");
	let interrupted_from =
		rows.iter().position(|row| row.performing != "Eat").expect("the eating was interrupted");
	let again_at = rows[interrupted_from..]
		.iter()
		.position(|row| row.doing && row.performing == "Eat")
		.map(|at| at + interrupted_from);
	let again_at = again_at.expect("the interrupted eating started again");
	let between = &rows[interrupted_from..again_at];
	assert!(
		between.iter().all(|row| row.performing.is_empty()),
		"no action animation variable while the window opens"
	);
	let own_clip = |row: &Row| {
		row.tracks.iter().any(|t| {
			t.0 >= 1
				&& t.1 != "Bob_IdleEating1Hand"
				&& !t.1.contains("Turn")
				&& t.3 > 0.001
				&& !t.1.to_ascii_lowercase().contains("window")
		})
	};
	assert!(!between.iter().any(own_clip), "no action clip of its own while the window opens");
	let progress = rows[again_at].progress.unwrap_or(0.0);
	assert!(
		progress >= eating_before.progress.unwrap_or(0.0),
		"it goes on from the progress it had: {progress}"
	);
}

/// An action queued while the character turns shows its node only once the turn is over (spec action-animations AA2: the actions sub-state is entered when
/// `IsPerformingAnAction` is true and `isTurning` is false). Not measured in the stock: the rule is the install's transition file as it reads.
#[test]
fn an_action_started_during_a_turn_shows_its_node_when_the_turn_is_over() {
	let Some(mut game) = started() else {
		return;
	};
	place(&mut game);
	game.lua("local p = getSpecificPlayer(0) p:setForwardDirection(Vector2.new(1, 0))");
	game.frames(30);
	let west = HeldDirections {
		up: true,
		left: true,
		..HeldDirections::default()
	};
	game.frames_holding(1, west, HeldGaitKeys::default());
	game.lua("local p = getSpecificPlayer(0) local it = p:getInventory():AddItem('Base.Apple') ISTimedActionQueue.add(ISEatFoodAction:new(p, it, 1))");
	let mut rows = Vec::new();
	for i in 0..90 {
		game.frames_holding(1, west, HeldGaitKeys::default());
		rows.push(game.row(i));
	}
	let eating_weight = |row: &Row| {
		row.tracks
			.iter()
			.filter(|t| t.0 >= 1 && t.1 == "Bob_IdleEating1Hand")
			.map(|t| t.3)
			.sum::<f64>()
	};
	assert!(rows.iter().any(|row| row.turning), "the character turns for a while");
	assert!(
		rows.iter()
			.filter(|row| row.turning)
			.all(|row| row.children.is_empty() || row.children.contains("turning")),
		"the turn state holds no actions state"
	);
	let first_shown =
		rows.iter().position(|row| eating_weight(row) > 0.001).expect("the eating node shows");
	assert!(!rows[first_shown].turning, "the node shows after the turn: {:?}", rows[first_shown]);
	assert!(
		rows[..first_shown].iter().any(|row| row.turning && row.doing),
		"the action ran while the character turned"
	);
}
