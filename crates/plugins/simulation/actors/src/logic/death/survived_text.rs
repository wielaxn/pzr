//! The texts of the death screen: how long the character survived and how many zombies it killed (spec player-death PE9; measured in run
//! `player_death_d1`).

/// A year is 12 months of 30 days.
const HOURS_PER_DAY: u64 = 24;
const DAYS_PER_MONTH: u64 = 30;
const MONTHS_PER_YEAR: u64 = 12;
const SECONDS_PER_MINUTE: f32 = 60.0;
/// The hours below which the text is minutes and seconds.
const ONE_HOUR: f32 = 1.0;

/// The unit words of the install's translation, singular and plural, by the keys `IGUI_Gametime_<unit>` and `IGUI_Gametime_<unit>s`.
pub trait UnitWords {
	fn word(&self, unit: Unit, plural: bool) -> String;
}

/// A unit of the survived time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
	Year,
	Month,
	Day,
	Hour,
	Minute,
	Second,
}

fn count_and_unit(count: u64, unit: Unit, words: &dyn UnitWords) -> String {
	format!("{count} {}", words.word(unit, count != 1))
}

/// PE9: the time survived as the death screen says it, from the hours survived: under 1 hour minutes and seconds (single-precision arithmetic: 0.01
/// hours reads 35 seconds), otherwise years, months, days and hours, each only when above 0, joined with ", ".
pub fn time_survived_text(hours_survived: f32, words: &dyn UnitWords) -> String {
	if hours_survived < ONE_HOUR {
		let minutes_exact = hours_survived * SECONDS_PER_MINUTE;
		let minutes = minutes_exact as u64;
		let seconds = ((minutes_exact - minutes as f32) * SECONDS_PER_MINUTE) as u64;
		return format!(
			"{}, {}",
			count_and_unit(minutes, Unit::Minute, words),
			count_and_unit(seconds, Unit::Second, words)
		);
	}
	let whole_hours = hours_survived as u64;
	let hours_per_month = DAYS_PER_MONTH * HOURS_PER_DAY;
	let hours_per_year = MONTHS_PER_YEAR * hours_per_month;
	let (years, rest) = (whole_hours / hours_per_year, whole_hours % hours_per_year);
	let (months, rest) = (rest / hours_per_month, rest % hours_per_month);
	let (days, hours) = (rest / HOURS_PER_DAY, rest % HOURS_PER_DAY);
	[
		(years, Unit::Year),
		(months, Unit::Month),
		(days, Unit::Day),
		(hours, Unit::Hour),
	]
	.into_iter()
	.filter(|(count, _)| *count > 0)
	.map(|(count, unit)| count_and_unit(count, unit, words))
	.collect::<Vec<_>>()
	.join(", ")
}

/// The keys of the kill count text: one zombie, any other count.
pub const ONE_ZOMBIE_KEY: &str = "IGUI_Gametime_zombieCount";
pub const MANY_ZOMBIES_KEY: &str = "IGUI_Gametime_zombiesCount";

/// PE9: the key of the kill count text for a count (0 reads the plural, "You killed 0 zombies.").
pub fn zombie_count_key(kills: u32) -> &'static str {
	if kills == 1 {
		ONE_ZOMBIE_KEY
	} else {
		MANY_ZOMBIES_KEY
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	struct English;

	impl UnitWords for English {
		fn word(&self, unit: Unit, plural: bool) -> String {
			let name = match unit {
				Unit::Year => "year",
				Unit::Month => "month",
				Unit::Day => "day",
				Unit::Hour => "hour",
				Unit::Minute => "minute",
				Unit::Second => "second",
			};
			format!("{name}{}", if plural { "s" } else { "" })
		}
	}

	// ledger: sim.player.death.screen.001
	// spec PE9 (measured, run player_death_d1: the 11 values): the survived text of the death screen.
	#[test]
	fn the_eleven_measured_survived_texts_are_exact() {
		for (hours, text) in [
			(0.01, "0 minutes, 35 seconds"),
			(0.5, "30 minutes, 0 seconds"),
			(1.0, "1 hour"),
			(5.0, "5 hours"),
			(24.0, "1 day"),
			(25.0, "1 day, 1 hour"),
			(48.5, "2 days"),
			(720.0, "1 month"),
			(723.0, "1 month, 3 hours"),
			(8_760.0, "1 year, 5 days"),
			(9_607.0, "1 year, 1 month, 10 days, 7 hours"),
		] {
			assert_eq!(time_survived_text(hours, &English), text, "{hours} hours");
		}
	}

	// spec PE9, Quirks: a character that survived exactly 0 hours reads "0 minutes, 0 seconds".
	#[test]
	fn no_time_at_all_reads_zero_minutes_and_zero_seconds() {
		assert_eq!(time_survived_text(0.0, &English), "0 minutes, 0 seconds");
	}

	// spec PE9: 0 kills reads the plural text, 1 the singular.
	#[test]
	fn the_kill_count_text_is_plural_but_for_one() {
		assert_eq!(zombie_count_key(0), MANY_ZOMBIES_KEY);
		assert_eq!(zombie_count_key(1), ONE_ZOMBIE_KEY);
		assert_eq!(zombie_count_key(7), MANY_ZOMBIES_KEY);
	}
}
