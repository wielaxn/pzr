//! The fence-vault stumble and the get-up for every gait and key set, per update (player-traversal TV28c; the stock's side is
//! `tests/oracle/traversal/stumble_keys.lua`). One trial: a run at a fence from 4.5 tiles away with the keys of one direction and one gait, then at
//! `at` updates after the vault's first update one more key goes down. The stumble is a random draw (the character is clumsy and obese): the start is
//! delayed until the draw is a stumble.
//!
//! `STUMBLE_OUT=DIR cargo test --release -p pz-animation --test stumble_get_up_keys stumble_probe` writes one log per trial for
//! `tools/parity/turning_audit/stumble_report.py`.

mod support;

use std::io::Write;
use std::path::PathBuf;

use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::placement::{Facing, Position};
use pz_animation::AnimationVariables;
use pz_core::local_config::oracle_install;
use pz_player::logic::keys::MoveKeys;
use pz_player::{BodyTurn, PlayerKeys, PlayerSpeedSource};
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};
use serde_json::{Value, json};
use support::player_game::{Game, game_in_world};
use support::traversal::place;

const SIDE: i32 = 100;
/// The line of the fence: a north-edge fence along this row, a west-edge fence down this column.
const FENCE_LINE: i32 = 30;
/// Where along the fence the runs cross it.
const CROSSING: f64 = 50.0;
/// How far from the fence the runs start, in tiles.
const LANE: f64 = 4.5;
const AFTER_CONTROL: usize = 80;
const CAP: usize = 800;
/// The start delays tried for one trial (each is another draw of the stumble).
const MAX_DELAYS: usize = 60;
const STUMBLY: [&str; 4] = ["base:clumsy", "base:obese", "base:veryunderweight", "base:overweight"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge {
	North,
	West,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gait {
	Walk,
	Run,
	Sprint,
	Sneak,
}

/// One more key goes down `at` updates after the vault starts.
#[derive(Clone, Copy, Debug)]
pub struct Added {
	pub key: char,
	pub at: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Spec {
	pub edge: Edge,
	/// The keys of the approach: `W` north-west, `WD` north, `D` north-east, `WA` west, `A` south-west.
	pub keys: &'static str,
	pub gait: Gait,
	pub added: Option<Added>,
}

fn fence_world(edge: Edge) -> FlatWorld {
	let (name, flags, properties): (&str, &[&str], &[&str]) = match edge {
		Edge::North => ("fence_n_0", &["collideN", "HoppableN", "transparentN"], &["HoppableN"]),
		Edge::West => ("fence_w_0", &["collideW", "HoppableW", "transparentW"], &["HoppableW"]),
	};
	let mut world =
		FlatWorld::new(flat_catalog(&[("floor_0", &["solidfloor"], &[]), (name, flags, properties)]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			let on_line = match edge {
				Edge::North => y == FENCE_LINE,
				Edge::West => x == FENCE_LINE,
			};
			if on_line {
				objects.push(FlatObject::plain(name));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

/// The world step of the keys of a direction: screen W is north-west.
fn step_of(keys: &str) -> (f64, f64) {
	match keys {
		"W" => (-1.0, -1.0),
		"WD" => (0.0, -1.0),
		"D" => (1.0, -1.0),
		"WA" => (-1.0, 0.0),
		"A" => (-1.0, 1.0),
		other => panic!("no direction {other}"),
	}
}

fn crossing_point(edge: Edge) -> (f64, f64) {
	match edge {
		Edge::North => (CROSSING, f64::from(FENCE_LINE)),
		Edge::West => (f64::from(FENCE_LINE), CROSSING),
	}
}

fn start_place(spec: &Spec) -> (f64, f64) {
	let (cx, cy) = crossing_point(spec.edge);
	let (dx, dy) = step_of(spec.keys);
	(cx - dx * LANE, cy - dy * LANE)
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Held {
	w: bool,
	a: bool,
	d: bool,
	run: bool,
	sprint: bool,
	sneak: bool,
}

impl Held {
	fn of(
		spec: &Spec,
		since: Option<usize>,
	) -> Held {
		let has = |letter: char| spec.keys.contains(letter);
		let added = |letter: char| {
			since.is_some_and(|s| spec.added.is_some_and(|a| a.key == letter && s >= a.at))
		};
		Held {
			w: has('W'),
			a: has('A') || added('A'),
			d: has('D') || added('D'),
			run: spec.gait == Gait::Run,
			sprint: spec.gait == Gait::Sprint,
			sneak: spec.gait == Gait::Sneak,
		}
	}

	fn letters(self) -> String {
		[(self.w, 'W'), (self.a, 'A'), (self.d, 'D'), (self.run, 'R'), (self.sprint, 'P'), (self.sneak, 'C')]
			.iter()
			.filter(|(on, _)| *on)
			.map(|(_, c)| *c)
			.collect()
	}
}

fn apply_keys(
	game: &mut Game,
	now: Held,
	before: Held,
) {
	let mut keys = game.runner.resources.write::<PlayerKeys>().expect("keys");
	keys.moves = MoveKeys {
		forward: now.w,
		backward: false,
		left: now.a,
		right: now.d,
	};
	keys.run = now.run;
	keys.sprint = now.sprint;
	keys.sneak = now.sneak;
	keys.run_presses += u32::from(now.run && !before.run);
	keys.sprint_presses += u32::from(now.sprint && !before.sprint);
	keys.sneak_presses += u32::from(now.sneak != before.sneak);
}

fn new_game(
	spec: &Spec,
	idle: usize,
) -> Option<Game> {
	if oracle_install().is_err() {
		return None;
	}
	let (dx, dy) = step_of(spec.keys);
	let facing = dy.atan2(dx);
	let mut game =
		game_in_world(PlayerSpeedSource::ClipTravel, facing, fence_world(spec.edge), |_| {})?;
	let (x, y) = start_place(spec);
	place(&mut game, (x, y, 0), facing);
	{
		let mut traits = game.runner.world.get::<&mut KnownTraits>(game.player).expect("traits");
		STUMBLY.iter().for_each(|name| {
			traits.add(name);
		});
	}
	for _ in 0..(60 + idle) {
		game.tick();
	}
	Some(game)
}

fn state_of(game: &Game) -> String {
	game.state().to_lowercase()
}

fn outcome_of(game: &Game) -> String {
	game.runner
		.world
		.get::<&AnimationVariables>(game.player)
		.expect("variables")
		.text("ClimbFenceOutcome")
		.to_owned()
}

fn is_down(state: &str) -> bool {
	matches!(
		state,
		"climbfence" | "getup" | "knockeddown" | "falling" | "onground" | "collide" | "climbwall"
	)
}

fn row(
	game: &Game,
	n: usize,
	since: Option<usize>,
	held: Held,
) -> Value {
	let position = game.runner.world.get::<&Position>(game.player).expect("position");
	let body = game.runner.world.get::<&BodyTurn>(game.player).expect("body").0.angle;
	let facing = game.runner.world.get::<&Facing>(game.player).expect("facing").0;
	let variables = game.runner.world.get::<&AnimationVariables>(game.player).expect("variables");
	let flag = |name: &str| variables.flag(name);
	json!({
		"n": n, "since": since, "keys": held.letters(), "state": game.state(), "pos": [position.x, position.y],
		"facing": facing, "body": body, "nodes": game.nodes(),
		"gq": flag("getUpQuick"), "gw": flag("getUpWalk"), "kd": flag("bKnockedDown"), "run": flag("isRunning"), "spr": flag("isSprinting"),
		"mov": flag("isMoving"), "turning": flag("isTurning"), "t90": flag("isTurning90"), "tar": flag("isTurningAround"), "pm": flag("pressedMovement"),
	})
}

/// What one trial saw: every update's row from the vault's start, and the control-back update.
pub struct Trial {
	pub rows: Vec<Value>,
	pub control_back: Option<usize>,
}

impl Trial {
	/// The number of updates the character spent in a state (rows are the state after the update).
	pub fn updates_in(
		&self,
		state: &str,
	) -> usize {
		self.rows.iter().filter(|r| r["state"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(state))).count()
	}

	/// The first and last `since` of a state.
	pub fn span(
		&self,
		state: &str,
	) -> Option<(usize, usize)> {
		let mut found = self
			.rows
			.iter()
			.filter(|r| r["state"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(state)))
			.filter_map(|r| r["since"].as_u64().map(|s| s as usize));
		let first = found.next()?;
		Some((first, found.next_back().unwrap_or(first)))
	}
}

/// Why a trial did not give a stumble.
#[derive(Debug)]
pub enum Miss {
	NoInstall,
	/// The character never entered the vault state.
	NoVault,
	/// The vault went over clean (or another outcome).
	Outcome(String),
}

/// Plays one trial from the start delay `idle`.
pub fn play(
	spec: &Spec,
	idle: usize,
) -> Result<Trial, Miss> {
	let mut game = new_game(spec, idle).ok_or(Miss::NoInstall)?;
	let mut before = Held::default();
	let mut rows = Vec::new();
	let mut started = None;
	let mut back_at = None;
	for tick in 0..CAP + 600 {
		let since = started.map(|s| tick - s);
		let now = Held::of(spec, since);
		apply_keys(&mut game, now, before);
		before = now;
		game.tick();
		let state = state_of(&game);
		if started.is_none() {
			if state == "climbfence" {
				let outcome = outcome_of(&game);
				if outcome != "fall" {
					return Err(Miss::Outcome(outcome));
				}
				started = Some(tick);
			} else if tick > 600 {
				return Err(Miss::NoVault);
			}
		}
		if let Some(first) = started {
			let since = tick - first;
			rows.push(row(&game, tick, Some(since), now));
			let added_at = spec.added.map_or(0, |a| a.at);
			if back_at.is_none() && since > 20 && since > added_at + 25 && !is_down(&state) {
				back_at = Some(since);
			}
			if back_at.is_some_and(|b| since >= b + AFTER_CONTROL) || since > CAP {
				break;
			}
		}
	}
	Ok(Trial { rows, control_back: back_at })
}

/// The first start delay that gives a stumble; the misses are printed when there is none.
pub fn stumble(spec: &Spec) -> Option<Trial> {
	let mut misses = Vec::new();
	for idle in 0..MAX_DELAYS {
		match play(spec, idle) {
			Ok(trial) => return Some(trial),
			Err(Miss::NoInstall) => return None,
			Err(Miss::NoVault) => {
				misses.push("novault".to_owned());
				break;
			}
			Err(miss) => misses.push(format!("{miss:?}")),
		}
	}
	eprintln!("{spec:?}: {}", misses.join(","));
	None
}

fn write_trial(
	dir: &PathBuf,
	tag: &str,
	trial: &Trial,
) {
	std::fs::create_dir_all(dir).expect("the folder");
	let mut file = std::fs::File::create(dir.join(format!("{tag}.jsonl"))).expect("the log");
	writeln!(file, "{}", json!({"kind": "header", "side": "ours", "scenario": tag, "control_back": trial.control_back})).expect("write");
	for row in &trial.rows {
		writeln!(file, "{row}").expect("write");
	}
}

fn gait_name(gait: Gait) -> &'static str {
	match gait {
		Gait::Walk => "walk",
		Gait::Run => "run",
		Gait::Sprint => "sprint",
		Gait::Sneak => "sneak",
	}
}

fn times(gait: Gait) -> &'static [usize] {
	match gait {
		Gait::Sprint => &[5, 60, 100, 135],
		_ => &[5, 30, 50],
	}
}

/// Writes the trials of `tests/oracle/traversal/stumble_keys.lua` sets `a` and `b` (the tags there are `<fence>_<gait>_<keys>[_A|D<at>]`, here the fence is `north`
/// or `west`).
#[test]
fn stumble_probe() {
	let Ok(out) = std::env::var("STUMBLE_OUT") else {
		return;
	};
	let out = PathBuf::from(out);
	let only = std::env::var("STUMBLE_ONLY").unwrap_or_default();
	let wanted = |tag: &str| tag.contains(&only);
	let gaits = [Gait::Walk, Gait::Run, Gait::Sprint, Gait::Sneak];
	for gait in gaits {
		for (edge, edge_name, keys) in [
			(Edge::North, "north", ["W", "WD", "D"].as_slice()),
			(Edge::West, "west", ["W", "WA", "A"].as_slice()),
		] {
			for keys in keys {
				let tag = format!("{edge_name}_{}_{keys}", gait_name(gait));
				if !wanted(&tag) {
					continue;
				}
				let spec = Spec { edge, keys, gait, added: None };
				if let Some(trial) = stumble(&spec) {
					write_trial(&out, &tag, &trial);
				}
			}
		}
		for &at in times(gait) {
			for key in ['A', 'D'] {
				let tag = format!("north_{}_W_{key}{at:03}", gait_name(gait));
				if !wanted(&tag) {
					continue;
				}
				let spec = Spec { edge: Edge::North, keys: "W", gait, added: Some(Added { key, at }) };
				if let Some(trial) = stumble(&spec) {
					write_trial(&out, &tag, &trial);
				}
			}
		}
	}
}

// ---- the gates: the stock's stumbles, `tests/oracle/traversal/stumble_keys.lua` set a (player-traversal TV28c) ----

/// What the stock measured for a stumble from a run and from a sprint, whatever keys were held (updates counted from the first update in the vault state):
/// the climb, the get-up, the update control returns, the tiles the get-up moved the character. Every key set gave these numbers.
struct StockStumble {
	climb: usize,
	get_up: usize,
	control_back: usize,
	travel: f64,
	/// The updates `isTurning` stays up after control returns for a 45 and a 90 degree turn.
	turn_45: usize,
	turn_90: usize,
	/// The degrees the facing and the body turned while the character was down, with the approach on W (the vault axis is a quarter turn off the keys).
	down_turn: (f64, f64),
}

const STOCK_RUN: StockStumble = StockStumble { climb: 38, get_up: 37, control_back: 75, travel: 0.98, turn_45: 16, turn_90: 32, down_turn: (45.0, 44.0) };
const STOCK_SPRINT: StockStumble = StockStumble { climb: 120, get_up: 37, control_back: 157, travel: 0.55, turn_45: 18, turn_90: 34, down_turn: (45.0, 45.0) };
/// Ours is one update short in the climb and so in the control back (the vault clip's end is seen one update early: QUESTIONS `sim.player.vault.climb.001`).
const COUNT_TOLERANCE: usize = 2;
const DEGREES_TOLERANCE: f64 = 2.0;

fn stock_of(gait: Gait) -> &'static StockStumble {
	if gait == Gait::Sprint { &STOCK_SPRINT } else { &STOCK_RUN }
}

fn control_back_of(trial: &Trial) -> usize {
	let last_down = trial
		.rows
		.iter()
		.filter(|r| r["state"].as_str().is_some_and(|s| is_down(&s.to_lowercase())))
		.filter_map(|r| r["since"].as_u64())
		.max()
		.unwrap_or(0);
	last_down as usize + 1
}

/// The updates `isTurning` stays up in the turn that starts within `TURN_STARTS_WITHIN` updates of control returning (the stock's starts one update after).
fn turning_after_control(trial: &Trial) -> usize {
	let back = control_back_of(trial);
	trial
		.rows
		.iter()
		.filter(|r| r["since"].as_u64().is_some_and(|s| s as usize >= back))
		.skip_while(|r| !r["turning"].as_bool().unwrap_or(false) && r["since"].as_u64().is_some_and(|s| (s as usize) < back + TURN_STARTS_WITHIN))
		.take_while(|r| r["turning"].as_bool().unwrap_or(false))
		.count()
}

const TURN_STARTS_WITHIN: usize = 5;

/// The sum of the steps of the facing and of the body angle, in degrees, over the updates the character is down.
fn turned_while_down(trial: &Trial) -> (f64, f64) {
	let back = control_back_of(trial);
	let step = |key: &str| {
		trial
			.rows
			.windows(2)
			.filter(|pair| pair[1]["since"].as_u64().is_some_and(|s| (s as usize) < back))
			.map(|pair| {
				let delta = (pair[1][key].as_f64().unwrap_or(0.0) - pair[0][key].as_f64().unwrap_or(0.0)).to_degrees();
				(delta + 180.0).rem_euclid(360.0) - 180.0
			})
			.map(f64::abs)
			.sum::<f64>()
	};
	(step("facing"), step("body"))
}

fn run_case(
	gait: Gait,
	keys: &'static str,
	added: Option<Added>,
) -> Option<Trial> {
	run_case_at(Edge::North, gait, keys, added)
}

fn run_case_at(
	edge: Edge,
	gait: Gait,
	keys: &'static str,
	added: Option<Added>,
) -> Option<Trial> {
	if oracle_install().is_err() {
		return None;
	}
	let trial = stumble(&Spec { edge, keys, gait, added });
	assert!(trial.is_some(), "no stumble for {gait:?} {keys} {added:?}");
	trial
}

fn times_of(gait: Gait) -> &'static [usize] {
	if gait == Gait::Sprint { &[5, 60, 100, 135] } else { &[5, 30, 50] }
}

#[test]
fn a_stumble_takes_the_same_updates_whatever_keys_are_held() {
	for gait in [Gait::Run, Gait::Sprint] {
		let stock = stock_of(gait);
		let mut cases: Vec<(&'static str, Option<Added>)> = vec![("W", None), ("WD", None), ("D", None)];
		for &at in times_of(gait) {
			cases.push(("W", Some(Added { key: 'A', at })));
			cases.push(("W", Some(Added { key: 'D', at })));
		}
		for (keys, added) in cases {
			let Some(trial) = run_case(gait, keys, added) else {
				return;
			};
			let label = format!("{gait:?} {keys} {added:?}");
			assert!(trial.updates_in("climbfence").abs_diff(stock.climb) <= COUNT_TOLERANCE, "climb: {label}");
			assert!(trial.updates_in("getup").abs_diff(stock.get_up) <= 1, "get-up: {label}");
			assert!(control_back_of(&trial).abs_diff(stock.control_back) <= COUNT_TOLERANCE, "control back: {label}");
			let (from, to) = trial.span("getup").expect("a get-up");
			let (a, b) = (&trial.rows[from - first_since(&trial)]["pos"], &trial.rows[to - first_since(&trial)]["pos"]);
			let travel = (a[0].as_f64().unwrap() - b[0].as_f64().unwrap()).hypot(a[1].as_f64().unwrap() - b[1].as_f64().unwrap());
			assert!((travel - stock.travel).abs() <= 0.1, "travel {travel:.2}: {label}");
		}
	}
}

fn first_since(trial: &Trial) -> usize {
	trial.rows[0]["since"].as_u64().unwrap_or(0) as usize
}

/// The facing and the body are frozen in the knocked-down, get-up and lying states: a key pressed while the character is down turns nothing, only the vault
/// axis does (the stock's 45 degrees for the keys one eighth turn off it).
#[test]
fn a_key_pressed_while_down_turns_neither_the_facing_nor_the_body() {
	for gait in [Gait::Run, Gait::Sprint] {
		let stock = stock_of(gait);
		for &at in times_of(gait) {
			for key in ['A', 'D'] {
				let Some(trial) = run_case(gait, "W", Some(Added { key, at })) else {
					return;
				};
				let (face, body) = turned_while_down(&trial);
				assert!((face - stock.down_turn.0).abs() <= DEGREES_TOLERANCE, "facing {face:.0} for {gait:?} {key} at {at}");
				assert!((body - stock.down_turn.1).abs() <= DEGREES_TOLERANCE, "body {body:.0} for {gait:?} {key} at {at}");
			}
		}
		let Some(along) = run_case(gait, "WD", None) else {
			return;
		};
		assert!(turned_while_down(&along).0 < 1.0 && turned_while_down(&along).1 < 1.0, "the keys along the vault axis turn nothing");
	}
}

/// The turn the held keys ask for is played once control returns: `isTurning` stays up 16 updates (run; 18 for a sprint) for a 45 degree turn, twice that for
/// 90 degrees, and not at all when the keys point along the vault axis (the owner's report: W alone turns after the get-up, W with D does not).
#[test]
fn the_turn_the_keys_ask_for_is_played_after_the_get_up() {
	for gait in [Gait::Run, Gait::Sprint] {
		let stock = stock_of(gait);
		let Some(w_alone) = run_case(gait, "W", None) else {
			return;
		};
		assert!(turning_after_control(&w_alone).abs_diff(stock.turn_45) <= COUNT_TOLERANCE, "W alone: {}", turning_after_control(&w_alone));
		let Some(w_d) = run_case(gait, "W", Some(Added { key: 'D', at: 5 })) else {
			return;
		};
		assert_eq!(turning_after_control(&w_d), 0, "W with D points along the vault axis");
		let Some(w_a) = run_case(gait, "W", Some(Added { key: 'A', at: 5 })) else {
			return;
		};
		assert!(turning_after_control(&w_a).abs_diff(stock.turn_90) <= 3, "W with A: {}", turning_after_control(&w_a));
	}
}

/// The same at a fence whose edge is on the west (the stock's `lowwoodW`): the keys along the vault axis are W with A, and W alone or A alone are a 45 degree turn off it.
#[test]
fn a_stumble_at_a_west_edge_fence_gets_up_the_same_way() {
	for gait in [Gait::Run, Gait::Sprint] {
		let stock = stock_of(gait);
		for (keys, turn) in [("W", stock.turn_45), ("A", stock.turn_45), ("WA", 0)] {
			let Some(trial) = run_case_at(Edge::West, gait, keys, None) else {
				return;
			};
			let label = format!("{gait:?} {keys}");
			assert!(trial.updates_in("climbfence").abs_diff(stock.climb) <= COUNT_TOLERANCE, "climb: {label}");
			assert!(trial.updates_in("getup").abs_diff(stock.get_up) <= 1, "get-up: {label}");
			assert!(turning_after_control(&trial).abs_diff(turn) <= COUNT_TOLERANCE, "turn after control {}: {label}", turning_after_control(&trial));
		}
	}
}
