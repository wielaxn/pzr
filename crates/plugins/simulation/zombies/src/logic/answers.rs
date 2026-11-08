//! What a route answer does to a zombie (spec `sim/navigation.md` N20, N22): a found route is taken up, no route makes a zombie after a
//! target stand and ask again, and "already there" ends the walk.

use pz_core::Tick;

use crate::logic::mind::{Answered, Goal, Mind, Phase, RouteAnswer};
use crate::logic::route::WalkedRoute;
use crate::logic::step::become_idle;

/// The zombie takes up the answer to its request for a route.
pub fn receive_answer(
	mind: &mut Mind,
	answered: Answered,
) {
	match answered.answer {
		RouteAnswer::Found(route) => use_found_route(mind, route),
		RouteAnswer::Failed if !answered.renewal => no_route(mind, answered.asked_at),
		RouteAnswer::Arrived if !answered.renewal => already_there(mind),
		RouteAnswer::Failed | RouteAnswer::Arrived => {}
	}
}

/// A route came back (N22: a renewal replaces the route the zombie is walking, which it kept walking meanwhile).
fn use_found_route(
	mind: &mut Mind,
	mut route: WalkedRoute,
) {
	match mind.phase {
		Phase::Walking
		| Phase::NoRoute {
			..
		}
		| Phase::Reacting {
			..
		} => {}
		_ => return,
	}
	if route.points.get(1).is_some_and(|point| point.crossing.is_some()) {
		// the crossing is made from the middle of the square before it
		route.next = 0;
	}
	mind.route = Some(route);
	if matches!(mind.phase, Phase::NoRoute { .. }) {
		mind.phase = Phase::Walking;
	}
}

/// The finder found no route (N20): a zombie after a target stands and asks again; one after a sound gives up.
fn no_route(
	mind: &mut Mind,
	asked_at: Tick,
) {
	match mind.goal {
		Goal::Target(_) if matches!(mind.phase, Phase::Walking | Phase::NoRoute { .. }) => {
			mind.route = None;
			mind.phase = Phase::NoRoute {
				asked_at,
			};
		}
		Goal::Spot {
			..
		} if !reacting(mind) => become_idle(mind),
		_ => {}
	}
}

fn already_there(mind: &mut Mind) {
	match mind.goal {
		Goal::Target(_) if matches!(mind.phase, Phase::Walking | Phase::NoRoute { .. }) => {
			mind.route = None;
			mind.phase = Phase::AtTarget;
		}
		Goal::Spot {
			..
		} if !reacting(mind) => become_idle(mind),
		_ => {}
	}
}

/// A zombie that is still turning toward a sound finishes the turn whatever the answer to its request was.
fn reacting(mind: &Mind) -> bool {
	matches!(mind.phase, Phase::Reacting { .. })
}
