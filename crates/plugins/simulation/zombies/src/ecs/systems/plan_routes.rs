//! Zombies stage: the zombies that are not walking a route decide whether to ask for one (navigation N16, N17, N20, N22).

use pz_actors::placement::Position;
use pz_entities::{In, Out, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::handoffs::{Actions, PlannedRequests, Players, RouteRequest};
use crate::ecs::step_env::step_env;
use crate::logic::crossing::recheck_door;
use crate::logic::mind::{Mind, Phase};
use crate::logic::plan::{ask_again, ask_without_route, react, stay_with_target};
use crate::logic::step::StepOut;
use crate::logic::tunables::ZombieTunables;

/// Runs the asking rule of each zombie that acts without following a route, and hands on the requests, in the order of the actions.
pub fn plan_routes(
	actions: In<Actions>,
	players: In<Players>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	mut zombies: Query<(&Position, &mut Mind)>,
	mut requests: Out<PlannedRequests>,
) {
	let world = terrain.view();
	let env = step_env(&time, &tunables, &*world, (&players.0, &[]));
	let mut view = zombies.view();
	for (order, (entity, action)) in actions.0.iter().enumerate() {
		if action.follows_route {
			continue;
		}
		let Some((position, mind)) = view.get_mut(*entity) else {
			continue;
		};
		let mut out = StepOut::default();
		match action.phase {
			Phase::Reacting {
				turn_at,
				walk_at,
				asked,
			} => react(&env, *position, mind, turn_at, walk_at, asked, &mut out),
			Phase::NoRoute {
				asked_at,
			} => ask_again(&env, *position, mind, asked_at, &mut out),
			Phase::AtDoor {
				recheck_at,
			} => recheck_door(&env, *position, mind, recheck_at, &mut out),
			Phase::AtTarget => stay_with_target(&env, *position, mind),
			_ => ask_without_route(&env, *position, mind, &mut out),
		}
		if let Some((from, to)) = out.ask {
			requests.0.push(RouteRequest {
				order,
				zombie: *entity,
				from,
				to,
			});
		}
	}
}
