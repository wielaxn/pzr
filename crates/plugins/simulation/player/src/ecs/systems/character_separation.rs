//! Movement stage: characters that touch push each other apart (PK10, PK11, PK14, PK15).

use pz_actors::placement::Position;
use pz_collision::logic::separation::pushed_by;
use pz_collision::{Body, CollisionView, TerrainCollision, blocked_move, cell_of};
use pz_entities::hecs::Entity;
use pz_entities::{Query, Res};
use pz_world::Terrain;

use crate::ecs::components::{Locomotion, Separation};

/// What a character looks like to the others.
struct Neighbour {
	entity: Entity,
	position: Position,
	separation: Separation,
	/// A player that does not move: a character that holds on to its victim does not push it (PK11).
	standing_still: bool,
}

fn body_of(neighbour: &Neighbour) -> Body {
	Body {
		x: neighbour.position.x,
		y: neighbour.position.y,
		z: f64::from(neighbour.position.level),
		width: neighbour.separation.width,
	}
}

/// PK11: whether `other` can push `me`: it is solid, on the same level, in the same square or the eight around, not behind a blocked
/// edge, and not holding on to a character that stands still.
fn can_push(
	other: &Neighbour,
	me: &Neighbour,
	view: Option<&dyn CollisionView>,
) -> bool {
	if other.entity == me.entity || !other.separation.solid {
		return false;
	}
	if other.separation.holding && me.standing_still {
		return false;
	}
	if other.position.level != me.position.level {
		return false;
	}
	let (mine, theirs) =
		(cell_of((me.position.x, me.position.y)), cell_of((other.position.x, other.position.y)));
	if (mine.0 - theirs.0).abs() > 1 || (mine.1 - theirs.1).abs() > 1 {
		return false;
	}
	view.is_none_or(|view| blocked_move(view, mine, theirs).is_none())
}

/// Every pushable character is moved away from each solid one that touches it, by an eighth of the overlap. The pushes are worked out
/// from where everyone stood at the start of the tick, so the order of the characters does not matter.
pub fn character_separation(
	terrain: Option<Res<Terrain>>,
	mut characters: Query<(Entity, &mut Position, &Separation, Option<&Locomotion>)>,
) {
	let neighbours: Vec<Neighbour> = characters
		.iter()
		.map(|(entity, position, separation, locomotion)| Neighbour {
			entity,
			position: *position,
			separation: *separation,
			standing_still: locomotion.is_some_and(|locomotion| locomotion.motion.speed == 0.0),
		})
		.collect();
	if neighbours.len() < 2 {
		return;
	}
	let level = neighbours[0].position.level;
	let world = terrain.as_ref().map(|terrain| terrain.view());
	let view = world.as_deref().map(|world| TerrainCollision::new(world, level));
	let pushes: Vec<(Entity, (f64, f64))> = neighbours
		.iter()
		.filter(|me| me.separation.pushable)
		.map(|me| {
			let total = neighbours
				.iter()
				.filter(|other| {
					can_push(other, me, view.as_ref().map(|view| view as &dyn CollisionView))
				})
				.map(|other| pushed_by(&body_of(me), &body_of(other)))
				.fold((0.0, 0.0), |sum, push| (sum.0 + push.0, sum.1 + push.1));
			(me.entity, total)
		})
		.collect();
	for (entity, push) in pushes {
		if let Some((_, position, _, _)) =
			characters.iter().find(|(asked, _, _, _)| *asked == entity)
		{
			position.x += push.0;
			position.y += push.1;
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_entities::hecs::World;

	fn neighbour(
		entity: Entity,
		separation: Separation,
		standing_still: bool,
	) -> Neighbour {
		Neighbour {
			entity,
			position: Position {
				x: 5.5,
				y: 5.5,
				level: 0,
			},
			separation,
			standing_still,
		}
	}

	fn two_entities() -> (Entity, Entity) {
		let mut world = World::new();
		(world.spawn(()), world.spawn(()))
	}

	// spec zombie-crowd CR3, player-collision PK11: a zombie that attacks or eats does not push a player who stands still, and pushes one who moves.
	// ledger: zombie.crowd.pushplayer.001
	#[test]
	fn a_zombie_holding_on_pushes_a_moving_player_and_not_one_that_stands_still() {
		let (player, zombie) = two_entities();
		let holder = Separation {
			holding: true,
			..Separation::ZOMBIE
		};
		let holding = neighbour(zombie, holder, false);
		assert!(!can_push(&holding, &neighbour(player, Separation::PLAYER, true), None));
		assert!(can_push(&holding, &neighbour(player, Separation::PLAYER, false), None));
	}

	// A zombie that only walks pushes a standing player: the player is protected by the hit reaction (not pushable), not by standing still.
	#[test]
	fn a_walking_zombie_pushes_a_standing_player() {
		let (player, zombie) = two_entities();
		let walking = neighbour(zombie, Separation::ZOMBIE, false);
		assert!(can_push(&walking, &neighbour(player, Separation::PLAYER, true), None));
	}
}
