//! Moodle levels: how many thresholds the driving statistic is strictly above (spec body-skills M1).
//!
//! Only the moodles whose thresholds were measured are here: the eleven of body-skills M1, endurance and heavy
//! load of movement-combat V1, and the injury moodles of injury-medicine M1 to M3. Hypothermia, windchill and the rest wait for their specs.

use crate::logic::stats::{BodyStats, Stat};

/// A moodle whose level follows one body statistic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoodleType {
	Hungry,
	Thirst,
	Tired,
	Bored,
	Unhappy,
	Stress,
	Panic,
	Wet,
	Drunk,
	Sick,
	Angry,
	/// Movement-combat V1: lower is worse, so the levels count the limits the statistic is at or below.
	Endurance,
	/// Movement-combat V1: follows the carried weight against the carrying limit, not a statistic.
	HeavyLoad,
	/// Injury-medicine M3: the number of bleeding parts, set by the body's update.
	Bleeding,
	/// Injury-medicine M2: how far overall health has fallen, set by the body's update.
	Injured,
	/// Injury-medicine M1: the Pain statistic, refreshed every 120th update.
	Pain,
	/// Player-danger DG15: a dead character that is not infected.
	Dead,
	/// Player-danger DG15: a dead character that is infected.
	Zombie,
	/// Player-danger DG11 (6), body-and-moodles BM7: the Food Eaten timer; the panel shows it from level 3.
	FoodEaten,
}

/// How many moodles are modelled.
const MOODLE_COUNT: usize = 19;
/// The thresholds of a moodle: low, moderate, high and maximum. A level is the number of them exceeded.
type Thresholds = [f32; 4];

impl MoodleType {
	/// Every modelled moodle, in storage order.
	pub const ALL: [MoodleType; MOODLE_COUNT] = [
		MoodleType::Hungry,
		MoodleType::Thirst,
		MoodleType::Tired,
		MoodleType::Bored,
		MoodleType::Unhappy,
		MoodleType::Stress,
		MoodleType::Panic,
		MoodleType::Wet,
		MoodleType::Drunk,
		MoodleType::Sick,
		MoodleType::Angry,
		MoodleType::Endurance,
		MoodleType::HeavyLoad,
		MoodleType::Bleeding,
		MoodleType::Injured,
		MoodleType::Pain,
		MoodleType::Dead,
		MoodleType::Zombie,
		MoodleType::FoodEaten,
	];

	/// The statistic the moodle follows; heavy load and the injury moodles follow none.
	pub fn driving_stat(self) -> Option<Stat> {
		let stat = match self {
			MoodleType::Hungry => Stat::Hunger,
			MoodleType::Thirst => Stat::Thirst,
			MoodleType::Tired => Stat::Fatigue,
			MoodleType::Bored => Stat::Boredom,
			MoodleType::Unhappy => Stat::Unhappiness,
			MoodleType::Stress => Stat::Stress,
			MoodleType::Panic => Stat::Panic,
			MoodleType::Wet => Stat::Wetness,
			MoodleType::Drunk => Stat::Intoxication,
			MoodleType::Sick => Stat::Sickness,
			MoodleType::Angry => Stat::Anger,
			MoodleType::Endurance => Stat::Endurance,
			MoodleType::HeavyLoad
			| MoodleType::Bleeding
			| MoodleType::Injured
			| MoodleType::Pain
			| MoodleType::Dead
			| MoodleType::Zombie
			| MoodleType::FoodEaten => return None,
		};
		Some(stat)
	}

	/// spec body-skills M1: the measured thresholds, from 110 oracle cases.
	fn thresholds(self) -> Thresholds {
		match self {
			MoodleType::Hungry => [0.15, 0.25, 0.45, 0.7],
			MoodleType::Thirst => [0.12, 0.25, 0.7, 0.84],
			MoodleType::Tired => [0.6, 0.7, 0.8, 0.9],
			MoodleType::Bored => [25.0, 50.0, 75.0, 90.0],
			MoodleType::Unhappy => [20.0, 45.0, 60.0, 80.0],
			MoodleType::Stress => [0.25, 0.5, 0.75, 0.9],
			MoodleType::Panic => [6.0, 30.0, 65.0, 80.0],
			MoodleType::Wet => [15.0, 40.0, 70.0, 90.0],
			MoodleType::Drunk => [10.0, 30.0, 50.0, 70.0],
			MoodleType::Sick => [0.25, 0.5, 0.75, 0.9],
			MoodleType::Angry => [0.1, 0.25, 0.5, 0.75],
			MoodleType::Endurance => [0.75, 0.5, 0.25, 0.1],
			MoodleType::HeavyLoad
			| MoodleType::Bleeding
			| MoodleType::Injured
			| MoodleType::Pain
			| MoodleType::Dead
			| MoodleType::Zombie
			| MoodleType::FoodEaten => [f32::INFINITY; 4],
		}
	}

	fn slot(self) -> usize {
		self as usize
	}
}

/// The level (0 to 4) of a moodle for the current statistics: the number of thresholds strictly exceeded, or for
/// endurance the number the statistic is at or below (movement-combat V1). Heavy load follows no statistic and is 0
/// here; [`Moodles::set_heavy_load_level`] sets it.
pub fn level_for_stats(
	moodle: MoodleType,
	stats: &BodyStats,
) -> u8 {
	let Some(stat) = moodle.driving_stat() else {
		return 0;
	};
	let value = stats.get(stat);
	let reached = |&threshold: &f32| match moodle {
		MoodleType::Endurance => value <= threshold,
		_ => value > threshold,
	};
	moodle.thresholds().iter().filter(|t| reached(t)).count() as u8
}

/// The moodle levels a character shows. They are refreshed once per update from the statistics as they stood at
/// the start of that update, so a read after an update shows the level before that update's changes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Moodles {
	levels: [u8; MOODLE_COUNT],
}

impl Moodles {
	/// A new character shows no moodles.
	pub fn new() -> Self {
		Self::default()
	}

	/// The level of a moodle (0 when it is not shown).
	pub fn level(
		&self,
		moodle: MoodleType,
	) -> u8 {
		self.levels[moodle.slot()]
	}

	/// Recomputes every level that follows a statistic. The heavy-load level stays as it was.
	pub fn refresh(
		&mut self,
		stats: &BodyStats,
	) {
		for moodle in MoodleType::ALL {
			if moodle.driving_stat().is_some() {
				self.levels[moodle.slot()] = level_for_stats(moodle, stats);
			}
		}
	}

	/// Sets the level (0 to 4) of a moodle that follows no statistic: heavy load from the carried weight, the injury moodles from the body.
	pub fn set_level(
		&mut self,
		moodle: MoodleType,
		level: u8,
	) {
		self.levels[moodle.slot()] = level;
	}

	/// Sets the heavy-load level (0 to 4) worked out from the carried weight.
	pub fn set_heavy_load_level(
		&mut self,
		level: u8,
	) {
		self.set_level(MoodleType::HeavyLoad, level);
	}
}
