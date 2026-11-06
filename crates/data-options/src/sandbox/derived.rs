//! Values computed from sandbox options. spec: data.options.sandbox.001 D1 to D4, D7. The shutoff day draw (D5)
//! is `pz_sim::shutoff`.

use pz_core::calendar;

use super::SandboxOptions;
use crate::option::OptionValue;

/// Compost hours for `CompostTime` 1 to 8 (D2).
const COMPOST_HOURS: [i64; 8] = [168, 336, 504, 672, 1008, 1344, 1680, 2016];
/// Endurance regeneration for `EndRegen` 1 to 5 (D3).
const ENDURANCE_REGEN: [f64; 5] = [1.8, 1.3, 1.0, 0.7, 0.4];
/// Stats decrease for `StatsDecrease` 1 to 5 (D3).
const STATS_DECREASE: [f64; 5] = [2.0, 1.6, 1.0, 0.8, 0.65];
impl SandboxOptions {
	fn whole(&self, name: &str) -> Option<i64> {
		match self.options().value(name)? {
			OptionValue::Whole(n) => Some(*n),
			_ => None,
		}
	}

	/// D1: the length of a game day in real minutes.
	pub fn day_length_minutes(&self) -> Option<i64> {
		self.whole("DayLength").map(day_length_minutes_for)
	}

	/// D2: hours before compost is ready.
	pub fn compost_hours(&self) -> Option<i64> {
		pick(&COMPOST_HOURS, self.whole("CompostTime")?)
	}

	/// D3: endurance regeneration multiplier.
	pub fn endurance_regen_multiplier(&self) -> Option<f64> {
		pick(&ENDURANCE_REGEN, self.whole("EndRegen")?)
	}

	/// D3: stats decrease multiplier.
	pub fn stats_decrease_multiplier(&self) -> Option<f64> {
		pick(&STATS_DECREASE, self.whole("StatsDecrease")?)
	}

	/// D4: the calendar year the game starts in.
	pub fn start_year(&self) -> Option<i64> {
		Some(calendar::start_year_for_option(self.whole("StartYear")?))
	}

	/// D4: the hour of day the game starts at.
	pub fn start_hour(&self) -> Option<i64> {
		calendar::start_hour_for_option(self.whole("StartTime")?)
	}

	/// D7: whether an item type is in the comma separated list of an option (`LootItemRemovalList`,
	/// `WorldItemRemovalList`); all white space is removed first.
	pub fn removal_list_contains(&self, option: &str, item: &str) -> bool {
		let Some(OptionValue::Text(list)) = self.options().value(option) else {
			return false;
		};
		let squeezed: String = list.chars().filter(|c| !c.is_whitespace()).collect();
		squeezed.split(',').any(|entry| entry == item)
	}
}

/// D1.
pub fn day_length_minutes_for(value: i64) -> i64 {
	calendar::day_length_minutes_for_option(value)
}

fn pick<T: Copy>(table: &[T], one_based: i64) -> Option<T> {
	let index = usize::try_from(one_based.checked_sub(1)?).ok()?;
	table.get(index).copied()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn day_length_follows_the_two_regimes() {
		assert_eq!(day_length_minutes_for(1), 15);
		assert_eq!(day_length_minutes_for(4), 90);
		assert_eq!(day_length_minutes_for(5), 120);
		assert_eq!(day_length_minutes_for(27), 1440);
	}

	#[test]
	fn removal_list_ignores_white_space() {
		let mut o = SandboxOptions::new();
		o.set_text("LootItemRemovalList", "Base.A, Base.B ,Base.C")
			.unwrap();
		for item in ["Base.A", "Base.B", "Base.C"] {
			assert!(o.removal_list_contains("LootItemRemovalList", item));
		}
		assert!(!o.removal_list_contains("LootItemRemovalList", "Base.D"));
	}
}
