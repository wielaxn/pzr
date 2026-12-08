//! Characters stage: a living character lives through one update's share of the world's hours (spec player-danger DG12, player-death PE9).

use pz_climate::WorldClock;
use pz_entities::{Query, Res};
use pz_time::UpdatePacing;

use crate::logic::body_health::body_state::BodyHealth;

/// Adds the hours of this update to the hours survived of every character that is alive.
// pzr:dev D1731 every living character counts its hours survived, a script-made one too; the stock's script-made player does not (P5.5), and nothing in ours tells it apart
pub fn count_hours_survived(
	pacing: Res<UpdatePacing>,
	clock: Res<WorldClock>,
	mut characters: Query<&mut BodyHealth>,
) {
	let hours = f64::from(clock.hours_per_update(pacing.raw()));
	for body in characters.iter() {
		if !body.death.dead {
			body.hours_survived += hours;
		}
	}
}
