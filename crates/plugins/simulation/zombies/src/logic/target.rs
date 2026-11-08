//! A zombie that follows a player keeps the target while it is in reach (spec `sim/navigation.md` N21).

use pz_actors::placement::Position;

use crate::logic::mind::{Goal, Mind, Phase};
use crate::logic::route::WalkedRoute;
use crate::logic::step::{StepEnv, become_idle};

/// A target that is gone or has moved out of reach is dropped (N21); the zombie keeps walking to the end of its route.
pub fn keep_or_drop_target(
	env: &StepEnv<'_>,
	position: Position,
	mind: &mut Mind,
) {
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
