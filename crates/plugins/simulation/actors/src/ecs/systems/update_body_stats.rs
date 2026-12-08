//! Characters stage: the body statistics move by one update's share (spec body-skills B1 to B7).

use pz_climate::WorldClock;
use pz_entities::{Query, Res};
use pz_time::UpdatePacing;

use crate::ecs::components::character::Surroundings;
use crate::ecs::resources::options::SimOptions;
use crate::ecs::resources::tunables::SimTunables;
use crate::logic::body_rates::{BodyConditions, update_body_stats_with};
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::stats::BodyStats;
use crate::logic::traits::TraitSet;

/// Moves every character's statistics by this update's share, for the conditions the options and its surroundings give.
pub fn update_body_stats(
	pacing: Res<UpdatePacing>,
	clock: Res<WorldClock>,
	options: Res<SimOptions>,
	tunables: Res<SimTunables>,
	mut characters: Query<(&mut BodyStats, &TraitSet, &Surroundings, &BodyHealth)>,
) {
	// pzr:dev D010 a character whose body, moodles or carry state changed is not marked for replication; no replication layer exists yet
	for (stats, traits, surroundings, body) in characters.iter() {
		// A dead body is frozen (player-death PE3).
		if body.death.dead {
			continue;
		}
		let conditions = BodyConditions {
			multiplier: pacing.raw() as f32,
			day_length_minutes: clock.minutes_per_day(),
			stats_decrease: options.stats_decrease,
			sleep_rules: options.sleep_rules,
			in_room: surroundings.in_room,
		};
		update_body_stats_with(stats, *traits, &conditions, &tunables.body);
	}
}
