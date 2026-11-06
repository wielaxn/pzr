//! The day the public water, the public electricity and the alarm batteries stop, drawn when a world begins (spec
//! data/sandbox-options.md D5; sim/electricity-generators.md E1, sim/fluids-water.md for what the days mean).
//!
//! The sandbox option of each gives a mode; the mode gives a range of days and the world draws one day from it with
//! its own random stream. `pz-data-options` reads the options; the draw is a rule of the world's start-up, so it is here.

use pz_core::WorldRng;

/// The answer for "never" in the shutoff modes (D5).
pub const NEVER_DAYS: i64 = 2_147_483_647;

/// A shutoff mode of water, electricity or alarm decay (D5): a range of days drawn uniformly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutoffKind {
	Water,
	Electricity,
	AlarmDecay,
}

/// D5: the inclusive range of days a mode draws from, `Some((NEVER, NEVER))` for never, and `None` for the
/// "don't shut off" modes (water and electricity answer -1, alarm decay 0).
pub fn shutoff_range(kind: ShutoffKind, mode: i64) -> Option<(i64, i64)> {
	let low_end = match kind {
		ShutoffKind::Electricity => 14,
		_ => 0,
	};
	match (kind, mode) {
		(_, 2) => Some((low_end, 29)),
		(_, 3) => Some((low_end, 59)),
		(_, 4) => Some((low_end, 179)),
		(_, 5) => Some((low_end, 359)),
		(_, 6) => Some((low_end, 1799)),
		(ShutoffKind::AlarmDecay, _) => None,
		(_, 7) => Some((60, 179)),
		(_, 8) => Some((180, 359)),
		(_, 9) => Some((NEVER_DAYS, NEVER_DAYS)),
		_ => None,
	}
}

/// D5: the number of days until the shutoff, drawn uniformly from the mode's range; -1 (water, electricity) or 0
/// (alarm decay) when the mode has no range.
pub fn random_shutoff_days(kind: ShutoffKind, mode: i64, rng: &mut WorldRng) -> i64 {
	let fallback = if kind == ShutoffKind::AlarmDecay {
		0
	} else {
		-1
	};
	let Some((low, high)) = shutoff_range(kind, mode) else {
		return fallback;
	};
	rng.int_in_range(low, high).unwrap_or(fallback)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn shutoff_draws_stay_inside_the_mode_range() {
		let mut rng = WorldRng::from_seed(7);
		for (kind, mode, low, high) in [
			(ShutoffKind::Water, 2, 0, 29),
			(ShutoffKind::Electricity, 3, 14, 59),
			(ShutoffKind::Water, 7, 60, 179),
			(ShutoffKind::AlarmDecay, 4, 0, 179),
		] {
			for _ in 0..200 {
				let days = random_shutoff_days(kind, mode, &mut rng);
				assert!((low..=high).contains(&days), "{kind:?} {mode}: {days}");
			}
		}
		assert_eq!(
			random_shutoff_days(ShutoffKind::Water, 9, &mut rng),
			NEVER_DAYS
		);
		assert_eq!(random_shutoff_days(ShutoffKind::Water, 1, &mut rng), -1);
		assert_eq!(random_shutoff_days(ShutoffKind::AlarmDecay, 1, &mut rng), 0);
	}
}
