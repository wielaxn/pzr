//! A zombie walking its route: it walks at its own speed to the next corner, asks again at corners on the way to a moving target,
//! and starts a crossing when the route steps over something (spec `sim/navigation.md` N16 to N22, N35).

use pz_actors::placement::{Facing, Position};

use crate::logic::crossing::begin_crossing;
use crate::logic::mind::{Mind, Phase};
use crate::logic::route::CrossingKind;
use crate::logic::stats::ZombieStats;
use crate::logic::step::{StepEnv, StepOut, ask_for_route, finish_route};

pub fn walk_route(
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
fn aim_point(
	env: &StepEnv<'_>,
	mind: &Mind,
) -> Option<(f64, f64)> {
	let route = mind.route.as_ref()?;
	if let (Some(handle), true) = (mind.target(), route.is_straight_run()) {
		let player = env.player(handle)?;
		return Some((player.position.x, player.position.y));
	}
	route.next_point().map(|point| (point.x, point.y))
}

/// The zombie reached what it was walking to. Returns whether it goes on walking.
fn arrive(
	env: &StepEnv<'_>,
	position: &mut Position,
	mind: &mut Mind,
	out: &mut StepOut,
) -> bool {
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

/// At a corner the route to a moving target is asked for again, while the zombie keeps walking (N22).
fn renew_at_corner(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	out: &mut StepOut,
) {
	if mind.target().is_some() && mind.pending.is_none() {
		ask_for_route(env, position, mind, true, out);
	}
}
