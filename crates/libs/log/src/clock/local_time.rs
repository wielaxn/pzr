//! Local time from the C library (`localtime_r`); the one module of the crate with `unsafe`.

#![allow(unsafe_code)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::LocalStamp;

/// The local date and time of a moment; UTC where the C library is not used.
pub(super) fn local_stamp_of(moment: SystemTime) -> LocalStamp {
	let since_epoch = moment.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
	let seconds = since_epoch.as_secs() as i64;
	let millisecond = since_epoch.subsec_millis();
	broken_down(seconds, millisecond)
}

#[cfg(unix)]
fn broken_down(seconds: i64, millisecond: u32) -> LocalStamp {
	let time: libc::time_t = seconds as libc::time_t;
	// SAFETY: `tm` is plain data that `localtime_r` fills; both pointers are valid for the call, and `localtime_r` is thread safe.
	let tm = unsafe {
		let mut tm: libc::tm = std::mem::zeroed();
		if libc::localtime_r(&time, &mut tm).is_null() {
			return utc_stamp(seconds, millisecond);
		}
		tm
	};
	LocalStamp {
		year: tm.tm_year + 1900,
		month: (tm.tm_mon + 1) as u32,
		day: tm.tm_mday as u32,
		hour: tm.tm_hour as u32,
		minute: tm.tm_min as u32,
		second: tm.tm_sec as u32,
		millisecond,
	}
}

#[cfg(not(unix))]
fn broken_down(seconds: i64, millisecond: u32) -> LocalStamp {
	utc_stamp(seconds, millisecond)
}

/// The civil date and time of a Unix time in UTC (days since 1970 turned into a calendar date).
fn utc_stamp(seconds: i64, millisecond: u32) -> LocalStamp {
	let days = seconds.div_euclid(86_400);
	let of_day = seconds.rem_euclid(86_400) as u32;
	let (year, month, day) = civil_from_days(days);
	LocalStamp {
		year,
		month,
		day,
		hour: of_day / 3600,
		minute: of_day % 3600 / 60,
		second: of_day % 60,
		millisecond,
	}
}

/// Days since 1970-01-01 to (year, month, day) in the proleptic Gregorian calendar.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
	let z = days + 719_468;
	let era = z.div_euclid(146_097);
	let day_of_era = z.rem_euclid(146_097);
	let year_of_era =
		(day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
	let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
	let month_index = (5 * day_of_year + 2) / 153;
	let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
	let month = if month_index < 10 {
		month_index + 3
	} else {
		month_index - 9
	} as u32;
	let year = (year_of_era + era * 400) as i32 + i32::from(month <= 2);
	(year, month, day)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn utc_conversion_of_known_moments() {
		let s = utc_stamp(0, 7);
		assert_eq!(
			(
				s.year,
				s.month,
				s.day,
				s.hour,
				s.minute,
				s.second,
				s.millisecond
			),
			(1970, 1, 1, 0, 0, 0, 7)
		);
		// 2026-11-11 23:00:59 UTC
		let s = utc_stamp(1_794_438_059, 0);
		assert_eq!(
			(s.year, s.month, s.day, s.hour, s.minute, s.second),
			(2026, 11, 11, 23, 0, 59)
		);
		// a leap day
		let s = utc_stamp(1_709_164_800, 0);
		assert_eq!((s.year, s.month, s.day), (2024, 2, 29));
	}

	#[test]
	fn the_local_time_is_within_a_day_of_utc() {
		let local = local_stamp_of(UNIX_EPOCH + Duration::from_secs(1_794_438_059));
		let utc = utc_stamp(1_794_438_059, 0);
		let minutes =
			|s: LocalStamp| i64::from(s.day) * 1440 + i64::from(s.hour) * 60 + i64::from(s.minute);
		assert!((minutes(local) - minutes(utc)).abs() <= 1440 + 14 * 60);
	}
}
