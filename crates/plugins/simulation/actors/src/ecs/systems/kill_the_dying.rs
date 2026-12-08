//! Characters stage: a character whose overall health is 0 is killed, and a dead character shows the Dead or Zombie moodle only (spec
//! player-death PE3; player-danger DG14, DG15).

use pz_entities::hecs::Entity;
use pz_entities::{Query, ResMut};

use crate::ecs::components::character_state::CharacterState;
use crate::ecs::components::local_player::LocalPlayer;
use crate::ecs::resources::death_reports::{DeathReport, DeathReports};
use crate::logic::body_health::body_state::BodyHealth;
use crate::logic::death::dead_moodles::show_dead_moodles;
use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::moodles::Moodles;

/// Runs the kill call of each character that just reached 0 health (once), counts the updates of the dead and shows their moodles.
pub fn kill_the_dying(
	mut reports: ResMut<DeathReports>,
	mut characters: Query<(
		Entity,
		&mut BodyHealth,
		&mut Moodles,
		&ExtraStats,
		Option<&mut CharacterState>,
		Option<&LocalPlayer>,
	)>,
) {
	for (character, body, moodles, extra, state, local) in characters.iter() {
		let overall = body.overall;
		let record = &mut body.death;
		if !record.dead && overall <= 0.0 {
			if record.kill() {
				reports.push(DeathReport::Killed {
					character,
					killer: record.killer,
				});
			}
			if let Some(state) = state {
				state.dead = true;
			}
			// A character that no animation plays (a script-made one) lies where it fell at once; the local player lies when its death animation has.
			record.lying = local.is_none();
		}
		if record.dead {
			record.updates_dead += 1;
			show_dead_moodles(moodles, extra.get(ExtraStat::ZombieInfection), false);
		}
	}
}
