//! Zombies stage: a wandering zombie that has had nothing to do for its wait picks a square near its own and sets off for it (ZC21).

use pz_actors::placement::Position;
use pz_core::{Tick, WorldRng};
use pz_entities::hecs::Entity;
use pz_entities::{Query, Res, Time};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::Terrain;

use crate::ecs::step_env::tick_rate_of;
use crate::logic::fight::state::Fight;
use crate::logic::mind::Mind;
use crate::logic::sight::square_of;
use crate::logic::tunables::ZombieTunables;
use crate::logic::wander::{draw_wait_ticks, is_free_to_wander_to, pick_square, set_off};
use crate::logic::wanderer::Wanderer;

/// Keeps the wanders' draws apart from the other streams of a zombie's tick.
const WANDER_STREAM_TAG: u64 = 0x5741_4E44;

/// A free wandering zombie draws its wait the first tick it is free and sets off when the wait is over, if the square it picks is free. A zombie that
/// is busy (it noticed something, is in a fight) forgets its wait, so the next idle spell draws a new one. Each zombie draws from its own stream, named
/// by its entity and the tick.
pub fn start_wanders(
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut zombies: Query<(Entity, &Position, &mut Mind, &mut Wanderer, Option<&Fight>)>,
) {
	let world = terrain.view();
	let (now, rate) = (Tick(time.ticks()), tick_rate_of(&time));
	let stream_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	for (entity, position, mind, wanderer, fight) in zombies.iter() {
		let is_free = mind.is_free() && !fight.is_some_and(Fight::holds_zombie);
		if !is_free {
			wanderer.next_at = None;
			continue;
		}
		let mut rng = WorldRng::for_stream(stream_seed ^ WANDER_STREAM_TAG, entity.to_bits().get());
		let Some(due) = wanderer.next_at else {
			wanderer.next_at =
				Some(Tick(now.0 + draw_wait_ticks(&tunables.wander, rate, &mut rng)));
			continue;
		};
		if now < due {
			continue;
		}
		wanderer.next_at = None;
		let own = square_of(*position);
		let square = pick_square(&tunables.wander, own, &mut rng);
		if is_free_to_wander_to(&*world, own, square) {
			set_off(mind, square);
		}
	}
}
