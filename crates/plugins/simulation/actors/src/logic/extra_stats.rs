//! The statistics of a character that no rule of ours moves yet, with their ranges and start values (spec/sim/player-creation.md PX1).

// pzr:dev D305 these eleven statistics hold their start values until something sets them: no rule of ours moves them (pain, morale, sanity, body temperature and the rest change in the original)
/// A statistic outside [`Stat`](crate::stats::Stat).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtraStat {
	Discomfort,
	FoodSickness,
	Fitness,
	Morale,
	NicotineWithdrawal,
	Pain,
	Poison,
	Sanity,
	Temperature,
	ZombieFever,
	ZombieInfection,
}

/// How many extra statistics there are.
const EXTRA_COUNT: usize = 11;

const UNIT_MAX: f32 = 1.0;
const PERCENT_MAX: f32 = 100.0;
/// PX1: the highest nicotine withdrawal.
const NICOTINE_MAX: f32 = 0.51;
/// PX1: the body temperature range, in degrees.
const TEMPERATURE_MIN: f32 = 20.0;
const TEMPERATURE_MAX: f32 = 40.0;
/// PX1: the start value of the body temperature.
const START_TEMPERATURE: f32 = 37.0;

impl ExtraStat {
	/// Every extra statistic, in storage order.
	pub const ALL: [ExtraStat; EXTRA_COUNT] = [
		ExtraStat::Discomfort,
		ExtraStat::FoodSickness,
		ExtraStat::Fitness,
		ExtraStat::Morale,
		ExtraStat::NicotineWithdrawal,
		ExtraStat::Pain,
		ExtraStat::Poison,
		ExtraStat::Sanity,
		ExtraStat::Temperature,
		ExtraStat::ZombieFever,
		ExtraStat::ZombieInfection,
	];

	/// PX1: the lowest value.
	pub fn min_value(self) -> f32 {
		match self {
			ExtraStat::Fitness => -UNIT_MAX,
			ExtraStat::Temperature => TEMPERATURE_MIN,
			_ => 0.0,
		}
	}

	/// PX1: the highest value.
	pub fn max_value(self) -> f32 {
		match self {
			ExtraStat::Morale | ExtraStat::Sanity | ExtraStat::Fitness => UNIT_MAX,
			ExtraStat::NicotineWithdrawal => NICOTINE_MAX,
			ExtraStat::Temperature => TEMPERATURE_MAX,
			_ => PERCENT_MAX,
		}
	}

	/// PX1: the value of a new character: morale and sanity full, the body at 37 degrees, the rest 0.
	pub fn start_value(self) -> f32 {
		match self {
			ExtraStat::Morale | ExtraStat::Sanity => UNIT_MAX,
			ExtraStat::Temperature => START_TEMPERATURE,
			_ => 0.0,
		}
	}

	fn slot(self) -> usize {
		self as usize
	}
}

/// The current value of every extra statistic.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraStats {
	values: [f32; EXTRA_COUNT],
}

impl Default for ExtraStats {
	fn default() -> Self {
		ExtraStats {
			values: ExtraStat::ALL.map(ExtraStat::start_value),
		}
	}
}

impl ExtraStats {
	/// A new character's values.
	pub fn new() -> Self {
		Self::default()
	}

	/// The value of a statistic.
	pub fn get(
		&self,
		stat: ExtraStat,
	) -> f32 {
		self.values[stat.slot()]
	}

	/// Sets a statistic, limited to its range.
	pub fn set(
		&mut self,
		stat: ExtraStat,
		value: f64,
	) {
		let limited = value.clamp(f64::from(stat.min_value()), f64::from(stat.max_value()));
		self.values[stat.slot()] = limited as f32;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_new_character_has_full_morale_and_sanity_and_a_body_at_37_degrees() {
		let stats = ExtraStats::new();
		assert_eq!(stats.get(ExtraStat::Morale), 1.0);
		assert_eq!(stats.get(ExtraStat::Sanity), 1.0);
		assert_eq!(stats.get(ExtraStat::Temperature), 37.0);
		assert_eq!(stats.get(ExtraStat::Pain), 0.0);
	}

	#[test]
	fn a_value_is_kept_inside_the_range_of_its_statistic() {
		let mut stats = ExtraStats::new();
		stats.set(ExtraStat::NicotineWithdrawal, 3.0);
		stats.set(ExtraStat::Fitness, -3.0);
		stats.set(ExtraStat::Temperature, 5.0);
		assert_eq!(stats.get(ExtraStat::NicotineWithdrawal), 0.51);
		assert_eq!(stats.get(ExtraStat::Fitness), -1.0);
		assert_eq!(stats.get(ExtraStat::Temperature), 20.0);
	}
}
