//! How a part heals and what the wounds elsewhere cost it (spec injury-medicine H1 to H3, D6, D12; player-danger DG11 (6)).

/// H1: a part with no wound regains this much per update and unit of the raw multiplier.
const STANDARD_STEP: f64 = 0.002;
/// H2: the step while the Hungry, Thirst or Sick level is 2.
const REDUCED_STEP: f64 = 0.0013;
/// H2: the step while the level is 3.
const SEVERE_STEP: f64 = 0.0008;
/// H1: asleep the step is ten times the standard.
const SLEEPING_STEP: f64 = 0.02;
/// The Hungry or Thirst level at which health is not regained at all (DG11 (6)).
const STARVING_LEVEL: u8 = 4;
/// H2: Sick level 4 counts as no sickness for the step (a quirk of the original, Q159).
const SICK_LEVEL_THAT_DOES_NOT_SLOW: u8 = 4;
/// D6: an untouched part regains this much per update and unit of the multiplier while a bleeding part existed.
const REGENERATION_WHILE_BLEEDING: f64 = 0.000117;

/// The levels of the moodles that slow healing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Needs {
	pub hungry: u8,
	pub thirst: u8,
	pub sick: u8,
}

/// H1, H2: the standard step of one update by the Hungry, Thirst and Sick levels; 0 while Hungry or Thirst is at 4.
pub fn regeneration_step(
	multiplier: f64,
	needs: Needs,
	asleep: bool,
) -> f64 {
	if needs.hungry == STARVING_LEVEL || needs.thirst == STARVING_LEVEL {
		return 0.0;
	}
	if asleep {
		return SLEEPING_STEP * multiplier;
	}
	let sick = if needs.sick == SICK_LEVEL_THAT_DOES_NOT_SLOW {
		0
	} else {
		needs.sick
	};
	let worst = needs.hungry.max(needs.thirst).max(sick);
	let step = match worst {
		0 | 1 => STANDARD_STEP,
		2 => REDUCED_STEP,
		_ => SEVERE_STEP,
	};
	step * multiplier
}

/// What the wounds elsewhere leave to the parts, from the end of the previous update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WoundsElsewhere {
	pub multiplier: f64,
	/// How many parts carried a wound that takes health (D12).
	pub wounded_parts: u32,
	/// Some part bled (D6).
	pub bleeder_existed: bool,
}

impl WoundsElsewhere {
	/// H3, D6: what a part with no wound regains: the full step divided by one more than the wounded parts, or the small fixed amount while a
	/// part bleeds.
	pub fn untouched_part_gain(
		&self,
		step: f64,
	) -> f64 {
		if self.bleeder_existed {
			return REGENERATION_WHILE_BLEEDING * self.multiplier;
		}
		step / (1.0 + f64::from(self.wounded_parts))
	}

	/// D12: what a wounded part pays besides its steady loss: the step in its first update; later the step less the small gain while a
	/// part bled, or its share of the step among the wounded parts.
	pub fn wounded_part_cost(
		&self,
		step: f64,
		first_update: bool,
	) -> f64 {
		if first_update {
			return step;
		}
		if self.bleeder_existed {
			return step - REGENERATION_WHILE_BLEEDING * self.multiplier;
		}
		if self.wounded_parts > 0 {
			return step * (1.0 - 1.0 / f64::from(self.wounded_parts));
		}
		0.0
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn needs(
		hungry: u8,
		thirst: u8,
		sick: u8,
	) -> Needs {
		Needs {
			hungry,
			thirst,
			sick,
		}
	}

	// spec H2: levels 0 and 1 0.002, 2 0.0013, 3 0.0008, Hungry 3 with Thirst 3 counts once, Sick 4 is 0.002 again.
	#[test]
	fn the_step_follows_the_worst_level() {
		assert_eq!(regeneration_step(1.0, needs(1, 0, 0), false), 0.002);
		assert_eq!(regeneration_step(1.0, needs(0, 2, 0), false), 0.0013);
		assert_eq!(regeneration_step(1.0, needs(3, 3, 0), false), 0.0008);
		assert_eq!(regeneration_step(1.0, needs(0, 0, 4), false), 0.002);
		assert_eq!(regeneration_step(4.5, needs(0, 0, 3), false), 0.0008 * 4.5);
	}

	// spec H1, DG11 (6): asleep ten times; starving nothing, asleep too.
	#[test]
	fn sleep_is_ten_times_and_starving_is_nothing() {
		assert_eq!(regeneration_step(1.0, needs(0, 0, 0), true), 0.02);
		assert_eq!(regeneration_step(1.0, needs(4, 0, 0), false), 0.0);
		assert_eq!(regeneration_step(1.0, needs(0, 4, 0), true), 0.0);
	}

	// spec H3: one wound halves the step, two make it a third, nine a tenth; the first update gets all of it.
	#[test]
	fn wounds_elsewhere_slow_an_untouched_part() {
		let around = |wounded_parts| WoundsElsewhere {
			multiplier: 4.5,
			wounded_parts,
			bleeder_existed: false,
		};
		assert!((around(1).untouched_part_gain(0.009) - 0.0045).abs() < 1e-12);
		assert!((around(9).untouched_part_gain(0.009) - 0.0009).abs() < 1e-12);
	}

	// spec D12: a lone wound pays nothing besides its steady loss, two wounds half the step, the first update all of it.
	#[test]
	fn a_wounded_part_pays_its_share_of_the_step() {
		let around = |wounded_parts, bleeder_existed| WoundsElsewhere {
			multiplier: 1.0,
			wounded_parts,
			bleeder_existed,
		};
		assert_eq!(around(1, false).wounded_part_cost(0.002, false), 0.0);
		assert!((around(2, false).wounded_part_cost(0.002, false) - 0.001).abs() < 1e-12);
		assert_eq!(around(0, false).wounded_part_cost(0.002, true), 0.002);
		assert!((around(1, true).wounded_part_cost(0.002, false) - 0.001883).abs() < 1e-12);
	}
}
