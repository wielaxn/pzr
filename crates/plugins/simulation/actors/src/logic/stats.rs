//! The body statistics of a character and their ranges (spec body-skills B, M1).

/// One body statistic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stat {
	Hunger,
	Thirst,
	Fatigue,
	Stress,
	Boredom,
	Idleness,
	Endurance,
	Unhappiness,
	Panic,
	Wetness,
	Intoxication,
	Sickness,
	Anger,
}

/// How many statistics there are.
const STAT_COUNT: usize = 13;

/// The upper end of a statistic on a 0 to 1 scale.
const UNIT_SCALE_MAX: f32 = 1.0;
/// The upper end of a statistic on a 0 to 100 scale.
const PERCENT_SCALE_MAX: f32 = 100.0;
/// Every statistic starts at 0 except endurance (spec B3: the fatigue cases agree with a full start).
const STARTING_ENDURANCE: f32 = 1.0;

impl Stat {
	/// Every statistic, in storage order.
	pub const ALL: [Stat; STAT_COUNT] = [
		Stat::Hunger,
		Stat::Thirst,
		Stat::Fatigue,
		Stat::Stress,
		Stat::Boredom,
		Stat::Idleness,
		Stat::Endurance,
		Stat::Unhappiness,
		Stat::Panic,
		Stat::Wetness,
		Stat::Intoxication,
		Stat::Sickness,
		Stat::Anger,
	];

	/// The largest value the statistic can hold; the smallest is always 0.
	pub fn max_value(self) -> f32 {
		match self {
			Stat::Boredom
			| Stat::Unhappiness
			| Stat::Panic
			| Stat::Wetness
			| Stat::Intoxication => PERCENT_SCALE_MAX,
			_ => UNIT_SCALE_MAX,
		}
	}

	fn slot(self) -> usize {
		self as usize
	}
}

/// The current value of every body statistic. Values are 32-bit floats, as the game holds them.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyStats {
	values: [f32; STAT_COUNT],
}

impl Default for BodyStats {
	fn default() -> Self {
		let mut values = [0.0; STAT_COUNT];
		values[Stat::Endurance.slot()] = STARTING_ENDURANCE;
		BodyStats {
			values,
		}
	}
}

impl BodyStats {
	/// A new character's statistics.
	pub fn new() -> Self {
		Self::default()
	}

	/// The value of a statistic.
	pub fn get(
		&self,
		stat: Stat,
	) -> f32 {
		self.values[stat.slot()]
	}

	/// Sets a statistic, limited to its range.
	pub fn set(
		&mut self,
		stat: Stat,
		value: f64,
	) {
		let limited = value.clamp(0.0, f64::from(stat.max_value()));
		self.values[stat.slot()] = limited as f32;
	}

	/// Raises a statistic by `amount` (the amount is held as a 32-bit float first), limited to its range.
	pub fn add(
		&mut self,
		stat: Stat,
		amount: f64,
	) {
		let sum = f64::from(self.get(stat)) + f64::from(amount as f32);
		self.set(stat, f64::from(sum as f32));
	}

	/// Lowers a statistic by `amount`, limited to its range.
	pub fn remove(
		&mut self,
		stat: Stat,
		amount: f64,
	) {
		self.add(stat, -amount);
	}
}
