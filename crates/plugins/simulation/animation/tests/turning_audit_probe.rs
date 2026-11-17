//! Probe of the turning audit (docs/parity/turning-audit.md), not a gate: it plays key scripts and fall cases in the in-process player game and writes
//! one log per run for `tools/parity/turning_audit/analyse.py` and `fall_report.py`. Both tests do nothing unless their variable is set.
//!
//! `TURNAUDIT_SCRIPTS=DIR TURNAUDIT_OUT=DIR` plays every `*.jsonl` key script of `DIR` (the format of tools/parity/player_motion/scripts.py, the head's
//! `load` N puts the character at heavy-load level N by axes in its inventory) on a flat floor and writes `<out>/<name>.jsonl`.
//! `TURNAUDIT_FALLS=hard|light|stumble|loaded TURNAUDIT_OUT=DIR` plays the fall cases of `tests/oracle/traversal/fall_keychange.lua` (the same tags).

mod support;

use std::io::Write;
use std::path::{Path, PathBuf};

use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_actors::placement::{Facing, Position};
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_animation::{AnimationVariables, Animator};
use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::ItemStore;
use pz_player::logic::keys::MoveKeys;
use pz_player::{BodyTurn, PlayerKeys, PlayerSpeedSource};
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};
use serde_json::{Value, json};
use support::player_game::{Game, game_in_world};
use support::traversal::{airborne, place, release_at};

const SIDE: i32 = 100;
const FENCE_X: i32 = 30;
const SETTLE_DEFAULT: usize = 60;
/// The share of the carrying limit each heavy-load level asks for (levels step at 1, 1.25, 1.5 and 1.75 times the limit).
const LOAD_SHARE: [f32; 5] = [0.0, 1.02, 1.27, 1.52, 1.77];

fn floor_world(with_fence: bool) -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("fence_w_0", &["collideW", "HoppableW", "transparentW"], &["HoppableW"]),
	]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if with_fence && x == FENCE_X {
				objects.push(FlatObject::plain("fence_w_0"));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

fn new_game(
	with_fence: bool,
	at: (f64, f64),
	facing: f64,
) -> Option<Game> {
	if oracle_install().is_err() {
		return None;
	}
	let mut game =
		game_in_world(PlayerSpeedSource::ClipTravel, facing, floor_world(with_fence), |_| {})?;
	place(&mut game, (at.0, at.1, 0), facing);
	Some(game)
}

/// Puts axes into the player's inventory until the carried weight reaches the share of the limit that heavy-load `level` asks for.
fn load_to(
	game: &mut Game,
	level: usize,
) {
	if level == 0 {
		return;
	}
	// the carrying limit is set by the first update
	game.tick();
	let install = oracle_install().expect("an install");
	let scripts = ItemEnvironment::load_install(&install).expect("the item scripts");
	let inventory =
		game.runner.world.get::<&pz_actors::Inventory>(game.player).expect("inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("items");
	// axes (3 units each) while one more fits under the wanted weight, then pencils (0.1 each): the level is reached with no overshoot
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

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Held {
	w: bool,
	a: bool,
	s: bool,
	d: bool,
	run: bool,
	sprint: bool,
	sneak: bool,
}

impl Held {
	fn from_letters(letters: &str) -> Held {
		let has = |c: char| letters.contains(c);
		Held {
			w: has('W'),
			a: has('A'),
			s: has('S'),
			d: has('D'),
			run: has('R'),
			sprint: has('P'),
			sneak: has('C'),
		}
	}

	fn letters(self) -> String {
		let mut text = String::new();
		for (on, c) in [
			(self.w, 'W'),
			(self.a, 'A'),
			(self.s, 'S'),
			(self.d, 'D'),
			(self.run, 'R'),
			(self.sprint, 'P'),
			(self.sneak, 'C'),
		] {
			if on {
				text.push(c);
			}
		}
		text
	}
}

/// Sets the keys of the next update as the client's script runner does: a rising edge of run or sprint is a press, either edge of sneak is a press.
fn apply_keys(
	game: &mut Game,
	now: Held,
	before: Held,
) {
	let mut keys = game.runner.resources.write::<PlayerKeys>().expect("keys");
	keys.moves = MoveKeys {
		forward: now.w,
		backward: now.s,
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

fn nodes_json(game: &Game) -> Value {
	let animator = game.runner.world.get::<&Animator>(game.player).expect("animator");
	let layers: Vec<Value> = animator
		.layers
		.iter()
		.map(|layer| {
			let nodes: Vec<Value> = layer
				.nodes
				.iter()
				.map(|live| json!({"name": live.name, "weight": live.weight(), "leaving": live.leaving, "tracks": []}))
				.collect();
			json!({"nodes": nodes})
		})
		.collect();
	Value::Array(layers)
}

fn line(
	game: &Game,
	n: usize,
	keys: Held,
) -> Value {
	let position = game.runner.world.get::<&Position>(game.player).expect("position");
	let body = game.runner.world.get::<&BodyTurn>(game.player).expect("body").0.angle;
	let facing = game.runner.world.get::<&Facing>(game.player).expect("facing").0;
	let variables = game.runner.world.get::<&AnimationVariables>(game.player).expect("variables");
	let heavy = game
		.runner
		.world
		.get::<&Moodles>(game.player)
		.map_or(0, |moodles| moodles.level(MoodleType::HeavyLoad));
	let flag = |name: &str| if variables.flag(name) { "true" } else { "false" };
	json!({
		"kind": "update", "side": "ours-probe", "n": n, "keys": keys.letters(), "pos": [position.x, position.y, position.level],
		"facing": facing, "body": body, "state": game.state(), "hvl": heavy, "air": airborne(game),
		"anim": {"layers": nodes_json(game), "vars": {
			"isTurning": flag("isTurning"), "isTurning90": flag("isTurning90"), "isTurningAround": flag("isTurningAround"),
			"WalkSpeed": variables.number("WalkSpeed"), "RunSpeed": variables.number("RunSpeed"), "isRunning": flag("isRunning"), "isSprinting": flag("isSprinting")
		}}
	})
}

fn write_log(
	path: &Path,
	header: Value,
	rows: &[Value],
) {
	std::fs::create_dir_all(path.parent().expect("a folder")).expect("the folder");
	let mut file = std::fs::File::create(path).expect("the log");
	writeln!(file, "{header}").expect("write");
	for row in rows {
		writeln!(file, "{row}").expect("write");
	}
}

fn out_dir() -> Option<PathBuf> {
	std::env::var("TURNAUDIT_OUT").ok().map(PathBuf::from)
}

fn read_script(path: &Path) -> (Value, Vec<(i64, String)>) {
	let text = std::fs::read_to_string(path).expect("the script");
	let mut lines = text.lines().filter(|l| !l.trim().is_empty());
	let head: Value = serde_json::from_str(lines.next().expect("a head")).expect("head json");
	let changes = lines
		.map(|l| serde_json::from_str::<Value>(l).expect("json"))
		.filter(|v| v.get("keys").is_some())
		.map(|v| (v["u"].as_i64().expect("u"), v["keys"].as_str().expect("keys").to_owned()))
		.collect();
	(head, changes)
}

fn keys_at(
	changes: &[(i64, String)],
	update: i64,
) -> Held {
	let mut letters = "";
	for (u, keys) in changes {
		if *u <= update {
			letters = keys;
		}
	}
	Held::from_letters(letters)
}

#[test]
fn turning_audit_scripts() {
	let (Ok(scripts), Some(out)) = (std::env::var("TURNAUDIT_SCRIPTS"), out_dir()) else {
		return;
	};
	let mut files: Vec<PathBuf> = Vec::new();
	let mut stack = vec![PathBuf::from(scripts)];
	while let Some(dir) = stack.pop() {
		for entry in std::fs::read_dir(&dir).expect("the folder").flatten() {
			let path = entry.path();
			if path.is_dir() {
				stack.push(path);
			} else if path.extension().is_some_and(|e| e == "jsonl") {
				files.push(path);
			}
		}
	}
	files.sort();
	let only = std::env::var("TURNAUDIT_PREFIX").unwrap_or_default();
	for file in files {
		let (head, changes) = read_script(&file);
		let name = head["name"].as_str().expect("name").to_owned();
		if !name.starts_with(&only) {
			continue;
		}
		let settle = head["settle"].as_u64().map_or(SETTLE_DEFAULT, |s| s as usize);
		let updates = head["updates"].as_i64().expect("updates");
		let level = head["load"].as_u64().unwrap_or(0) as usize;
		let Some(mut game) = new_game(false, (50.5, 50.5), std::f64::consts::FRAC_PI_4) else {
			return;
		};
		load_to(&mut game, level);
		let mut rows = Vec::new();
		let mut before = Held::default();
		for tick in 0..(settle as i64 + updates) {
			let update = tick - settle as i64;
			let now = if update < 0 { Held::default() } else { keys_at(&changes, update) };
			apply_keys(&mut game, now, before);
			before = now;
			game.tick();
			rows.push(line(&game, tick as usize + 1, now));
		}
		let header = json!({"kind": "header", "format": "pzr-position-log/1", "side": "ours-probe", "scenario": name, "settle": settle, "updates": updates, "load": level});
		write_log(&out.join(format!("{name}.jsonl")), header, &rows);
	}
}

// ---- falls ----

const FALL_PATTERNS: [&str; 8] =
	["hold", "rev", "quarter", "diag", "gaitoff", "swap", "relpress", "tap"];
const AFTER_CONTROL: usize = 60;
const CAP: usize = 700;

/// The key events of a pattern at update `t` after the fall starts: (since, letters held from then on) for the base keys D and the gait.
fn pattern_keys(
	pattern: &str,
	t: usize,
	gait: char,
	since: usize,
) -> Held {
	let base = |extra: &str, gait_on: bool| {
		let mut letters = String::from(extra);
		if gait_on {
			letters.push(gait);
		}
		Held::from_letters(&letters)
	};
	match pattern {
		"hold" => base("D", true),
		"rev" => base(if since >= t { "A" } else { "D" }, true),
		"quarter" => base(if since >= t { "W" } else { "D" }, true),
		"diag" => base(if since >= t { "DS" } else { "D" }, true),
		"gaitoff" => base("D", since < t),
		"swap" => {
			let mut h = base("D", false);
			if since < t {
				h.sprint = true;
			} else {
				h.run = true;
			}
			h
		}
		"relpress" => {
			if since >= t && since < t + 20 {
				Held::default()
			} else {
				base("D", true)
			}
		}
		"tap" => {
			if since >= t && since < t + 3 {
				base("", true)
			} else {
				base("D", true)
			}
		}
		_ => base("D", true),
	}
}

fn is_down(state: &str) -> bool {
	matches!(
		state,
		"climbfence" | "getup" | "knockeddown" | "falling" | "onground" | "collide" | "climbwall"
	)
}

/// One fall trial; the rows are from the update before the drop (since = 0). Returns None when `stumble` and the vault was not a stumble.
fn fall_trial(
	mode: &str,
	gait: char,
	pattern: &str,
	t: usize,
	level: usize,
	idle_delay: usize,
) -> Option<Vec<Value>> {
	let stumble = mode == "stumble";
	let mut game = if stumble {
		new_game(true, (12.5, 62.5), 0.0)?
	} else {
		new_game(false, (20.5, 80.5), 0.0)?
	};
	if stumble {
		let mut traits = game.runner.world.get::<&mut KnownTraits>(game.player).expect("traits");
		["base:clumsy", "base:obese", "base:veryunderweight", "base:overweight"].iter().for_each(|n| {
			traits.add(n);
		});
	}
	load_to(&mut game, level);
	for _ in 0..(60 + idle_delay) {
		game.tick();
	}
	let mut before = Held::default();
	let mut rows = Vec::new();
	let mut start_tick: Option<usize> = None;
	let mut tick = 0usize;
	let height = if mode == "light" { 1.0 } else { 1.6 };
	let mut back_at: Option<usize> = None;
	let base = pattern_keys("hold", 0, gait, 0);
	apply_keys(&mut game, base, before);
	before = base;
	if !stumble {
		for _ in 0..40 {
			game.tick();
		}
		release_at(&mut game, height);
		start_tick = Some(0);
	}
	while tick < CAP {
		// the vault's start sets the zero of a stumble
		if stumble && start_tick.is_none() {
			let state = game.state().to_lowercase();
			if state == "climbfence" {
				let variables = game.runner.world.get::<&AnimationVariables>(game.player).expect("v");
				if variables.text("ClimbFenceOutcome") != "fall" {
					return None;
				}
				start_tick = Some(tick);
			} else if tick > 500 {
				return None;
			}
		}
		let since = start_tick.map_or(0, |s| tick - s);
		let now = if start_tick.is_some() { pattern_keys(pattern, t, gait, since) } else { base };
		apply_keys(&mut game, now, before);
		before = now;
		game.tick();
		let mut row = line(&game, tick + 1, now);
		row["since"] = json!(since);
		row["started"] = json!(start_tick.is_some());
		let state = game.state().to_lowercase();
		rows.push(row);
		if start_tick.is_some() && back_at.is_none() && since > 20 && since > t + 25 && !is_down(&state) && !airborne(&game) {
			back_at = Some(tick);
		}
		if back_at.is_some_and(|b| tick >= b + AFTER_CONTROL) {
			break;
		}
		tick += 1;
	}
	Some(rows)
}

#[test]
fn turning_audit_falls() {
	let (Ok(set), Some(out)) = (std::env::var("TURNAUDIT_FALLS"), out_dir()) else {
		return;
	};
	let gaits = [('R', "run"), ('P', "sprint")];
	let write = |tag: String, mode: &str, level: usize, rows: Vec<Value>| {
		let header = json!({"kind": "header", "side": "ours-probe", "scenario": tag, "mode": mode, "load": level});
		write_log(&out.join(format!("{tag}.jsonl")), header, &rows);
	};
	if set == "hard" || set == "all" {
		for (g, gname) in gaits {
			for pattern in FALL_PATTERNS {
				if pattern == "swap" && gname != "sprint" {
					continue;
				}
				for t in [5, 25, 45, 60, 80, 110, 150] {
					if pattern == "hold" && t != 5 {
						continue;
					}
					if let Some(rows) = fall_trial("hard", g, pattern, t, 0, 0) {
						write(format!("hard_{gname}_{pattern}_t{t:03}"), "hard", 0, rows);
					}
				}
			}
		}
	}
	if set == "light" || set == "all" {
		for pattern in FALL_PATTERNS {
			for t in [5, 15, 30] {
				if pattern == "hold" && t != 5 {
					continue;
				}
				if let Some(rows) = fall_trial("light", 'P', pattern, t, 0, 0) {
					write(format!("light_sprint_{pattern}_t{t:03}"), "light", 0, rows);
				}
			}
		}
	}
	if set == "loaded" || set == "all" {
		for level in [2, 4] {
			for (g, gname) in gaits {
				for pattern in ["hold", "rev", "quarter", "relpress"] {
					for t in [5, 45, 110] {
						if pattern == "hold" && t != 5 {
							continue;
						}
						if let Some(rows) = fall_trial("hard", g, pattern, t, level, 0) {
							write(format!("ldfall{level}_{gname}_{pattern}_t{t:03}"), "hard", level, rows);
						}
					}
				}
			}
		}
	}
	if set == "stumble" || set == "all" {
		for level in [0, 3] {
			for (g, gname) in [('P', "sprint"), ('R', "run")] {
				for pattern in ["hold", "rev", "quarter", "diag", "relpress", "tap"] {
					let offsets: &[usize] = if pattern == "hold" { &[5] } else { &[10, 40] };
					for &t in offsets {
						let kept = (0..80).find_map(|idle| fall_trial("stumble", g, pattern, t, level, idle));
						if let Some(rows) = kept {
							let ld = if level > 0 { format!("_ld{level}") } else { String::new() };
							write(format!("stumble{ld}_{gname}_{pattern}_t{t:03}"), "stumble", level, rows);
						} else {
							eprintln!("no stumble for {gname} {pattern} {t} load {level}");
						}
					}
				}
			}
		}
	}
}
