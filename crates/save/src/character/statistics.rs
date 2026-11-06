//! The 24 character statistics a player and a live animal both save
//! (spec save.player.tail.001 D8, save.animal.001 A2).

use crate::error::SaveResult;
use crate::reader::Reader;
use crate::writer::Writer;

/// One of the 24 statistics, in the order the file stores them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Statistic {
	/// Anger.
	Anger,
	/// Boredom.
	Boredom,
	/// Discomfort.
	Discomfort,
	/// Endurance (1 when fresh).
	Endurance,
	/// Fatigue.
	Fatigue,
	/// Fitness.
	Fitness,
	/// Food sickness.
	FoodSickness,
	/// Hunger.
	Hunger,
	/// Idleness.
	Idleness,
	/// Intoxication.
	Intoxication,
	/// Morale (1 when fresh).
	Morale,
	/// Nicotine withdrawal.
	NicotineWithdrawal,
	/// Pain.
	Pain,
	/// Panic.
	Panic,
	/// Poison.
	Poison,
	/// Sanity (1 when fresh).
	Sanity,
	/// Sickness.
	Sickness,
	/// Stress.
	Stress,
	/// Body temperature (37 when fresh).
	Temperature,
	/// Thirst.
	Thirst,
	/// Unhappiness.
	Unhappiness,
	/// Wetness.
	Wetness,
	/// Zombie fever.
	ZombieFever,
	/// Zombie infection.
	ZombieInfection,
}

/// How many statistics are saved.
pub const STATISTIC_COUNT: usize = 24;

/// The statistics in file order.
pub const STATISTIC_ORDER: [Statistic; STATISTIC_COUNT] = [
	Statistic::Anger,
	Statistic::Boredom,
	Statistic::Discomfort,
	Statistic::Endurance,
	Statistic::Fatigue,
	Statistic::Fitness,
	Statistic::FoodSickness,
	Statistic::Hunger,
	Statistic::Idleness,
	Statistic::Intoxication,
	Statistic::Morale,
	Statistic::NicotineWithdrawal,
	Statistic::Pain,
	Statistic::Panic,
	Statistic::Poison,
	Statistic::Sanity,
	Statistic::Sickness,
	Statistic::Stress,
	Statistic::Temperature,
	Statistic::Thirst,
	Statistic::Unhappiness,
	Statistic::Wetness,
	Statistic::ZombieFever,
	Statistic::ZombieInfection,
];

/// The values of all 24 statistics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Statistics {
	values: [f32; STATISTIC_COUNT],
}

impl Statistics {
	/// Statistics from values in file order.
	pub fn from_values(values: [f32; STATISTIC_COUNT]) -> Self {
		Self { values }
	}

	/// The value of one statistic.
	pub fn get(&self, statistic: Statistic) -> f32 {
		self.values[statistic as usize]
	}

	/// Sets the value of one statistic.
	pub fn set(&mut self, statistic: Statistic, value: f32) {
		self.values[statistic as usize] = value;
	}

	/// The values in file order.
	pub fn values(&self) -> &[f32; STATISTIC_COUNT] {
		&self.values
	}

	pub(crate) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			values: reader.f32_array()?,
		})
	}

	pub(crate) fn write(&self, writer: &mut Writer) {
		writer.f32_array(&self.values);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn statistics_are_addressed_by_name_in_file_order() {
		let mut values = [0.0; STATISTIC_COUNT];
		values[3] = 1.0;
		values[18] = 37.0;
		let stats = Statistics::from_values(values);
		assert_eq!(stats.get(Statistic::Endurance), 1.0);
		assert_eq!(stats.get(Statistic::Temperature), 37.0);
		assert_eq!(STATISTIC_ORDER[23], Statistic::ZombieInfection);
		assert_eq!(Statistic::ZombieInfection as usize, 23);
	}
}
