//! The base rates as tunables (spec `sim/tunable-constants.md` T1, T4): the defaults are the vanilla numbers, a
//! table with a doubled key doubles the matching rate, and a missing key is a start-up error. The expected numbers
//! are the spec's and body-skills' (shipped table values), written out here, not read from the code under test.

use std::collections::HashMap;

use pz_actors::body_rates::{
	BodyConditions, SleepRules, StatsDecrease, update_body_stats, update_body_stats_with,
};
use pz_actors::stats::{BodyStats, Stat};
use pz_actors::traits::TraitSet;
use pz_actors::tunables::{
	BOREDOM_DECREASE_KEY, BOREDOM_INCREASE_KEY, FATIGUE_INCREASE_KEY, HUNGER_INCREASE_KEY,
	IDLE_INCREASE_KEY, STRESS_DECREASE_KEY, THIRST_INCREASE_KEY, TableLookup, Tunables,
};

const SEVEN_KEYS: [&str; 7] = [
	HUNGER_INCREASE_KEY,
	THIRST_INCREASE_KEY,
	FATIGUE_INCREASE_KEY,
	STRESS_DECREASE_KEY,
	BOREDOM_INCREASE_KEY,
	BOREDOM_DECREASE_KEY,
	IDLE_INCREASE_KEY,
];

struct FakeTable(HashMap<&'static str, f64>);

impl TableLookup for FakeTable {
	fn number(
		&self,
		key: &str,
	) -> Option<f64> {
		self.0.get(key).copied()
	}
}

/// The shipped table's values for the seven keys.
fn vanilla_table() -> FakeTable {
	FakeTable(HashMap::from([
		(HUNGER_INCREASE_KEY, 0.0000032 * 3.0),
		(THIRST_INCREASE_KEY, 0.0000040 * 2.0),
		(FATIGUE_INCREASE_KEY, 0.0000345),
		(STRESS_DECREASE_KEY, 0.00003),
		(BOREDOM_INCREASE_KEY, 0.001),
		(BOREDOM_DECREASE_KEY, 0.0385),
		(IDLE_INCREASE_KEY, 0.0005),
	]))
}

fn table_with_doubled(key: &'static str) -> FakeTable {
	let mut table = vanilla_table();
	*table.0.get_mut(key).unwrap() *= 2.0;
	table
}

fn conditions(in_room: bool) -> BodyConditions {
	BodyConditions {
		multiplier: 4.5,
		day_length_minutes: 90.0,
		stats_decrease: StatsDecrease::Normal,
		sleep_rules: SleepRules {
			sleep_allowed: true,
			sleep_needed: true,
		},
		in_room,
	}
}

/// A character part-way through every statistic, so each rate has something to act on.
fn mid_range_stats() -> BodyStats {
	let mut stats = BodyStats::new();
	stats.set(Stat::Stress, 0.5);
	stats.set(Stat::Boredom, 0.5);
	stats.set(Stat::Idleness, 0.5);
	stats
}

fn change_in_one_update(
	stat: Stat,
	in_room: bool,
	rates: &Tunables,
) -> f64 {
	let mut stats = mid_range_stats();
	let before = f64::from(stats.get(stat));
	update_body_stats_with(&mut stats, TraitSet::new(), &conditions(in_room), rates);
	f64::from(stats.get(stat)) - before
}

#[test]
fn defaults_are_the_vanilla_rates() {
	let rates = Tunables::default();
	assert_eq!(rates.hunger_increase, 0.0000032 * 3.0);
	assert_eq!(rates.thirst_increase, 0.0000040 * 2.0);
	assert_eq!(rates.fatigue_increase, 0.0000345);
	assert_eq!(rates.stress_decrease, 0.00003);
	assert_eq!(rates.boredom_increase, 0.001);
	assert_eq!(rates.boredom_decrease, 0.0385);
	assert_eq!(rates.idle_increase, 0.0005);
}

#[test]
fn the_vanilla_table_gives_the_default_and_the_same_updates() {
	let rates = Tunables::from_table(&vanilla_table()).unwrap();
	assert_eq!(rates, Tunables::default());
	for in_room in [true, false] {
		let mut plain = mid_range_stats();
		let mut tuned = mid_range_stats();
		for _ in 0..500 {
			update_body_stats(&mut plain, TraitSet::new(), &conditions(in_room));
			update_body_stats_with(&mut tuned, TraitSet::new(), &conditions(in_room), &rates);
		}
		assert_eq!(plain, tuned);
	}
}

/// Doubling one table key doubles the change of the statistic it drives, and the key is read for that statistic.
fn assert_doubling_doubles(
	key: &'static str,
	stat: Stat,
	in_room: bool,
) {
	let vanilla = change_in_one_update(stat, in_room, &Tunables::default());
	let rates = Tunables::from_table(&table_with_doubled(key)).unwrap();
	let doubled = change_in_one_update(stat, in_room, &rates);
	let tolerance = vanilla.abs() * 1e-3;
	assert!(
		vanilla != 0.0 && (doubled - 2.0 * vanilla).abs() <= tolerance,
		"{key}: vanilla {vanilla}, doubled {doubled}"
	);
}

#[test]
fn doubling_each_key_doubles_its_rate() {
	assert_doubling_doubles(HUNGER_INCREASE_KEY, Stat::Hunger, true);
	assert_doubling_doubles(THIRST_INCREASE_KEY, Stat::Thirst, true);
	assert_doubling_doubles(FATIGUE_INCREASE_KEY, Stat::Fatigue, true);
	assert_doubling_doubles(STRESS_DECREASE_KEY, Stat::Stress, true);
	assert_doubling_doubles(BOREDOM_INCREASE_KEY, Stat::Boredom, true);
	assert_doubling_doubles(BOREDOM_DECREASE_KEY, Stat::Boredom, false);
	assert_doubling_doubles(IDLE_INCREASE_KEY, Stat::Idleness, true);
}

#[test]
fn a_doubled_hunger_rate_changes_hunger_and_not_thirst() {
	let rates = Tunables::from_table(&table_with_doubled(HUNGER_INCREASE_KEY)).unwrap();
	let thirst = change_in_one_update(Stat::Thirst, true, &rates);
	assert_eq!(thirst, change_in_one_update(Stat::Thirst, true, &Tunables::default()));
}

#[test]
fn a_missing_key_is_a_start_up_error_naming_it() {
	for key in SEVEN_KEYS {
		let mut table = vanilla_table();
		table.0.remove(key);
		let error = Tunables::from_table(&table).unwrap_err();
		assert_eq!(error.key(), key);
	}
}
