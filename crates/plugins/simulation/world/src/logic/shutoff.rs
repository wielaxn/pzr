//! The day the public water, the public electricity and the alarm batteries stop, drawn when a world begins (spec
//! data/sandbox-options.md D5; sim/electricity-generators.md E1, sim/fluids-water.md for what the days mean).
//!
//! The sandbox option of each gives a mode; the mode gives a range of days and the world draws one day from it with
//! its own random stream. `pz-data-options` reads the options; the draw is a rule of the world's start-up, so it is here.
//! The world plugin hands the drawn days to the app as the [`ShutoffDays`] resource (`WorldPlugin::drawing_shutoff_days`).

use pz_core::{WorldRng, WorldSeed};

/// The answer for "never" in the shutoff modes (D5).
pub const NEVER_DAYS: i64 = 2_147_483_647;

/// Where the shutoff draws' random streams start among the streams of the world's seed. Far above any tick number, because the
/// per-tick seeds are streams of the same seed numbered by tick.
const SHUTOFF_STREAM_BASE: u64 = 1 << 62;
const HOURS_PER_DAY: f64 = 24.0;

/// A shutoff mode of water, electricity or alarm decay (D5): a range of days drawn uniformly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutoffKind {
	Water,
	Electricity,
	AlarmDecay,
}

impl ShutoffKind {
	/// This kind's own random stream for a world's seed.
	fn stream(
		self,
		seed: &WorldSeed,
	) -> WorldRng {
		WorldRng::for_stream(seed.number() as u64, SHUTOFF_STREAM_BASE + self as u64)
	}
}

/// D5: the inclusive range of days a mode draws from, `Some((NEVER, NEVER))` for never, and `None` for the
/// "don't shut off" modes (water and electricity answer -1, alarm decay 0).
pub fn shutoff_range(
	kind: ShutoffKind,
	mode: i64,
) -> Option<(i64, i64)> {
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
pub fn random_shutoff_days(
	kind: ShutoffKind,
	mode: i64,
	rng: &mut WorldRng,
) -> i64 {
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

/// The three sandbox choices (`WaterShut`, `ElecShut` and the alarm decay choice) a world is made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutoffModes {
	pub water: i64,
	pub electricity: i64,
	pub alarm_decay: i64,
}

/// The days drawn for a world: the number the running rules read as the water, grid and alarm battery modifiers (E1: the grid works
/// while the world's age is at most the electricity days times 24 hours).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutoffDays {
	pub water: i64,
	pub electricity: i64,
	pub alarm_decay: i64,
}

impl ShutoffDays {
	/// Draws the three days of a new world from its seed, each from its own stream, so the same seed and modes give the same days.
	pub fn draw(
		modes: ShutoffModes,
		seed: &WorldSeed,
	) -> ShutoffDays {
		let day =
			|kind: ShutoffKind, mode: i64| random_shutoff_days(kind, mode, &mut kind.stream(seed));
		ShutoffDays {
			water: day(ShutoffKind::Water, modes.water),
			electricity: day(ShutoffKind::Electricity, modes.electricity),
			alarm_decay: day(ShutoffKind::AlarmDecay, modes.alarm_decay),
		}
	}

	/// E1: the public grid works while the world's age in hours is at most the electricity days times 24, inclusive. Days of 0 or -1
	/// mean off from the first update (on at age 0 exactly, for 0).
	pub fn grid_works_at(
		&self,
		age_hours: f64,
	) -> bool {
		age_hours <= self.electricity as f64 * HOURS_PER_DAY
	}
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
		assert_eq!(random_shutoff_days(ShutoffKind::Water, 9, &mut rng), NEVER_DAYS);
		assert_eq!(random_shutoff_days(ShutoffKind::Water, 1, &mut rng), -1);
		assert_eq!(random_shutoff_days(ShutoffKind::AlarmDecay, 1, &mut rng), 0);
	}

	const MODES: ShutoffModes = ShutoffModes {
		water: 4,
		electricity: 6,
		alarm_decay: 5,
	};

	#[test]
	fn the_same_seed_and_modes_give_the_same_days() {
		let seed = WorldSeed::new("shutoff");
		assert_eq!(ShutoffDays::draw(MODES, &seed), ShutoffDays::draw(MODES, &seed));
	}

	#[test]
	fn another_seed_gives_other_days_for_wide_modes() {
		let first = ShutoffDays::draw(MODES, &WorldSeed::new("one"));
		let drawn_elsewhere = (0..20)
			.map(|n| ShutoffDays::draw(MODES, &WorldSeed::new(format!("seed{n}"))))
			.any(|days| days != first);
		assert!(drawn_elsewhere);
	}

	#[test]
	fn each_day_comes_from_its_own_modes_range() {
		for n in 0..50 {
			let days = ShutoffDays::draw(MODES, &WorldSeed::new(format!("range{n}")));
			assert!((0..=179).contains(&days.water));
			assert!((14..=1799).contains(&days.electricity));
			assert!((0..=359).contains(&days.alarm_decay));
		}
	}

	#[test]
	fn the_modes_without_a_range_draw_the_fallbacks_and_never_is_never() {
		let modes = ShutoffModes {
			water: 1,
			electricity: 9,
			alarm_decay: 1,
		};
		let days = ShutoffDays::draw(modes, &WorldSeed::default());
		assert_eq!((days.water, days.electricity, days.alarm_decay), (-1, NEVER_DAYS, 0));
	}

	#[test]
	fn the_grid_works_up_to_the_last_hour_of_its_day_inclusive() {
		let days = ShutoffDays {
			water: 0,
			electricity: 5,
			alarm_decay: 0,
		};
		assert!(days.grid_works_at(120.0));
		assert!(!days.grid_works_at(120.01));
		let at_once = ShutoffDays {
			electricity: 0,
			..days
		};
		assert!(at_once.grid_works_at(0.0));
		assert!(!at_once.grid_works_at(0.01));
		assert!(
			!ShutoffDays {
				electricity: -1,
				..days
			}
			.grid_works_at(0.0)
		);
		assert!(
			ShutoffDays {
				electricity: NEVER_DAYS,
				..days
			}
			.grid_works_at(1.0e9)
		);
	}
}
