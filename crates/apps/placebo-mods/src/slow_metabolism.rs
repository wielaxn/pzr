//! The slow-metabolism mod: the update of the body statistics replaced by one that runs at half the pace. It is a rule outside the
//! zombies, in the actors plugin, replaced through the public items of that plugin.

use pz_actors::body_rates::{BodyConditions, update_body_stats_with};
use pz_actors::stats::BodyStats;
use pz_actors::traits::TraitSet;
use pz_actors::{SimOptions, SimTunables, Surroundings};
use pz_climate::WorldClock;
use pz_entities::{Plugin, PluginCtx, Query, Res};
use pz_stages::SimStage;
use pz_time::UpdatePacing;

use pz_actors::ecs::systems::update_body_stats::update_body_stats;

/// The share of a normal update's pace the statistics move by.
pub const METABOLIC_SHARE: f32 = 0.5;

/// Replaces the body update with one at [`METABOLIC_SHARE`] of the pace.
pub struct SlowMetabolismPlugin;

impl Plugin for SlowMetabolismPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		// pzr:ext D032 a mod moves the body statistics at half the pace of the update; nothing else is touched
		ctx.add_system(SimStage::Characters, update_body_stats_slowly).replaces(update_body_stats);
	}
}

/// Moves every character's statistics by half this update's share.
pub fn update_body_stats_slowly(
	pacing: Res<UpdatePacing>,
	clock: Res<WorldClock>,
	options: Res<SimOptions>,
	tunables: Res<SimTunables>,
	mut characters: Query<(&mut BodyStats, &TraitSet, &Surroundings)>,
) {
	for (stats, traits, surroundings) in characters.iter() {
		let conditions = BodyConditions {
			multiplier: pacing.raw() as f32 * METABOLIC_SHARE,
			day_length_minutes: clock.minutes_per_day(),
			stats_decrease: options.stats_decrease,
			sleep_rules: options.sleep_rules,
			in_room: surroundings.in_room,
		};
		update_body_stats_with(stats, *traits, &conditions, &tunables.body);
	}
}
