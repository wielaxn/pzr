//! When a zombie that is not walking asks for a route (spec `sim/navigation.md` N16, N20, N22): after the turn toward a sound, with no
//! route, when the target moves from beside it.

use pz_actors::placement::Position;
use pz_core::Tick;

use crate::logic::mind::{Mind, Phase};
use crate::logic::sight::square_of;
use crate::logic::step::{StepEnv, StepOut, ask_for_route, become_idle};

pub fn react(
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

/// With no route the zombie stands and asks again every period (N20).
pub fn ask_again(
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
	mind.phase = Phase::NoRoute {
		asked_at: env.tick,
	};
}

/// A zombie next to its target follows it again when the target moves to another square.
pub fn stay_with_target(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
) {
	let Some(player) = mind.target().and_then(|handle| env.player(handle)) else {
		return;
	};
	if square_of(player.position) != square_of(position) {
		mind.phase = Phase::Walking;
	}
}

/// A zombie that walks with no route and none on the way asks for one (N16).
pub fn ask_without_route(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
	out: &mut StepOut,
) {
	if mind.pending.is_none() {
		ask_for_route(env, position, mind, false, out);
	}
}
