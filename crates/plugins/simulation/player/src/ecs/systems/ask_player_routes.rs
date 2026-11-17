//! Movement stage: the walks the Lua gave the player since the last tick ask the path service for their route (spec player-locomotion PL-P1, PL-P2).

use pz_actors::placement::Position;
use pz_actors::{LocalPlayer, PathGoal, PathTarget};
use pz_entities::hecs::Entity;
use pz_entities::{Commands, Query, Res, ResMut, Time};
use pz_nav::{Actor, PathService};
use pz_world::{SquarePos, Terrain};

use crate::ecs::components::PathFollow;

/// Asks for the route of every walk not asked for yet: the player's own kind of route, from the square it stands on to the square of the goal. The
/// ask is dated the update before this one, the update the Lua gave the walk in, so the answer is handed back three updates after that (PL-P2).
pub fn ask_player_routes(
	time: Res<Time>,
	terrain: Res<Terrain>,
	mut service: ResMut<PathService>,
	mut commands: Commands,
	mut walkers: Query<(Entity, &Position, &mut PathGoal, &LocalPlayer)>,
	mut places: Query<&Position>,
) {
	let world = terrain.view();
	let asked_at = time.ticks().saturating_sub(1);
	for (player, position, goal, _) in walkers.iter() {
		if goal.asked || goal.cancelled {
			continue;
		}
		let Some(end) = goal_square(&goal.target, &mut places) else {
			continue;
		};
		goal.asked = true;
		let (x, y, z) = position.square();
		let start = SquarePos::new(x, y, z);
		goal.length = distance_between(position, end);
		let ticket = service.request(&*world, asked_at, player, Actor::Player, start, end);
		commands.insert_one(player, PathFollow::waiting(ticket));
	}
}

/// The square a walk goes to.
fn goal_square(
	target: &PathTarget,
	places: &mut Query<&Position>,
) -> Option<SquarePos> {
	match *target {
		PathTarget::Location {
			x,
			y,
			z,
		} => Some(SquarePos::new(x.floor() as i32, y.floor() as i32, z)),
		PathTarget::Character(other) => {
			let view = places.view();
			let (x, y, z) = view.get(other)?.square();
			Some(SquarePos::new(x, y, z))
		}
	}
}

fn distance_between(
	from: &Position,
	to: SquarePos,
) -> f64 {
	(f64::from(to.x) + 0.5 - from.x).hypot(f64::from(to.y) + 0.5 - from.y)
}
