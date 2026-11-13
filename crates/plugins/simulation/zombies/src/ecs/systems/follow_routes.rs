//! Zombies stage: the zombies that walk a route walk it, and cross what is on it (navigation N16 to N22, N35).

use pz_actors::placement::{Facing, Position};
use pz_entities::{In, Out, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::handoffs::{Actions, FollowOutcome, Move, Players, RouteRequest};
use crate::ecs::step_env::step_env;
use crate::logic::crossing::cross;
use crate::logic::follow::walk_route;
use crate::logic::mind::{Mind, Phase};
use crate::logic::stats::ZombieStats;
use crate::logic::step::StepOut;
use crate::logic::tunables::ZombieTunables;

/// Walks every zombie that follows a route and works its crossings. The new places leave as moves; the routes asked for at corners
/// and the sounds made leave beside them, in the order of the actions.
pub fn follow_routes(
	actions: In<Actions>,
	players: In<Players>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	mut zombies: Query<(&Position, &Facing, &ZombieStats, &mut Mind)>,
	mut outcome: Out<FollowOutcome>,
) {
	let world = terrain.view();
	let env = step_env(&time, &tunables, &*world, (&players.0, &[]));
	let mut view = zombies.view();
	for (order, (entity, action)) in actions.0.iter().enumerate() {
		if !action.follows_route {
			continue;
		}
		let Some((position, facing, stats, mind)) = view.get_mut(*entity) else {
			continue;
		};
		let (mut here, mut heading) = (*position, *facing);
		let mut out = StepOut::default();
		match action.phase {
			Phase::Crossing(crossing) => cross(&env, &mut here, stats, mind, crossing, &mut out),
			_ => walk_route(&env, &mut here, &mut heading, stats, mind, &mut out),
		}
		if here != *position || heading != *facing {
			outcome.moves.push(Move {
				zombie: *entity,
				position: here,
				facing: heading,
			});
		}
		if let Some((from, to)) = out.ask {
			outcome.requests.push(RouteRequest {
				order,
				zombie: *entity,
				from,
				to,
			});
		}
		outcome.sounds.extend(out.sounds);
	}
}
