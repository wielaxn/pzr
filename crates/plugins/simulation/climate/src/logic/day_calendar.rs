//! How the days are counted when the weather looks back at earlier midnights (spec weather WP2, owner decision sim.weather.dst.001: match the
//! stock).
//!
//! The stock measures the hours between now and each day's midnight with the host machine's calendar, so in the days after a daylight-saving
//! change of the machine's time zone a day is 23 or 25 hours long and the noon sample of the front moves by an hour. Our default does the
//! same; plain 24-hour days are there for tests and for a host without a zone.

use std::time::{Duration, UNIX_EPOCH};

use pz_core::CalendarDate;
use pz_log::clock::{Clock, LocalStamp, SystemClock};

const SECONDS_PER_MINUTE: i64 = 60;
const SECONDS_PER_HOUR: i64 = 3600;
const SECONDS_PER_DAY: i64 = 86_400;
const MINUTES_PER_HOUR: i64 = 60;
const MINUTES_PER_DAY: i64 = 1440;

/// A calendar date and a time of day as the game's clock shows them: the month counted from 0 and the day counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMoment {
	pub year: i32,
	pub month: i32,
	pub day: i32,
	pub hour: i32,
	pub minute: i32,
}

/// Which calendar the days are counted on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DayCalendar {
	/// The host machine's time zone, as the stock does.
	#[default]
	HostZone,
	/// Every day has 24 hours.
	PlainDays,
}

impl DayCalendar {
	/// The minutes from the midnight that began the day `days_back` days before the moment's day to the moment.
	pub fn minutes_since_midnight(
		self,
		moment: ClockMoment,
		days_back: i32,
	) -> f64 {
		let minutes_into_day = i64::from(moment.hour) * MINUTES_PER_HOUR + i64::from(moment.minute);
		let plain = i64::from(days_back) * MINUTES_PER_DAY + minutes_into_day;
		match self {
			DayCalendar::PlainDays => plain as f64,
			DayCalendar::HostZone => host_zone_minutes(moment, days_back).unwrap_or(plain as f64),
		}
	}
}

/// The minutes by the host's clock, or `None` for a date the zone cannot place (before 1970).
fn host_zone_minutes(
	moment: ClockMoment,
	days_back: i32,
) -> Option<f64> {
	let now =
		utc_seconds_of_local(moment.year, moment.month, moment.day, moment.hour, moment.minute)?;
	let midnight = local_midnight_seconds(moment, days_back)?;
	Some((now - midnight) as f64 / SECONDS_PER_MINUTE as f64)
}

fn local_midnight_seconds(
	moment: ClockMoment,
	days_back: i32,
) -> Option<i64> {
	let days = days_from_civil(moment.year, moment.month + 1, moment.day) - i64::from(days_back);
	let (year, month, day) = civil_from_days(days);
	utc_seconds_of_local(year, month - 1, day, 0, 0)
}

/// The Unix time at which the host's clock shows this date and time (month counted from 0).
fn utc_seconds_of_local(
	year: i32,
	month: i32,
	day: i32,
	hour: i32,
	minute: i32,
) -> Option<i64> {
	let as_if_utc = days_from_civil(year, month + 1, day) * SECONDS_PER_DAY
		+ i64::from(hour) * SECONDS_PER_HOUR
		+ i64::from(minute) * SECONDS_PER_MINUTE;
	let first_guess = as_if_utc - host_offset_seconds(as_if_utc)?;
	Some(as_if_utc - host_offset_seconds(first_guess)?)
}

/// The host zone's offset from UTC at a Unix time, in seconds (east is positive).
fn host_offset_seconds(unix_seconds: i64) -> Option<i64> {
	let seconds = u64::try_from(unix_seconds).ok()?;
	let local = SystemClock.local_of(UNIX_EPOCH + Duration::from_secs(seconds));
	Some(as_if_utc_seconds(&local) - unix_seconds)
}

fn as_if_utc_seconds(stamp: &LocalStamp) -> i64 {
	days_from_civil(stamp.year, stamp.month as i32, stamp.day as i32) * SECONDS_PER_DAY
		+ i64::from(stamp.hour) * SECONDS_PER_HOUR
		+ i64::from(stamp.minute) * SECONDS_PER_MINUTE
		+ i64::from(stamp.second)
}

/// The date `days` after `date` (before it when negative), the month and the day counted from 0 as the clock holds them.
pub fn date_after_days(
	date: CalendarDate,
	days: i32,
) -> CalendarDate {
	let (year, month, day) =
		civil_from_days(days_from_civil(date.year, date.month + 1, date.day + 1) + i64::from(days));
	CalendarDate {
		year,
		month: month - 1,
		day: day - 1,
	}
}

/// Days since 1970-01-01 of a date in the proleptic Gregorian calendar (month 1 to 12).
fn days_from_civil(
	year: i32,
	month: i32,
	day: i32,
) -> i64 {
	let year = i64::from(year) - i64::from(month <= 2);
	let era = year.div_euclid(400);
	let year_of_era = year.rem_euclid(400);
	let shifted_month = i64::from((month + 9) % 12);
	let day_of_year = (153 * shifted_month + 2) / 5 + i64::from(day) - 1;
	let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
	era * 146_097 + day_of_era - 719_468
}

/// The date of a day count since 1970-01-01: (year, month 1 to 12, day).
fn civil_from_days(days: i64) -> (i32, i32, i32) {
	let shifted = days + 719_468;
	let era = shifted.div_euclid(146_097);
	let day_of_era = shifted.rem_euclid(146_097);
	let year_of_era =
		(day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
	let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
	let month_index = (5 * day_of_year + 2) / 153;
	let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as i32;
	let month = if month_index < 10 {
		month_index + 3
	} else {
		month_index - 9
	} as i32;
	let year = (year_of_era + era * 400) as i32 + i32::from(month <= 2);
	(year, month, day)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn noon_of(
		month: i32,
		day: i32,
	) -> ClockMoment {
		ClockMoment {
			year: 1993,
			month,
			day,
			hour: 12,
			minute: 0,
		}
	}

	#[test]
	fn plain_days_have_24_hours() {
		let minutes = DayCalendar::PlainDays.minutes_since_midnight(noon_of(5, 10), 3);
		assert_eq!(minutes, 3.0 * 1440.0 + 720.0);
	}

	#[test]
	fn dates_round_trip_through_the_day_count() {
		for days in [-1, 0, 8_400, 12_000, 20_000] {
			let (year, month, day) = civil_from_days(days);
			assert_eq!(days_from_civil(year, month, day), days);
		}
	}
}
