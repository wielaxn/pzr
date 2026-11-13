//! The two cosine shapes of the natural climate (spec calendar-climate C4): the cosine blend between two values and the cosine hump over
//! a span of hours.

use std::f64::consts::PI;

const HOURS_PER_DAY: f64 = 24.0;

/// `cl(x, a, b)`: a value that moves from `from` to `to` as `share` goes 0 to 1, along a cosine.
pub fn cosine_blend(
	share: f64,
	from: f64,
	to: f64,
) -> f64 {
	let weight = (1.0 - (share * PI).cos()) / 2.0;
	from * (1.0 - weight) + to * weight
}

/// `tl(t, lo, hi)`: 0 outside the span from `from_hour` to `to_hour` (which may wrap past midnight), rising to 1 in the middle of it
/// and falling back to 0 at its end, cosine shaped. All three are hours of the day.
pub fn hump_between_hours(
	hour: f64,
	from_hour: f64,
	to_hour: f64,
) -> f64 {
	let share_of_day = |value: f64| (value / HOURS_PER_DAY).clamp(0.0, 1.0);
	let (now, from, to) = (share_of_day(hour), share_of_day(from_hour), share_of_day(to_hour));
	let (since_start, length) = match span_position(now, from, to) {
		Some(position) => position,
		None => return 0.0,
	};
	let middle = length * 0.5;
	if since_start < middle {
		cosine_blend(since_start / middle, 0.0, 1.0)
	} else {
		cosine_blend((since_start - middle) / middle, 1.0, 0.0)
	}
}

/// How far into the span `now` is and how long the span is (in shares of a day), or `None` outside it.
fn span_position(
	now: f64,
	from: f64,
	to: f64,
) -> Option<(f64, f64)> {
	if from <= to {
		return (from..=to).contains(&now).then_some((now - from, to - from));
	}
	if now < from && now > to {
		return None;
	}
	let wrap = 1.0 - from;
	let since_start = if now >= from {
		now - from
	} else {
		now + wrap
	};
	Some((since_start, to + wrap))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_blend_runs_from_one_value_to_the_other() {
		assert!((cosine_blend(0.0, 3.0, 9.0) - 3.0).abs() < 1e-12);
		assert!((cosine_blend(1.0, 3.0, 9.0) - 9.0).abs() < 1e-12);
		assert!((cosine_blend(0.5, 3.0, 9.0) - 6.0).abs() < 1e-12);
	}

	#[test]
	fn the_hump_is_one_in_the_middle_and_zero_outside() {
		assert!((hump_between_hours(12.0, 6.0, 18.0) - 1.0).abs() < 1e-12);
		assert_eq!(hump_between_hours(3.0, 6.0, 18.0), 0.0);
		assert!(hump_between_hours(6.0, 6.0, 18.0).abs() < 1e-12);
	}

	#[test]
	fn a_span_that_wraps_midnight_peaks_in_its_middle() {
		assert!((hump_between_hours(1.0, 21.0, 5.0) - 1.0).abs() < 1e-12);
		assert_eq!(hump_between_hours(12.0, 21.0, 5.0), 0.0);
	}
}
