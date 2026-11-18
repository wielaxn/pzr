//! Zombies stage: a free zombie notices the first player it sees (sight S1 to S8).

use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::{Entity, Without};
use pz_entities::{In, Out, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::handoffs::{Players, SightNotices};
use crate::ecs::step_env::step_env;
use crate::logic::inert::Inert;
use crate::logic::mind::Mind;
use crate::logic::perceive::noticed_player;
use crate::logic::stats::ZombieStats;
use crate::logic::tunables::ZombieTunables;

/// The zombies that can see: every one that is not inert.
type Seeing = Without<
	(Entity, &'static Position, &'static Facing, &'static ZombieStats, &'static Mind),
	&'static Inert,
>;

/// Hands on, for every free zombie that notices a player, the zombie and the player.
pub fn perceive_sight(
	players: In<Players>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	mut zombies: Query<Seeing>,
	mut notices: Out<SightNotices>,
) {
	let world = terrain.view();
	let env = step_env(&time, &tunables, &*world, (&players.0, &[]));
	for (entity, position, facing, stats, mind) in zombies.iter() {
		if !mind.is_free() {
			continue;
		}
		if let Some(player) = noticed_player(&env, (*position, *facing), stats) {
			notices.0.push((entity, player));
		}
	}
}
