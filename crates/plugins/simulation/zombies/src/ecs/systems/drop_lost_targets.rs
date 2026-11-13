//! Zombies stage: a target that is gone or has moved out of reach is dropped (navigation N21).

use pz_actors::placement::Position;
use pz_entities::{In, Query, Res, Time};
use pz_world::Terrain;

use crate::ecs::handoffs::Players;
use crate::ecs::step_env::step_env;
use crate::logic::mind::Mind;
use crate::logic::target::keep_or_drop_target;
use crate::logic::tunables::ZombieTunables;

/// Every zombie that follows a player keeps the target while the player is within the lose-target distance.
pub fn drop_lost_targets(
	players: In<Players>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	mut zombies: Query<(&Position, &mut Mind)>,
) {
	let world = terrain.view();
	let env = step_env(&time, &tunables, &*world, (&players.0, &[]));
	for (position, mind) in zombies.iter() {
		keep_or_drop_target(&env, *position, mind);
	}
}
