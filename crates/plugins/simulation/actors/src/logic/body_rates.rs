//! How the body statistics of an idle, awake character change in one update (spec body-skills B0 to B7).
//!
//! The character here stands still in or out of a room, with no wounds, no sounds around and no vehicle; that is
//! all the spec covers. Sleeping, moving, sitting, being well fed and the other sources of stress are not here.
//! Every statistic is held as a 32-bit float; the rates are worked out in double precision and rounded when stored.
//! The seven base rates are [`Tunables`] fields (a Lua mod can change them); the factors below are engine constants.

use crate::logic::stats::{BodyStats, Stat};
use crate::logic::traits::{Trait, TraitSet};
use crate::logic::tunables::Tunables;

/// B5: idleness grows by a third of the base rate.
const IDLENESS_DIVISOR: f64 = 3.0;
/// B5: outdoors, boredom falls at a tenth of its base decrease.
const OUTDOORS_BOREDOM_FACTOR: f32 = 0.1;
/// The game clock runs 30 game minutes per real minute of day length times this (spec B0, `dmpd = 30 / minutes per day`).
const DAY_LENGTH_REFERENCE_MINUTES: f64 = 30.0;

/// B1: Hearty Appetite multiplies hunger gain by this.
const HEARTY_APPETITE_FACTOR: f32 = 1.5;
/// B1: Light Eater multiplies hunger gain by this.
const LIGHT_EATER_FACTOR: f32 = 0.75;
/// B2: High Thirst multiplies thirst gain by this.
const HIGH_THIRST_FACTOR: f64 = 2.0;
/// B2: Low Thirst multiplies thirst gain by this.
const LOW_THIRST_FACTOR: f64 = 0.5;
/// B2: the thermoregulator's fluids multiplier, measured at exactly 1.
const FLUIDS_MULTIPLIER: f64 = 1.0;
/// B3: Needs Less Sleep multiplies fatigue gain by this.
const NEEDS_LESS_SLEEP_FACTOR: f32 = 0.7;
/// B3: Needs More Sleep multiplies fatigue gain by this.
const NEEDS_MORE_SLEEP_FACTOR: f32 = 1.3;
/// B3: fatigue gain never drops below this share of the base rate, however rested.
const FATIGUE_GAIN_FLOOR: f32 = 0.3;
/// B3: the thermoregulator's fatigue multiplier is exactly 1 on a new character's first update. It then drifts up
/// by about 2e-6 per update, which the temperature spec will have to cover (fatigue reads compare to 1e-4).
const FATIGUE_THERMO_MULTIPLIER: f64 = 1.0;

/// The sandbox option `StatsDecrease` (spec B1): how fast hunger, thirst and fatigue build up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsDecrease {
	VeryFast,
	Fast,
	Normal,
	Slow,
	VerySlow,
}

impl StatsDecrease {
	/// The option as the sandbox stores it, 1 to 5.
	pub fn from_option_value(value: u8) -> Option<StatsDecrease> {
		match value {
			1 => Some(StatsDecrease::VeryFast),
			2 => Some(StatsDecrease::Fast),
			3 => Some(StatsDecrease::Normal),
			4 => Some(StatsDecrease::Slow),
			5 => Some(StatsDecrease::VerySlow),
			_ => None,
		}
	}

	/// B1: the multiplier on hunger, thirst and fatigue gain (measured).
	pub fn multiplier(self) -> f64 {
		match self {
			StatsDecrease::VeryFast => 2.0,
			StatsDecrease::Fast => 1.6,
			StatsDecrease::Normal => 1.0,
			StatsDecrease::Slow => 0.8,
			StatsDecrease::VerySlow => 0.65,
		}
	}
}

/// The server options that decide whether fatigue builds up at all (spec B3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SleepRules {
	pub sleep_allowed: bool,
	pub sleep_needed: bool,
}

impl SleepRules {
	/// Fatigue only builds up where sleeping is both allowed and needed. The stock default is neither.
	fn fatigue_builds_up(self) -> bool {
		self.sleep_allowed && self.sleep_needed
	}
}

/// What one update depends on besides the character's own statistics and traits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyConditions {
	/// The raw multiplier of this update (B0, `m`).
	pub multiplier: f32,
	/// Length of a game day in real minutes (90 by default).
	pub day_length_minutes: f64,
	pub stats_decrease: StatsDecrease,
	pub sleep_rules: SleepRules,
	/// Whether the character stands inside a room (B5).
	pub in_room: bool,
}

/// The numbers every rate shares, worked out once per update.
struct Pace<'a> {
	rates: &'a Tunables,
	multiplier: f64,
	/// B0: the day-length factor `30 / minutes per day`, held as a 32-bit float.
	day_length_factor: f64,
	stats_decrease: f64,
}

impl<'a> Pace<'a> {
	fn of(
		conditions: &BodyConditions,
		rates: &'a Tunables,
	) -> Pace<'a> {
		let day_length_factor = DAY_LENGTH_REFERENCE_MINUTES / conditions.day_length_minutes;
		Pace {
			rates,
			multiplier: f64::from(conditions.multiplier),
			day_length_factor: f64::from(day_length_factor as f32),
			stats_decrease: conditions.stats_decrease.multiplier(),
		}
	}
}

/// One update of an idle awake character with the vanilla base rates (see [`update_body_stats_with`]).
pub fn update_body_stats(
	stats: &mut BodyStats,
	traits: TraitSet,
	conditions: &BodyConditions,
) {
	update_body_stats_with(stats, traits, conditions, &Tunables::default());
}

/// One update of an idle awake character (B7 fixes the order, which matters over many updates), with the base rates
/// copied from the Lua table at start-up.
pub fn update_body_stats_with(
	stats: &mut BodyStats,
	traits: TraitSet,
	conditions: &BodyConditions,
	rates: &Tunables,
) {
	let pace = Pace::of(conditions, rates);
	update_boredom(stats, conditions.in_room, &pace);
	update_thirst(stats, traits, &pace);
	reset_fatigue_unless_sleep_is_needed(stats, conditions.sleep_rules);
	update_stress(stats, &pace);
	update_fatigue(stats, traits, &pace);
	update_hunger(stats, traits, &pace);
	update_idleness(stats, conditions.in_room, &pace);
}

/// B5: in a room boredom grows with the idleness of the previous update; outside it falls.
fn update_boredom(
	stats: &mut BodyStats,
	in_room: bool,
	pace: &Pace,
) {
	if in_room {
		let idleness = f64::from(stats.get(Stat::Idleness));
		stats.add(Stat::Boredom, pace.rates.boredom_increase * idleness * pace.multiplier);
	} else {
		let outdoors_factor = f64::from(OUTDOORS_BOREDOM_FACTOR);
		stats
			.remove(Stat::Boredom, pace.rates.boredom_decrease * outdoors_factor * pace.multiplier);
	}
}

/// B2: thirst gain, doubled by High Thirst and halved by Low Thirst.
fn update_thirst(
	stats: &mut BodyStats,
	traits: TraitSet,
	pace: &Pace,
) {
	let mut trait_factor = 1.0;
	if traits.has(Trait::HighThirst) {
		trait_factor *= HIGH_THIRST_FACTOR;
	}
	if traits.has(Trait::LowThirst) {
		trait_factor *= LOW_THIRST_FACTOR;
	}
	let gain = pace.rates.thirst_increase
		* pace.stats_decrease
		* pace.multiplier
		* FLUIDS_MULTIPLIER
		* pace.day_length_factor
		* trait_factor;
	stats.add(Stat::Thirst, gain);
}

/// B3: where sleeping is not allowed or not needed, fatigue is cleared before each update's increase.
fn reset_fatigue_unless_sleep_is_needed(
	stats: &mut BodyStats,
	rules: SleepRules,
) {
	if !rules.fatigue_builds_up() {
		stats.set(Stat::Fatigue, 0.0);
	}
}

/// B4: stress falls steadily.
fn update_stress(
	stats: &mut BodyStats,
	pace: &Pace,
) {
	stats.remove(
		Stat::Stress,
		pace.rates.stress_decrease * pace.multiplier * pace.day_length_factor,
	);
}

/// B3: fatigue gain, slower the more endurance is left (never below 0.3 of the base rate).
fn update_fatigue(
	stats: &mut BodyStats,
	traits: TraitSet,
	pace: &Pace,
) {
	let endurance_gain = (1.0 - stats.get(Stat::Endurance)).max(FATIGUE_GAIN_FLOOR);
	let gain = pace.rates.fatigue_increase
		* pace.stats_decrease
		* f64::from(endurance_gain)
		* pace.multiplier
		* pace.day_length_factor
		* sleep_need_factor(traits)
		* FATIGUE_THERMO_MULTIPLIER;
	stats.add(Stat::Fatigue, gain);
}

/// B3: the product of the sleep-need trait factors.
fn sleep_need_factor(traits: TraitSet) -> f64 {
	let mut factor = 1.0;
	if traits.has(Trait::NeedsLessSleep) {
		factor *= f64::from(NEEDS_LESS_SLEEP_FACTOR);
	}
	if traits.has(Trait::NeedsMoreSleep) {
		factor *= f64::from(NEEDS_MORE_SLEEP_FACTOR);
	}
	factor
}

/// B1: hunger gain, proportional to how far from starving the character is, scaled by the appetite traits.
fn update_hunger(
	stats: &mut BodyStats,
	traits: TraitSet,
	pace: &Pace,
) {
	let mut appetite = 1.0 - stats.get(Stat::Hunger);
	if traits.has(Trait::HeartyAppetite) {
		appetite *= HEARTY_APPETITE_FACTOR;
	}
	if traits.has(Trait::LightEater) {
		appetite *= LIGHT_EATER_FACTOR;
	}
	let gain = pace.rates.hunger_increase
		* pace.stats_decrease
		* f64::from(appetite)
		* pace.multiplier
		* pace.day_length_factor;
	stats.add(Stat::Hunger, gain);
}

/// B5: in a room idleness grows; outside it stays as it is.
fn update_idleness(
	stats: &mut BodyStats,
	in_room: bool,
	pace: &Pace,
) {
	if !in_room {
		return;
	}
	let gain =
		pace.rates.idle_increase / IDLENESS_DIVISOR * pace.multiplier * pace.day_length_factor;
	stats.add(Stat::Idleness, gain);
}
