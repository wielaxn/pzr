//! Characters stage: the zombie infection of each body runs one update: it starts when a part is infected, its statistic follows the hours, the
//! health curve pulls the body down and the end kills (spec player-danger DG12; the fake infection's fever PQ3).

use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{Query, Res, Time};
use pz_stages::{SimStage, WorldSeedNumber};
use pz_time::UpdatePacing;

use crate::ecs::components::known_traits::KnownTraits;
use crate::ecs::resources::options::SimOptions;
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::body_health::zombie_infection::{
	LETHAL_LOSS, draw_duration_hours, health_ceiling, infection_statistic, infection_traits_of,
	injuries_carry_fake_infection, next_fever,
};
use crate::logic::body_parts::Injuries;
use crate::logic::extra_stats::{ExtraStat, ExtraStats};

/// Runs one update of the zombie infection of every living character.
pub fn update_zombie_infection(
	pacing: Res<UpdatePacing>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	options: Res<SimOptions>,
	mut characters: Query<(
		Entity,
		&mut Injuries,
		&mut BodyHealth,
		&mut ExtraStats,
		Option<&KnownTraits>,
	)>,
) {
	let phase_seed = seed.phase_seed(time.ticks(), SimStage::Characters);
	for (character, injuries, body, extra, known) in characters.iter() {
		if body.death.dead {
			continue;
		}
		if !body.infection.infected {
			let mut rng = WorldRng::for_stream(phase_seed, character.to_bits().get());
			let duration = draw_duration_hours(
				options.danger.mortality,
				infection_traits_of(known),
				&mut rng,
			);
			body.infection
				.start_if_infected_part(injuries, body.hours_survived, duration);
		}
		if body.infection.infected {
			run_infection(injuries, body, extra);
		} else if injuries_carry_fake_infection(injuries) {
			run_fever(body, extra, pacing.raw());
		}
	}
}

/// DG12: the statistic follows the progress, the body is pulled down to the curve, and at the end the lethal loss is taken.
fn run_infection(injuries: &mut Injuries, body: &mut BodyHealth, extra: &mut ExtraStats) {
	let progress = body.infection.progress(body.hours_survived);
	extra.set(
		ExtraStat::ZombieInfection,
		f64::from(infection_statistic(progress)),
	);
	if progress >= 1.0 {
		injuries.reduce_general_health(LETHAL_LOSS);
	} else if let Some(allowed) = health_ceiling(progress) {
		let overall = f64::from(injuries.overall_health());
		if overall > allowed {
			injuries.reduce_general_health(overall - allowed);
		}
	}
	body.overall = injuries.overall_health();
}

/// PQ3: the fever of a fake infection grows and falls.
fn run_fever(body: &mut BodyHealth, extra: &mut ExtraStats, multiplier: f64) {
	let (fever, falling) = next_fever(
		extra.get(ExtraStat::ZombieFever),
		body.infection.fever_falling,
		multiplier,
	);
	body.infection.fever_falling = falling;
	extra.set(ExtraStat::ZombieFever, f64::from(fever));
}
