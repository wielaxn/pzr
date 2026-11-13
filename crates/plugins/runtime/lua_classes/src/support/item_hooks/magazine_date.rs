//! The date a magazine carries (spec: sim/item-oncreate.md OC4): a year and a month drawn from the start year of the game.
//!
//! A magazine with the script tag `new` is dated in the start year, January to July (July is the month of the outbreak). Any other magazine
//! gets a year from its earliest year up to the year before the start year and a month, with January to July only for the year 1993.

/// The last month of the first year of the game (the outbreak is in July).
const LAST_OUTBREAK_MONTH: u32 = 7;
const MONTHS_IN_YEAR: u32 = 12;
/// OC4: the year whose months are limited to January to July, a constant and not the start year (quirk Q337).
const LIMITED_YEAR: i32 = 1993;

/// A year and a month (1 to 12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MagazineDate {
	pub year: i32,
	pub month: u32,
}

/// What a date draw depends on besides chance.
#[derive(Debug, Clone, Copy)]
pub struct DateRange {
	/// The year the game starts in.
	pub start_year: i32,
	/// The earliest year a magazine without the `new` tag can carry.
	pub earliest_year: i32,
	/// Whether the magazine has the script tag `new`.
	pub is_new: bool,
	/// Q337: the months of the year 1993 stop at July (faithful); with the switch off the months of the start year are tested instead.
	pub limit_months_of_1993: bool,
}

/// Draws a date. `below(n)` gives a number from 0 to n-1 with equal chance and 0 for a bound that is not positive.
pub fn draw_date(
	range: DateRange,
	below: &mut dyn FnMut(i32) -> i32,
) -> MagazineDate {
	if range.is_new {
		return MagazineDate {
			year: range.start_year,
			month: 1 + below(LAST_OUTBREAK_MONTH as i32) as u32,
		};
	}
	let year = range.earliest_year + below(range.start_year - range.earliest_year);
	let limited_year = if range.limit_months_of_1993 {
		LIMITED_YEAR
	} else {
		range.start_year
	};
	let months = if year == limited_year {
		LAST_OUTBREAK_MONTH
	} else {
		MONTHS_IN_YEAR
	};
	MagazineDate {
		year,
		month: 1 + below(months as i32) as u32,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A draw that takes the lowest number.
	fn lowest(_: i32) -> i32 {
		0
	}

	/// A draw that takes the highest number, 0 when the bound is not positive.
	fn highest(bound: i32) -> i32 {
		(bound - 1).max(0)
	}

	fn range(
		start_year: i32,
		earliest_year: i32,
		is_new: bool,
	) -> DateRange {
		DateRange {
			start_year,
			earliest_year,
			is_new,
			limit_months_of_1993: true,
		}
	}

	#[test]
	fn a_new_magazine_is_dated_in_the_start_year_from_january_to_july() {
		let low = draw_date(range(1993, 1970, true), &mut lowest);
		let high = draw_date(range(1993, 1970, true), &mut highest);
		assert_eq!((low.year, low.month), (1993, 1));
		assert_eq!((high.year, high.month), (1993, 7));
	}

	#[test]
	fn a_new_magazine_follows_the_start_year() {
		assert_eq!(draw_date(range(1995, 1970, true), &mut highest).year, 1995);
	}

	#[test]
	fn an_old_magazine_never_gets_the_start_year() {
		let high = draw_date(range(1993, 1970, false), &mut highest);
		assert_eq!(high.year, 1992);
		assert_eq!(high.month, 12);
	}

	#[test]
	fn an_old_magazine_starts_at_the_earliest_year() {
		assert_eq!(draw_date(range(1993, 1953, false), &mut lowest).year, 1953);
	}

	#[test]
	fn an_empty_year_range_gives_the_earliest_year() {
		let date = draw_date(range(1970, 1970, false), &mut highest);
		assert_eq!(date.year, 1970);
		let earlier = draw_date(range(1960, 1970, false), &mut highest);
		assert_eq!(earlier.year, 1970);
	}

	#[test]
	fn the_year_1993_has_only_seven_months_when_the_start_year_is_later() {
		let mut upto_1993 = |bound: i32| (bound - 1).min(1993 - 1970);
		let date = draw_date(range(1995, 1970, false), &mut upto_1993);
		assert_eq!(date.year, 1993);
		assert_eq!(date.month, 7);
	}

	#[test]
	fn the_year_1993_keeps_all_twelve_months_once_the_quirk_is_off() {
		let mut upto_1993 = |bound: i32| (bound - 1).min(1993 - 1970);
		let mut clean = range(1995, 1970, false);
		clean.limit_months_of_1993 = false;
		assert_eq!(draw_date(clean, &mut upto_1993).month, 12);
	}

	#[test]
	fn the_limit_follows_the_start_year_once_the_quirk_is_off() {
		let mut clean = range(1993, 1992, false);
		clean.limit_months_of_1993 = false;
		let date = draw_date(clean, &mut highest);
		assert_eq!(date.year, 1992);
		assert_eq!(date.month, 12);
	}
}
