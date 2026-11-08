//! Crossing what a route steps over: waiting at a closed door, hitting a closed window until the glass is gone, climbing through a
//! window and over a low fence (spec `sim/navigation.md` N17 to N20). Called by the follow and plan systems when a zombie reaches the
//! point before a crossing, while it is crossing, and while it waits at a door.

use pz_actors::placement::Position;
use pz_core::Tick;

use crate::logic::mind::{Crossing, Mind, Phase};
use crate::logic::route::CrossingKind;
use crate::logic::sound::{Sound, SoundSource};
use crate::logic::stats::ZombieStats;
use crate::logic::step::{StepEnv, StepOut, ask_for_route, finish_route};

pub fn begin_crossing(
	env: &StepEnv<'_>,
	mind: &mut Mind,
	kind: CrossingKind,
) {
	let follow = &env.tunables.follow;
	mind.phase = match kind {
		CrossingKind::ClosedDoor => Phase::AtDoor {
			recheck_at: env.after(follow.door_recheck_s),
		},
		CrossingKind::ThumpWall => Phase::NoRoute {
			asked_at: env.tick,
		},
		CrossingKind::ClosedWindow => crossing_phase(
			kind,
			true,
			follow.window_glass_health,
			env.after(follow.window_hit_period_s),
		),
		CrossingKind::ClimbableWindow => {
			crossing_phase(kind, false, 0, env.after(follow.window_climb_s))
		}
		CrossingKind::LowFence => crossing_phase(kind, false, 0, env.after(follow.fence_hop_s)),
		CrossingKind::OpenDoor => Phase::Walking,
	};
	if matches!(kind, CrossingKind::ThumpWall) {
		mind.route = None;
	}
}

fn crossing_phase(
	kind: CrossingKind,
	hitting: bool,
	glass_health: i32,
	next_event_at: Tick,
) -> Phase {
	Phase::Crossing(Crossing {
		kind,
		hitting,
		glass_health,
		next_event_at,
	})
}

pub fn cross(
	env: &StepEnv<'_>,
	position: &mut Position,
	stats: &ZombieStats,
	mind: &mut Mind,
	crossing: Crossing,
	out: &mut StepOut,
) {
	if env.tick < crossing.next_event_at {
		return;
	}
	if crossing.hitting {
		hit_window(env, position, stats.strength, mind, crossing, out);
	} else {
		finish_climb(position, mind);
	}
}

/// One hit on a closed window takes the zombie's strength off the glass; when the glass is gone the zombie climbs through (N18).
fn hit_window(
	env: &StepEnv<'_>,
	position: &Position,
	strength: i32,
	mind: &mut Mind,
	crossing: Crossing,
	out: &mut StepOut,
) {
	let follow = &env.tunables.follow;
	// pzr:dev D044 a zombie breaking a window on its route counts the glass in its own state; only the thumps clients report take health from the window object
	let glass_health = crossing.glass_health - strength;
	out.sounds.push(hit_sound(follow.window_hit_noise, position.square()));
	mind.phase = if glass_health <= 0 {
		crossing_phase(CrossingKind::ClimbableWindow, false, 0, env.after(follow.window_climb_s))
	} else {
		crossing_phase(crossing.kind, true, glass_health, env.after(follow.window_hit_period_s))
	};
}

fn hit_sound(
	noise: (u32, u32),
	square: (i32, i32, i32),
) -> Sound {
	Sound {
		x: square.0,
		y: square.1,
		level: square.2,
		radius: noise.0,
		volume: noise.1,
		source: SoundSource::Zombie,
	}
}

/// The climb is over: the zombie stands at the point after the crossing and goes on.
fn finish_climb(
	position: &mut Position,
	mind: &mut Mind,
) {
	if let Some(route) = mind.route.as_mut()
		&& let Some(point) = route.next_point()
	{
		position.x = point.x;
		position.y = point.y;
		position.level = point.level;
		route.next += 1;
		if route.next >= route.points.len() {
			finish_route(mind);
			return;
		}
	}
	mind.phase = Phase::Walking;
}

/// A closed door stays closed (N17); the zombie looks again from time to time, which asks for a fresh route and so notices an open door.
pub fn recheck_door(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	recheck_at: Tick,
	out: &mut StepOut,
) {
	if env.tick < recheck_at {
		return;
	}
	mind.route = None;
	mind.phase = Phase::Walking;
	ask_for_route(env, position, mind, false, out);
}
