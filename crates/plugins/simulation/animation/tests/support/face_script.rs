//! The key and pointer scripts of the stock's face probe (`tests/oracle/motion/cone_face.lua`) played on our engine, and their comparison with the
//! stock's own pose (the java agent's trace) update by update.
//!
//! The stock's script waits for an acknowledgement of every key it sends, so the update a key takes effect at is not a fixed number of waits after
//! the case begins; the inputs of our run are placed by what the stock logged: the update its keyed forward direction changed to the key's, where the
//! player started to move, where its aim flag went on and off, and the pointer's world direction it logged every update.

#![allow(dead_code)]

use pz_actors::placement::{Facing, Position};
use pz_animation::logic::maximum_twist::maximum_twist;
use pz_animation::{AnimationKind, AnimationLibrary, Animator, TorsoTwist};
use pz_player::{BodyTurn, PlayerAim, player_movement};
use pz_probe_kit::cone_face::{StockCase, StockPose, StockUpdate};

use crate::support::player_game::Game;

/// The place and facing the probe's `begin` stands the player at (`tpHold(centre, ...)`), then waits 120 updates: our floor's square.
pub const START: (f64, f64) = (40.5, 40.5);
pub const SETTLE_UPDATES: usize = 120;
const AIM_DISTANCE: f64 = 400.0;
const POINTER_SHIFT: u64 = 1;
const AIM_SHIFT: u64 = 2;
/// The updates a key's release is logged after it took effect (the script's key calls each wait for an acknowledgement).
const RELEASE_BEFORE_END: u64 = 3;
const RELEASE_AFTER_SWITCH: u64 = 2;
/// A forward direction within this many degrees of a key's world direction is that key's.
const SAME_DIRECTION_DEGREES: f64 = 1.0;
/// The player has moved when its place changed by more than this between two updates.
const MOVED: f64 = 1e-4;

/// What our run is given before one update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TickInput {
	pub keys: &'static str,
	pub run: bool,
	pub sprint: bool,
	pub aim_held: bool,
	pub aim_degrees: Option<f64>,
}

const DIRECTIONS: [(&str, f64); 8] = [
	("E", 0.0),
	("SE", 45.0),
	("S", 90.0),
	("SW", 135.0),
	("W", 180.0),
	("NW", 225.0),
	("N", 270.0),
	("NE", 315.0),
];

pub fn wrap(degrees: f64) -> f64 {
	(degrees + 180.0).rem_euclid(360.0) - 180.0
}

/// A key interval of the script: from the first update up to (not including) the last. `keys` is the compass the keys give; `None` follows the
/// stock's keyed forward direction (a key pair is pressed one key at a time, so the direction passes through the first key's).
struct Hold {
	keys: Option<&'static str>,
	from: u64,
	to: u64,
}

struct Gait {
	run: bool,
	sprint: bool,
}

fn gait_of(name: &str) -> Gait {
	Gait {
		run: name == "run",
		sprint: name == "sprint",
	}
}

fn first_update_with(
	case: &StockCase,
	after: u64,
	test: impl Fn(&StockUpdate) -> bool,
) -> Option<u64> {
	case.updates.range(after + 1..).find(|(_, update)| test(update)).map(|(n, _)| *n)
}

/// The update the player first moved in: its place changed between this update and the next.
fn first_move(case: &StockCase) -> Option<u64> {
	let places: Vec<_> = case.updates.iter().map(|(n, update)| (*n, update.place)).collect();
	places.windows(2).find_map(|pair| {
		let moved = (pair[1].1.0 - pair[0].1.0).hypot(pair[1].1.1 - pair[0].1.1) > MOVED;
		moved.then_some(pair[0].0)
	})
}

/// The first update after `after` where the keyed forward direction differs from what it was at `after`.
fn direction_changed(
	case: &StockCase,
	after: u64,
) -> Option<u64> {
	let before = case.updates.get(&after)?.forward?;
	first_update_with(case, after, |update| {
		update.forward.is_some_and(|f| wrap(f - before).abs() > SAME_DIRECTION_DEGREES)
	})
}

/// The key intervals of a case, by the tag's name.
fn holds_of(
	tag: &str,
	case: &StockCase,
) -> (Vec<Hold>, Gait) {
	let n0 = case.first_update();
	let end = case.event("end").unwrap_or(n0);
	let parts: Vec<&str> = tag.split('_').collect();
	let released = end.saturating_sub(RELEASE_BEFORE_END);
	match parts[0] {
		"turn" => {
			let gait = parts[1];
			let switch = case.event("switch").expect("a switch");
			let first = direction_changed(case, n0)
				.or_else(|| first_move(case))
				.expect("the first key took effect")
				.saturating_sub(1);
			let holds = if gait == "stand" {
				let released_first = switch + RELEASE_AFTER_SWITCH;
				let second =
					direction_changed(case, released_first).expect("the second key took effect");
				vec![
					Hold {
						keys: None,
						from: first,
						to: released_first,
					},
					Hold {
						keys: None,
						from: second.saturating_sub(1),
						to: released,
					},
				]
			} else {
				vec![Hold {
					keys: None,
					from: first,
					to: released,
				}]
			};
			(holds, gait_of(gait))
		}
		"aimseq" => match parts[1] {
			"stand" => (Vec::new(), gait_of("stand")),
			gait => {
				let from = first_move(case).expect("the player moved");
				let back = case.event("keys_back").expect("keys back");
				let holds = vec![
					Hold {
						keys: Some("NE"),
						from,
						to: back.saturating_sub(1),
					},
					Hold {
						keys: Some("SW"),
						from: back.saturating_sub(1),
						to: released,
					},
				];
				(holds, gait_of(gait))
			}
		},
		"circ" | "rel" | "relearly" => {
			let gait = parts[1];
			if gait == "stand" {
				return (Vec::new(), gait_of("stand"));
			}
			let keys = if tag.ends_with("ccw") {
				"SW"
			} else {
				"NE"
			};
			let from = first_move(case).expect("the player moved");
			(
				vec![Hold {
					keys: Some(keys),
					from,
					to: released,
				}],
				gait_of(gait),
			)
		}
		other => panic!("no script for {other}"),
	}
}

/// The compass key pair nearest the forward direction the stock logged, when it is one of the eight.
fn compass_of_forward(forward: Option<f64>) -> &'static str {
	let Some(forward) = forward else {
		return "";
	};
	DIRECTIONS
		.iter()
		.find(|(_, degrees)| wrap(forward - degrees).abs() < SAME_DIRECTION_DEGREES)
		.map_or("", |(name, _)| name)
}

/// The inputs of every update of the case, from its first: tick `k` is the update `n0 + k`.
pub fn script_of(
	tag: &str,
	case: &StockCase,
) -> Vec<TickInput> {
	let n0 = case.first_update();
	let last = *case.updates.keys().last().expect("updates");
	let (holds, gait) = holds_of(tag, case);
	let mut pointer = None;
	(n0..=last)
		.map(|n| {
			// What the stock logs at the start of update n + 1 is what update n worked with.
			let seen = case.updates.get(&(n + 1));
			let pointed = case.updates.get(&(n + POINTER_SHIFT));
			pointer = pointed.and_then(|update| update.aim).or(pointer);
			let hold = holds.iter().find(|hold| (hold.from..hold.to).contains(&n));
			TickInput {
				keys: hold.map_or("", |hold| match hold.keys {
					Some(keys) => keys,
					None => compass_of_forward(seen.and_then(|update| update.forward)),
				}),
				run: gait.run,
				sprint: gait.sprint,
				aim_held: case.updates.get(&(n + AIM_SHIFT)).is_some_and(|update| update.aiming),
				aim_degrees: pointer,
			}
		})
		.collect()
}

/// Our angles after one update, in degrees: body, twist, the maximum twist the nodes give, and the look (body plus twist).
#[derive(Debug, Clone, Copy)]
pub struct OurPose {
	pub body: f64,
	pub twist: f64,
	pub maximum: f64,
}

impl OurPose {
	pub fn look(&self) -> f64 {
		self.body + self.twist
	}
}

/// The first pose of a case: the stock's `begin` stands the player on the same square and keeps the facing and the twist the case before it left.
pub fn initial_pose(case: &StockCase) -> StockPose {
	case.updates.values().find_map(|update| update.pose).expect("a pose")
}

/// Puts the player where the probe's `begin` does and lets it settle, without sampling.
pub fn begin(
	game: &mut Game,
	first: StockPose,
) {
	let facing = first.body.to_radians();
	{
		let mut position = game.runner.world.get::<&mut Position>(game.player).expect("a position");
		position.x = START.0;
		position.y = START.1;
	}
	game.runner.world.insert(game.player, player_movement(facing)).expect("the player");
	game.keys("", false, false);
	game.runner.world.get::<&mut Facing>(game.player).expect("a facing").0 =
		first.wanted.to_radians();
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim::default();
	*game.runner.world.get::<&mut TorsoTwist>(game.player).expect("a twist") = TorsoTwist {
		target: first.twist.to_radians() as f32,
		twist: first.twist.to_radians() as f32,
		shoulder: first.shoulder_twist.to_radians() as f32,
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
}

pub fn apply(
	game: &mut Game,
	input: &TickInput,
) {
	game.keys(input.keys, input.run, input.sprint);
	let point = input.aim_degrees.map(|degrees| {
		let place = game.place();
		let radians = degrees.to_radians();
		(place.0 + radians.cos() * AIM_DISTANCE, place.1 + radians.sin() * AIM_DISTANCE)
	});
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: input.aim_held,
		point,
		..PlayerAim::default()
	};
}

pub fn pose_of(game: &Game) -> OurPose {
	let world = &game.runner.world;
	let body = world.get::<&BodyTurn>(game.player).expect("a body").0.angle.to_degrees();
	let twist =
		f64::from(world.get::<&TorsoTwist>(game.player).expect("a twist").twist).to_degrees();
	let kind = world.get::<&AnimationKind>(game.player).expect("a kind");
	let library = game.runner.resources.read::<AnimationLibrary>().expect("the library");
	let animator = world.get::<&Animator>(game.player).expect("an animator");
	let maximum = library
		.kind(&kind.0)
		.map_or(f64::NAN, |kind| f64::from(maximum_twist(&animator.layers, kind)).to_degrees());
	OurPose {
		body,
		twist,
		maximum,
	}
}

/// Plays a case on a game: our pose after the update that the stock's pose "at n + 1" belongs to, for the updates of the case.
pub fn play(
	game: &mut Game,
	tag: &str,
	case: &StockCase,
) -> Vec<(u64, OurPose)> {
	play_watched(game, tag, case, |_, _| {})
}

/// [`play`], with `watch` called after every update with the update's index in the case and the game.
pub fn play_watched(
	game: &mut Game,
	tag: &str,
	case: &StockCase,
	mut watch: impl FnMut(usize, &Game),
) -> Vec<(u64, OurPose)> {
	begin(game, initial_pose(case));
	let n0 = case.first_update();
	script_of(tag, case)
		.iter()
		.enumerate()
		.map(|(k, input)| {
			apply(game, input);
			game.tick();
			watch(k, game);
			(n0 + k as u64 + 1, pose_of(game))
		})
		.collect()
}

/// A statistic over the updates both sides have.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rms {
	sum: f64,
	count: usize,
}

impl Rms {
	pub fn add(
		&mut self,
		difference: f64,
	) {
		self.sum += difference * difference;
		self.count += 1;
	}

	pub fn value(&self) -> f64 {
		if self.count == 0 {
			f64::NAN
		} else {
			(self.sum / self.count as f64).sqrt()
		}
	}

	pub fn count(&self) -> usize {
		self.count
	}
}

/// How our pose differs from the stock's over one case.
#[derive(Debug, Clone, Copy, Default)]
pub struct Comparison {
	pub body: Rms,
	pub twist: Rms,
	/// The twist over the updates where our body angle is within [`BODY_MATCH_DEGREES`] of the stock's.
	pub twist_where_body_matches: Rms,
	pub look: Rms,
	pub maximum: Rms,
	pub updates: usize,
}

/// Our body angle is taken to match the stock's within this many degrees.
pub const BODY_MATCH_DEGREES: f64 = 1.0;
/// The first updates of a case that are left out (the settled player, the first key).
pub const SKIP_UPDATES: u64 = 10;

pub fn compare(
	case: &StockCase,
	ours: &[(u64, OurPose)],
) -> Comparison {
	let mut out = Comparison::default();
	let n0 = case.first_update();
	for (n, pose) in ours {
		let Some(stock) = case.updates.get(n).and_then(|update| update.pose) else {
			continue;
		};
		if *n < n0 + SKIP_UPDATES {
			continue;
		}
		let body = wrap(pose.body - stock.body);
		out.body.add(body);
		out.twist.add(pose.twist - stock.twist);
		if body.abs() <= BODY_MATCH_DEGREES {
			out.twist_where_body_matches.add(pose.twist - stock.twist);
		}
		out.look.add(wrap(pose.look() - stock.look()));
		out.maximum.add(pose.maximum - stock.maximum_twist);
		out.updates += 1;
	}
	out
}
