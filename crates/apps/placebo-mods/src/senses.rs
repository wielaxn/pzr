//! The sense mods: the zombies' hearing replaced by a deaf one and by one that hears further. They are the shape the ray-traced sound
//! idea would take: a system that takes the place of the hearing and hands on the same notices through the same handoff types, the
//! numbers coming from the same tunables type.

use std::collections::HashSet;

use pz_actors::placement::Position;
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Plugin, PluginCtx, PluginKey, Query, Res, Time, deps};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_world::Terrain;
use pz_zombies::ecs::handoffs::{HearingResponses, SightNotices, Sounds};
use pz_zombies::ecs::step_env::step_env;
use pz_zombies::ecs::systems::perceive_hearing::perceive_hearing;
use pz_zombies::logic::perceive::heard_sound;
use pz_zombies::{Mind, ZombieStats, ZombieTunables, ZombiesPlugin};

/// How much further the keen ears reach: the factor on the radius of every sound, for all three hearing statistics.
pub const KEEN_REACH_FACTOR: f64 = 2.0;

/// The zombies hear nothing.
pub struct DeafZombiesPlugin;

impl Plugin for DeafZombiesPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		// pzr:ext D030 a mod takes the zombies' hearing away: no zombie reacts to a sound; sight is untouched
		ctx.add_system(SimStage::Zombies, deaf_zombies).replaces(perceive_hearing);
	}
}

/// Takes the sounds and the notices and gives no response: no zombie hears anything.
pub fn deaf_zombies(
	_sounds: In<Sounds>,
	_notices: In<SightNotices>,
	_responses: Out<HearingResponses>,
) {
}

/// The zombies hear sounds from twice as far.
pub struct KeenEarsPlugin;

impl Plugin for KeenEarsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		// pzr:ext D031 a mod widens the zombies' hearing: the radius factors of the hearing statistics are doubled
		ctx.add_system(SimStage::Zombies, keen_hearing).replaces(perceive_hearing);
	}
}

/// Puts the keen hearing in the place of the deaf zombies' system, so that with both mods present the keen hearing is the one that
/// runs (a chain of replacements collapses onto the last).
pub struct KeenEarsOverDeafPlugin;

impl Plugin for KeenEarsOverDeafPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![DeafZombiesPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		// pzr:ext D031 the keen hearing takes the place of the deaf zombies' system when both mods are in
		ctx.add_system(SimStage::Zombies, keen_hearing).replaces(deaf_zombies);
	}
}

/// Widens the hearing by changing the zombies' tunables in place, with no system replaced: the lightest way for a rule whose numbers are a
/// resource. The state it gives equals that of [`KeenEarsPlugin`].
pub struct KeenEarsByTunablesPlugin;

impl Plugin for KeenEarsByTunablesPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ZombiesPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		// pzr:ext D031 a mod widens the zombies' hearing by doubling the radius factors in their tunables
		let mut tunables = ctx.resources.write::<ZombieTunables>().expect("the zombies' tunables");
		*tunables = widened(&tunables);
	}
}

/// The hearing of the zombies with the radius factors multiplied by [`KEEN_REACH_FACTOR`]; everything else as the original system does it.
// The parameters are the system's declared access, so their number is the scheduler's to limit (eight), not clippy's.
#[allow(clippy::too_many_arguments)]
pub fn keen_hearing(
	sounds: In<Sounds>,
	notices: In<SightNotices>,
	terrain: Res<Terrain>,
	tunables: Res<ZombieTunables>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut zombies: Query<(Entity, &Position, &ZombieStats, &Mind)>,
	mut responses: Out<HearingResponses>,
) {
	if sounds.0.is_empty() {
		return;
	}
	let keen = widened(&tunables);
	let world = terrain.view();
	let env = step_env(&time, &keen, &*world, (&[], &sounds.0));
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

/// The tunables with every hearing radius factor multiplied.
fn widened(tunables: &ZombieTunables) -> ZombieTunables {
	let mut keen = tunables.clone();
	for factor in &mut keen.hearing.radius_multiplier_by_stat {
		*factor *= KEEN_REACH_FACTOR;
	}
	keen
}
