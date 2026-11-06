//! The timing of a zombie's reaction to a sound (spec `sim/noise-hearing.md` N6; ledger `sim.zombies.hearing.002`).
//!
//! The zombie leaves the idle state 0 to 0.8 s after the sound (median 0.55), plays the alerted turn for 2.1 to 3.75 s (median 2.65)
//! and then walks. Both durations are drawn from the deciles of the oracle's 181 reactions.

use pz_core::WorldRng;

use crate::tunables::ReactionTunables;

/// The two draws of one reaction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reaction {
	/// Seconds from the sound until the zombie leaves the idle state and begins to turn.
	pub leave_idle_s: f64,
	/// Seconds the turn lasts.
	pub turn_s: f64,
}

/// Draws a reaction.
pub fn draw_reaction(tunables: &ReactionTunables, rng: &mut WorldRng) -> Reaction {
	Reaction {
		leave_idle_s: from_deciles(&tunables.leave_idle_deciles_s, rng.unit_f64()),
		turn_s: from_deciles(&tunables.turn_duration_deciles_s, rng.unit_f64()),
	}
}

/// The value at quantile `unit` (0 to 1) of a distribution given by its deciles, straight between neighbouring deciles.
pub fn from_deciles(deciles: &[f64; 11], unit: f64) -> f64 {
	let position = unit.clamp(0.0, 1.0) * 10.0;
	let below = (position.floor() as usize).min(9);
	let along = position - below as f64;
	deciles[below] + (deciles[below + 1] - deciles[below]) * along
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec: noise-hearing N6: the leave-idle delay lies in 0 to 0.8 s with median about 0.5; the turn in 2.1 to 3.75 s, median 2.65.
	#[test]
	fn draws_stay_in_the_measured_ranges_with_the_measured_medians() {
		let tunables = ReactionTunables::default();
		let mut rng = WorldRng::from_seed(11);
		let reactions: Vec<Reaction> = (0..4000)
			.map(|_| draw_reaction(&tunables, &mut rng))
			.collect();
		assert!(
			reactions
				.iter()
				.all(|r| (0.0..=0.8).contains(&r.leave_idle_s))
		);
		assert!(reactions.iter().all(|r| (2.1..=3.75).contains(&r.turn_s)));
		let median = |mut values: Vec<f64>| {
			values.sort_by(f64::total_cmp);
			values[values.len() / 2]
		};
		let leave = median(reactions.iter().map(|r| r.leave_idle_s).collect());
		let turn = median(reactions.iter().map(|r| r.turn_s).collect());
		assert!((0.45..0.6).contains(&leave), "{leave}");
		assert!((2.5..2.85).contains(&turn), "{turn}");
	}

	#[test]
	fn the_ends_of_the_unit_interval_give_the_ends_of_the_range() {
		let deciles = ReactionTunables::default().turn_duration_deciles_s;
		assert_eq!(from_deciles(&deciles, 0.0), 2.1);
		assert_eq!(from_deciles(&deciles, 1.0), 3.75);
	}
}
