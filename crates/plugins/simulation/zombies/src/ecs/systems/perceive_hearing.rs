//! Zombies stage: a free zombie that noticed no player responds to the first sound it hears (noise-hearing N3 to N9).

use std::collections::HashSet;

use pz_actors::placement::Position;
use pz_core::WorldRng;
use pz_entities::hecs::{Entity, Without};
use pz_entities::{In, Out, Query, Res, Time};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::Terrain;

use crate::ecs::handoffs::{HearingResponses, SightNotices, Sounds};
use crate::ecs::step_env::step_env;
use crate::logic::inert::Inert;
use crate::logic::mind::Mind;
use crate::logic::perceive::heard_sound;
use crate::logic::stats::ZombieStats;
use crate::logic::tunables::ZombieTunables;

/// The zombies that can hear: every one that is not inert.
type Hearing =
	Without<(Entity, &'static Position, &'static ZombieStats, &'static Mind), &'static Inert>;

/// Hands on, for every free zombie that hears a sound (and noticed no player), what it does about it. Each zombie draws from its own
/// random stream, named by its entity and the tick.
// The parameters are the system's declared access, so their number is the scheduler's to limit (eight), not clippy's.
#[allow(clippy::too_many_arguments)]
pub fn perceive_hearing(
	sounds: In<Sounds>,
	notices: In<SightNotices>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut zombies: Query<Hearing>,
	mut responses: Out<HearingResponses>,
) {
	if sounds.0.is_empty() {
		return;
	}
	let world = terrain.view();
	let env = step_env(&time, &tunables, &*world, (&[], &sounds.0));
	let noticed: HashSet<Entity> = notices.0.iter().map(|(zombie, _)| *zombie).collect();
	let rng_seed = seed.phase_seed(time.ticks(), SimStage::Zombies);
	for (entity, position, stats, mind) in zombies.iter() {
		if !mind.is_free() || noticed.contains(&entity) {
			continue;
		}
		let mut rng = WorldRng::for_stream(rng_seed, entity.to_bits().get());
		if let Some(heard) = heard_sound(&env, *position, stats, &mut rng) {
			responses.0.push((entity, heard));
		}
	}
}
