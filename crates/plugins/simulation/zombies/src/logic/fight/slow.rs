//! What a sprinter's attack does to the one it attacks (spec `sim/zombie-catalogue.md` ZC5; "Oracle runs", ZC-RUN-1).
//!
//! While a sprinter's attack goes on, the target's slow factor rises from 0.03 by 0.022 an update to 0.5 (in 22 updates) and its slow timer
//! from 30.8 by 0.78 an update to 60 (8 of 8 sprinter trials, at 60 updates a second). A shambler's or a crawler's attack changes neither (16 of 16).

use crate::logic::fight::tunables::{MEASURED_UPDATES_PER_SECOND, SlowTunables};
use crate::logic::stats::SpeedKind;

/// How slowed the attacked character is, and for how long the slowing is kept.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AttackSlow {
	/// 0 is no slowing, 0.5 the most.
	pub factor: f64,
	/// The timer, in the measured update units; 0 before the first slowing.
	pub timer: f64,
}

/// The slowing after one update of an attack by a zombie of `kind`, at `ticks_per_second` updates a second.
pub fn slowed_by_attack(
	slow: AttackSlow,
	kind: SpeedKind,
	ticks_per_second: f64,
	tunables: &SlowTunables,
) -> AttackSlow {
	if kind != SpeedKind::Sprinter {
		return slow;
	}
	let scale = MEASURED_UPDATES_PER_SECOND / ticks_per_second;
	if slow.timer == 0.0 {
		return AttackSlow {
			factor: tunables.first_factor,
			timer: tunables.first_timer,
		};
	}
	AttackSlow {
		factor: (slow.factor + tunables.factor_rise * scale).min(tunables.factor_cap),
		timer: (slow.timer + tunables.timer_rise * scale).min(tunables.timer_cap),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn run(
		kind: SpeedKind,
		updates: usize,
		rate: f64,
	) -> AttackSlow {
		let tunables = SlowTunables::default();
		let mut slow = AttackSlow::default();
		for _ in 0..updates {
			slow = slowed_by_attack(slow, kind, rate, &tunables);
		}
		slow
	}

	// ZC-RUN-1: the factor starts at 0.03, rises 0.022 an update and stops at 0.5 after 22 updates; the timer starts at 30.8, rises 0.78 and stops at 60.
	#[test]
	fn a_sprinters_attack_raises_the_factor_and_the_timer_to_their_caps() {
		let first = run(SpeedKind::Sprinter, 1, 60.0);
		assert_eq!((first.factor, first.timer), (0.03, 30.8));
		let second = run(SpeedKind::Sprinter, 2, 60.0);
		assert!((second.factor - 0.052).abs() < 1e-12 && (second.timer - 31.58).abs() < 1e-9);
		let capped = run(SpeedKind::Sprinter, 23, 60.0);
		assert_eq!((capped.factor, capped.timer > 47.0), (0.5, true));
		let end = run(SpeedKind::Sprinter, 80, 60.0);
		assert_eq!((end.factor, end.timer), (0.5, 60.0));
	}

	// ZC-RUN-1: shamblers and fast shamblers and crawlers never change either (8 of 8 trials each).
	#[test]
	fn other_kinds_never_slow_the_target() {
		for kind in [SpeedKind::Shambler, SpeedKind::FastShambler, SpeedKind::Crawler] {
			assert_eq!(run(kind, 60, 60.0), AttackSlow::default());
		}
	}

	// At half the update rate each update rises twice as much, so a second changes the same.
	#[test]
	fn a_slower_update_rises_in_bigger_steps() {
		let slow = run(SpeedKind::Sprinter, 2, 30.0);
		assert!((slow.factor - (0.03 + 0.044)).abs() < 1e-12);
	}
}
