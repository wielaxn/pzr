//! One update of one zombie: notice, hear, choose a goal, ask for a route, walk it and cross what is on it.
//!
//! [`step_zombie`] reads only the zombie's own components and the shared inputs of [`StepEnv`], and writes only the zombie's own
//! components and its [`StepOut`]; so zombies can be stepped in any order, or in parallel, with the same result. The requests for routes
//! and the sounds a zombie makes leave through the [`StepOut`] and are handed on in entity order afterwards.

use pz_actors::placement::{Facing, Position};
use pz_core::{Tick, TickRate, WorldRng};
use pz_entities::Handle;
use pz_world::{SquarePos, WorldView};

use crate::crossing::{begin_crossing, cross, recheck_door};
use crate::hearing::{spot_to_walk_to, zombie_hears};
use crate::mind::{Goal, Mind, PendingAsk, Phase, RouteAnswer};
use crate::reaction::draw_reaction;
use crate::route::{CrossingKind, WalkedRoute};
use crate::sight::{NoticeRolls, line_is_clear, square_of, zombie_notices};
use crate::sound::Sound;
use crate::stats::ZombieStats;
use crate::tunables::ZombieTunables;

/// A player a zombie may notice or follow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerPoint {
	/// The player's handle.
	pub handle: Handle,
	/// Where the player stands.
	pub position: Position,
}

/// What every zombie reads in one update.
pub struct StepEnv<'a> {
	/// The tick being run.
	pub tick: Tick,
	/// Updates per second.
	pub rate: TickRate,
	/// The numbers of the rules.
	pub tunables: &'a ZombieTunables,
	/// The squares.
	pub world: &'a dyn WorldView,
	/// The players, in entity order.
	pub players: &'a [PlayerPoint],
	/// The sounds posted since the last update, in the order posted.
	pub sounds: &'a [Sound],
}

impl StepEnv<'_> {
	pub(crate) fn ticks(&self, seconds: f64) -> u64 {
		Tick::from_seconds(seconds.max(0.0), self.rate).map_or(0, |ticks| ticks.0)
	}

	pub(crate) fn after(&self, seconds: f64) -> Tick {
		Tick(self.tick.0 + self.ticks(seconds))
	}

	fn player(&self, handle: Handle) -> Option<&PlayerPoint> {
		self.players.iter().find(|player| player.handle == handle)
	}
}

/// The parts of a zombie one update reads and writes.
pub struct ZombieParts<'a> {
	/// Where it stands.
	pub position: &'a mut Position,
	/// Which way it faces.
	pub facing: &'a mut Facing,
	/// What it is like.
	pub stats: &'a ZombieStats,
	/// What it is doing.
	pub mind: &'a mut Mind,
}

/// What an update hands on to the simulation.
#[derive(Debug, Default)]
pub struct StepOut {
	/// A route the zombie wants: from the first square to the second.
	pub ask: Option<(SquarePos, SquarePos)>,
	/// Sounds the zombie made.
	pub sounds: Vec<Sound>,
}

/// Runs one update of one zombie.
pub fn step_zombie(
	env: &StepEnv<'_>,
	zombie: ZombieParts<'_>,
	rng: &mut WorldRng,
	out: &mut StepOut,
) {
	let ZombieParts {
		position,
		facing,
		stats,
		mind,
	} = zombie;
	take_answer(mind);
	keep_or_drop_target(env, *position, mind);
	if mind.is_free() {
		notice_or_hear(env, *position, *facing, stats, mind, rng);
	}
	act(env, position, facing, stats, mind, out);
}

fn take_answer(mind: &mut Mind) {
	let Some(answered) = mind.answered.take() else {
		return;
	};
	match answered.answer {
		RouteAnswer::Found(route) => use_found_route(mind, route),
		RouteAnswer::Failed if !answered.renewal => no_route(mind, answered.asked_at),
		RouteAnswer::Arrived if !answered.renewal => already_there(mind),
		RouteAnswer::Failed | RouteAnswer::Arrived => {}
	}
}

/// A route came back (N22: a renewal replaces the route the zombie is walking, which it kept walking meanwhile).
fn use_found_route(mind: &mut Mind, mut route: WalkedRoute) {
	match mind.phase {
		Phase::Walking | Phase::NoRoute { .. } | Phase::Reacting { .. } => {}
		_ => return,
	}
	if route
		.points
		.get(1)
		.is_some_and(|point| point.crossing.is_some())
	{
		// the crossing is made from the middle of the square before it
		route.next = 0;
	}
	mind.route = Some(route);
	if matches!(mind.phase, Phase::NoRoute { .. }) {
		mind.phase = Phase::Walking;
	}
}

/// The finder found no route (N20): a zombie after a target stands and asks again; one after a sound gives up.
fn no_route(mind: &mut Mind, asked_at: Tick) {
	match mind.goal {
		Goal::Target(_) if matches!(mind.phase, Phase::Walking | Phase::NoRoute { .. }) => {
			mind.route = None;
			mind.phase = Phase::NoRoute { asked_at };
		}
		Goal::Spot { .. } if !reacting(mind) => become_idle(mind),
		_ => {}
	}
}

fn already_there(mind: &mut Mind) {
	match mind.goal {
		Goal::Target(_) if matches!(mind.phase, Phase::Walking | Phase::NoRoute { .. }) => {
			mind.route = None;
			mind.phase = Phase::AtTarget;
		}
		Goal::Spot { .. } if !reacting(mind) => become_idle(mind),
		_ => {}
	}
}

/// A zombie that is still turning toward a sound finishes the turn whatever the answer to its request was.
fn reacting(mind: &Mind) -> bool {
	matches!(mind.phase, Phase::Reacting { .. })
}

pub(crate) fn become_idle(mind: &mut Mind) {
	mind.goal = Goal::None;
	mind.phase = Phase::Idle;
	mind.route = None;
}

/// A target that is gone or has moved out of reach is dropped (N21); the zombie keeps walking to the end of its route.
fn keep_or_drop_target(env: &StepEnv<'_>, position: Position, mind: &mut Mind) {
	let Some(handle) = mind.target() else {
		return;
	};
	let in_reach = env.player(handle).is_some_and(|player| {
		player.position.flat_distance_to(position) <= env.tunables.follow.lose_target_distance
	});
	if in_reach {
		return;
	}
	drop_target(mind);
}

/// The zombie keeps walking to the end of the route it has; without one, or standing, it goes idle.
fn drop_target(mind: &mut Mind) {
	let keeps_walking = matches!(mind.phase, Phase::Walking | Phase::Crossing(_));
	match mind.route.as_ref().and_then(WalkedRoute::end) {
		Some(end) if keeps_walking => {
			mind.goal = Goal::Spot {
				x: end.x.floor() as i32,
				y: end.y.floor() as i32,
				level: end.level,
			};
		}
		_ => become_idle(mind),
	}
}

fn notice_or_hear(
	env: &StepEnv<'_>,
	position: Position,
	facing: Facing,
	stats: &ZombieStats,
	mind: &mut Mind,
	rng: &mut WorldRng,
) {
	let noticed = env.players.iter().find(|player| {
		zombie_notices(
			&env.tunables.sight,
			env.world,
			position,
			facing,
			stats.sight,
			NoticeRolls {
				inside_cone: stats.notice_roll,
				outside_cone: stats.outside_cone_roll,
			},
			player.position,
		)
	});
	if let Some(player) = noticed {
		mind.goal = Goal::Target(player.handle);
		mind.phase = Phase::Walking;
		mind.route = None;
		return;
	}
	let heard = env.sounds.iter().find(|sound| {
		zombie_hears(
			&env.tunables.hearing,
			env.world,
			sound,
			position,
			stats.hearing,
		)
	});
	if let Some(sound) = heard {
		react_to_sound(env, position, stats, mind, sound, rng);
	}
}

/// The zombie heard a sound: it will leave the idle state, turn, and walk toward a spot near it (N6, N8).
fn react_to_sound(
	env: &StepEnv<'_>,
	position: Position,
	stats: &ZombieStats,
	mind: &mut Mind,
	sound: &Sound,
	rng: &mut WorldRng,
) {
	let reaction = draw_reaction(&env.tunables.reaction, rng);
	let line_clear = line_is_clear(env.world, position, sound.place());
	let (x, y) = spot_to_walk_to(
		&env.tunables.hearing,
		sound,
		position,
		stats.hearing,
		line_clear,
		rng,
	);
	let turn_at = env.after(reaction.leave_idle_s);
	mind.goal = Goal::Spot {
		x,
		y,
		level: sound.level,
	};
	mind.route = None;
	mind.phase = Phase::Reacting {
		turn_at,
		walk_at: Tick(turn_at.0 + env.ticks(reaction.turn_s)),
		asked: false,
	};
}

fn act(
	env: &StepEnv<'_>,
	position: &mut Position,
	facing: &mut Facing,
	stats: &ZombieStats,
	mind: &mut Mind,
	out: &mut StepOut,
) {
	match mind.phase {
		Phase::Idle => {}
		Phase::Reacting {
			turn_at,
			walk_at,
			asked,
		} => react(env, *position, mind, turn_at, walk_at, asked, out),
		Phase::Walking => walk(env, position, facing, stats, mind, out),
		Phase::Crossing(crossing) => cross(env, position, stats, mind, crossing, out),
		Phase::AtDoor { recheck_at } => recheck_door(env, *position, mind, recheck_at, out),
		Phase::NoRoute { asked_at } => ask_again(env, *position, mind, asked_at, out),
		Phase::AtTarget => stay_with_target(env, *position, mind),
	}
}

fn react(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	turn_at: Tick,
	walk_at: Tick,
	asked: bool,
	out: &mut StepOut,
) {
	if !asked && env.tick >= turn_at {
		ask_for_route(env, position, mind, false, out);
		mind.phase = Phase::Reacting {
			turn_at,
			walk_at,
			asked: true,
		};
	}
	if env.tick >= walk_at {
		let no_way = mind.route.is_none() && mind.pending.is_none();
		if no_way {
			become_idle(mind);
		} else {
			mind.phase = Phase::Walking;
		}
	}
}

/// Records the request; the simulation hands the route back a few updates later.
pub(crate) fn ask_for_route(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	renewal: bool,
	out: &mut StepOut,
) {
	let Some(goal) = goal_square(env, mind.goal) else {
		become_idle(mind);
		return;
	};
	out.ask = Some((square_of(position), goal));
	mind.pending = Some(PendingAsk {
		ticket: None,
		renewal,
		asked_at: env.tick,
	});
}

fn goal_square(env: &StepEnv<'_>, goal: Goal) -> Option<SquarePos> {
	match goal {
		Goal::None => None,
		Goal::Spot { x, y, level } => Some(SquarePos::new(x, y, level)),
		Goal::Target(handle) => env.player(handle).map(|player| square_of(player.position)),
	}
}

fn walk(
	env: &StepEnv<'_>,
	position: &mut Position,
	facing: &mut Facing,
	stats: &ZombieStats,
	mind: &mut Mind,
	out: &mut StepOut,
) {
	if mind.route.is_none() {
		if mind.pending.is_none() {
			ask_for_route(env, *position, mind, false, out);
		}
		return;
	}
	let mut remaining = stats.walk_speed / f64::from(env.rate.per_second());
	while remaining > 0.0 {
		let Some((aim_x, aim_y)) = aim_point(env, mind) else {
			return;
		};
		let (dx, dy) = (aim_x - position.x, aim_y - position.y);
		let distance = dx.hypot(dy);
		if distance > 0.0 {
			*facing = Facing::along(dx, dy);
		}
		if distance > remaining {
			position.x += dx / distance * remaining;
			position.y += dy / distance * remaining;
			return;
		}
		position.x = aim_x;
		position.y = aim_y;
		remaining -= distance;
		if !arrive(env, position, mind, out) {
			return;
		}
	}
}

/// Where the zombie walks to now: the live position of the target on a straight run (it walks straight at the target all the time,
/// N22), otherwise the next corner of the route.
fn aim_point(env: &StepEnv<'_>, mind: &Mind) -> Option<(f64, f64)> {
	let route = mind.route.as_ref()?;
	if let (Some(handle), true) = (mind.target(), route.is_straight_run()) {
		let player = env.player(handle)?;
		return Some((player.position.x, player.position.y));
	}
	route.next_point().map(|point| (point.x, point.y))
}

/// The zombie reached what it was walking to. Returns whether it goes on walking.
fn arrive(env: &StepEnv<'_>, position: &mut Position, mind: &mut Mind, out: &mut StepOut) -> bool {
	let follows_target = mind.target().is_some();
	let Some(route) = mind.route.as_mut() else {
		return false;
	};
	if follows_target && route.is_straight_run() {
		mind.route = None;
		mind.phase = Phase::AtTarget;
		return false;
	}
	if let Some(point) = route.next_point() {
		position.level = point.level;
	}
	route.next += 1;
	if route.next >= route.points.len() {
		finish_route(mind);
		return false;
	}
	let crossing = route.next_point().and_then(|point| point.crossing);
	match crossing {
		// An open door is walked through at once: asking again from the square before it would give the same route, with the
		// same first point under the zombie's feet, and so on for ever.
		Some(CrossingKind::OpenDoor) => true,
		None => {
			renew_at_corner(env, *position, mind, out);
			true
		}
		Some(kind) => {
			begin_crossing(env, mind, kind);
			false
		}
	}
}

pub(crate) fn finish_route(mind: &mut Mind) {
	match mind.goal {
		Goal::Target(_) => {
			mind.route = None;
			mind.phase = Phase::AtTarget;
		}
		_ => become_idle(mind),
	}
}

/// At a corner the route to a moving target is asked for again, while the zombie keeps walking (N22).
fn renew_at_corner(env: &StepEnv<'_>, position: Position, mind: &mut Mind, out: &mut StepOut) {
	if mind.target().is_some() && mind.pending.is_none() {
		ask_for_route(env, position, mind, true, out);
	}
}

/// With no route the zombie stands and asks again every period (N20).
fn ask_again(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	asked_at: Tick,
	out: &mut StepOut,
) {
	let period = env.ticks(env.tunables.follow.no_route_retry_s);
	if mind.pending.is_some() || env.tick.ticks_since(asked_at) < period {
		return;
	}
	ask_for_route(env, position, mind, false, out);
	mind.phase = Phase::NoRoute { asked_at: env.tick };
}

/// A zombie next to its target follows it again when the target moves to another square.
fn stay_with_target(env: &StepEnv<'_>, position: Position, mind: &mut Mind) {
	let Some(player) = mind.target().and_then(|handle| env.player(handle)) else {
		return;
	};
	if square_of(player.position) != square_of(position) {
		mind.phase = Phase::Walking;
	}
}
