use super::*;

fn bush(bloom_start: f32, bloom_end: f32, flowers: bool) -> Kind {
	Kind {
		name: "Test".to_owned(),
		sheet: String::new(),
		seasonal: false,
		flowers,
		bloom_start,
		bloom_end,
	}
}

fn summer(day: i32) -> SeasonOnDate {
	SeasonOnDate {
		season: Season::Summer,
		day,
		length: 142,
	}
}

#[test]
fn a_kind_blooms_inside_its_shifted_window() {
	// Window 0.65 to 0.75 of a 142 day summer, magic 0.5: the summer part starts at day 35.5, so the window is
	// 71.8875 to 77.2125 days after that, which is days 107.39 to 112.71.
	let ninebark = bush(0.65, 0.75, true);
	let in_bloom_on = |day| in_bloom(&ninebark, &summer(day), 0.5);
	assert!(!in_bloom_on(107));
	assert!(in_bloom_on(108));
	assert!(in_bloom_on(112));
	assert!(!in_bloom_on(113));
}

#[test]
fn the_magic_number_shifts_the_window() {
	let ninebark = bush(0.65, 0.75, true);
	assert!(in_bloom(&ninebark, &summer(108), 0.5));
	assert!(
		!in_bloom(&ninebark, &summer(108), 0.0),
		"with magic 0 the window is days 92.3 to 99.4"
	);
	assert!(in_bloom(&ninebark, &summer(95), 0.0));
}

#[test]
fn only_flowering_kinds_bloom_and_only_in_summer() {
	let plain = bush(0.65, 0.75, false);
	assert!(!in_bloom(&plain, &summer(110), 0.5));
	let flowering = bush(0.65, 0.75, true);
	for season in [Season::Spring, Season::Autumn, Season::Winter] {
		let date = SeasonOnDate {
			season,
			..summer(110)
		};
		assert!(!in_bloom(&flowering, &date, 0.5));
	}
}

#[test]
fn an_empty_season_does_not_fail() {
	let flowering = bush(0.65, 0.75, true);
	let date = SeasonOnDate {
		season: Season::Summer,
		day: 0,
		length: 0,
	};
	let _ = in_bloom(&flowering, &date, 0.5);
}
