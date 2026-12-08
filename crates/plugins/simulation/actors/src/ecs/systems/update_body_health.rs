//! Characters stage: the body's health moves by one update's share (spec injury-medicine D1 to D16, H1 to H3, M2, M3; player-danger DG11).

use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{Query, Res, ResMut, Time};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_time::UpdatePacing;

use crate::ecs::resources::damage_events::DamageEvents;
use crate::ecs::resources::options::SimOptions;
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::update::update_body_once;
use crate::logic::body_parts::Injuries;
use crate::logic::extra_stats::ExtraStats;
use crate::logic::moodles::Moodles;

/// Runs one update of the health of every character's body and reports what it lost.
pub fn update_body_health(
	pacing: Res<UpdatePacing>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	options: Res<SimOptions>,
	mut events: ResMut<DamageEvents>,
	mut characters: Query<(Entity, &mut Injuries, &mut BodyHealth, &mut Moodles, &ExtraStats)>,
) {
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Characters);
	for (character, injuries, body, moodles, extra) in characters.iter() {
		// A dead body is frozen (player-death PE3).
		if body.death.dead {
			continue;
		}
		let mut rng = WorldRng::for_stream(phase_seed, character.to_bits().get());
		let lost = update_body_once(
			injuries,
			body,
			moodles,
			extra,
			pacing.raw(),
			options.danger.wound_infection_factor,
			&mut rng,
		);
		events.record(character, lost);
	}
}
