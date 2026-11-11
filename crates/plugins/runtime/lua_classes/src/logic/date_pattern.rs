//! Dates as text by a pattern of letters (`yyyy-MM-dd_HH-mm-ss`): the subset of the Java date format the shipped Lua uses.
//!
//! The letters are `y` (year), `M` (month), `d` (day), `H` (hour of day), `m` (minute) and `s` (second); a run of one letter is one field,
//! written with at least as many digits as the run is long (`yy` is the last two digits of the year). Text between single quotes and every
//! other character stand for themselves.

const MILLIS_PER_SECOND: i64 = 1000;
const SECONDS_PER_DAY: i64 = 86_400;
const SECONDS_PER_HOUR: i64 = 3_600;
const SECONDS_PER_MINUTE: i64 = 60;
/// The days from 0000-03-01 to 1970-01-01 in the civil calendar used by [`civil_from_days`].
const DAYS_BEFORE_EPOCH: i64 = 719_468;
const DAYS_PER_ERA: i64 = 146_097;
const YEARS_PER_ERA: i64 = 400;
const TWO_DIGITS: usize = 2;

/// A moment as calendar fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateFields {
	pub year: i64,
	/// 1 to 12.
	pub month: i64,
	/// 1 to 31.
	pub day: i64,
	pub hour: i64,
	pub minute: i64,
	pub second: i64,
}

/// The fields of a moment given as milliseconds since 1970-01-01 00:00:00 UTC.
pub fn fields_of(epoch_millis: i64) -> DateFields {
	let seconds = epoch_millis.div_euclid(MILLIS_PER_SECOND);
	let days = seconds.div_euclid(SECONDS_PER_DAY);
	let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
	let (year, month, day) = civil_from_days(days);
	DateFields {
		year,
		month,
		day,
		hour: of_day / SECONDS_PER_HOUR,
		minute: of_day % SECONDS_PER_HOUR / SECONDS_PER_MINUTE,
		second: of_day % SECONDS_PER_MINUTE,
	}
}

/// Year, month (1 to 12) and day of the civil date `days` days after 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
	let shifted = days + DAYS_BEFORE_EPOCH;
	let era = shifted.div_euclid(DAYS_PER_ERA);
	let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
	let year_of_era =
		(day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146_096) / 365;
	let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
	let month_from_march = (5 * day_of_year + 2) / 153;
	let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
	let month = if month_from_march < 10 {
		month_from_march + 3
	} else {
		month_from_march - 9
	};
	let year = year_of_era + era * YEARS_PER_ERA + i64::from(month <= 2);
	(year, month, day)
}

/// The text of a moment by a pattern.
pub fn format_date(
	pattern: &str,
	epoch_millis: i64,
) -> String {
	let fields = fields_of(epoch_millis);
	let letters: Vec<char> = pattern.chars().collect();
	let mut out = String::new();
	let mut at = 0;
	while at < letters.len() {
		let letter = letters[at];
		if letter == '\'' {
			at = copy_quoted(&letters, at, &mut out);
			continue;
		}
		let run = letters[at..].iter().take_while(|c| **c == letter).count();
		match field_of(&fields, letter) {
			Some(value) => out.push_str(&number_text(value, run, letter == 'y')),
			None => out.extend(std::iter::repeat_n(letter, run)),
		}
		at += run;
	}
	out
}

/// Copies the quoted text starting at `at` (a quote) to `out`; the position after it. Two quotes in a row are one quote, inside the text or
/// alone.
fn copy_quoted(
	letters: &[char],
	at: usize,
	out: &mut String,
) -> usize {
	if letters.get(at + 1) == Some(&'\'') {
		out.push('\'');
		return at + 2;
	}
	let mut next = at + 1;
	while next < letters.len() {
		if letters[next] != '\'' {
			out.push(letters[next]);
			next += 1;
		} else if letters.get(next + 1) == Some(&'\'') {
			out.push('\'');
			next += 2;
		} else {
			return next + 1;
		}
	}
	next
}

fn field_of(
	fields: &DateFields,
	letter: char,
) -> Option<i64> {
	match letter {
		'y' => Some(fields.year),
		'M' => Some(fields.month),
		'd' => Some(fields.day),
		'H' => Some(fields.hour),
		'm' => Some(fields.minute),
		's' => Some(fields.second),
		_ => None,
	}
}

/// A number with at least `width` digits; a year written with two letters keeps its last two digits.
fn number_text(
	value: i64,
	width: usize,
	is_year: bool,
) -> String {
	if is_year && width == TWO_DIGITS {
		return format!("{:02}", value.rem_euclid(100));
	}
	format!("{value:0width$}")
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_epoch_is_the_first_of_january_1970() {
		assert_eq!(format_date("yyyy-MM-dd_HH-mm-ss", 0), "1970-01-01_00-00-00");
	}

	#[test]
	fn a_moment_in_a_leap_year_is_written_field_by_field() {
		// 2024-02-29 13:05:09 UTC
		assert_eq!(format_date("yyyy-MM-dd_HH-mm-ss", 1_709_211_909_000), "2024-02-29_13-05-09");
	}

	#[test]
	fn two_letters_of_year_keep_the_last_two_digits() {
		assert_eq!(format_date("yy/M/d", 1_709_211_909_000), "24/2/29");
	}

	#[test]
	fn quoted_text_and_other_letters_stand_for_themselves() {
		assert_eq!(format_date("'at' HH 'o''clock' Z", 1_709_211_909_000), "at 13 o'clock Z");
	}

	#[test]
	fn a_moment_before_the_epoch_counts_back() {
		assert_eq!(format_date("yyyy-MM-dd HH:mm:ss", -1000), "1969-12-31 23:59:59");
	}
}
