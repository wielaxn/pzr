//! The theme and the metrics (spec DF11; task DBG-A1a): the unit is the body font's line height, the metrics follow from it in whole pixels, the scale and
//! the font level pick the built-in scale, and every text colour reaches a contrast of 4.5 to 1 on what it is drawn on in both themes.

#[allow(dead_code, reason = "the shared fixture also serves the other tests")]
mod support;

use support::kit;

#[test]
fn the_metrics_follow_from_the_unit_in_whole_pixels() {
	let kit = kit();
	let metric = |name: &str| kit.number(&format!("return pzr.ui.theme.metrics.{name}"));
	// A line of 16 pixels: row 20, padding 8, gap 4, title bar 24, scroll bar 12, handle minimum 32, grip 16.
	assert_eq!(
		[
			metric("u"),
			metric("row_height"),
			metric("padding"),
			metric("gap"),
			metric("title_bar"),
			metric("scrollbar"),
			metric("handle_min"),
			metric("grip")
		],
		[16.0, 20.0, 8.0, 4.0, 24.0, 12.0, 32.0, 16.0]
	);
}

#[test]
fn the_scale_and_the_font_level_pick_the_built_in_font_and_the_metrics_follow() {
	let kit = kit();
	let u = |settings: &str| {
		kit.number(&format!("pzr.ui.theme.configure({settings}) return pzr.ui.theme.metrics.u"))
	};
	assert_eq!(u("{ font_level = 1, scale = 1 }"), 16.0);
	assert_eq!(u("{ font_level = 2, scale = 1 }"), 16.0, "levels 1 and 2 give the first scale");
	assert_eq!(u("{ font_level = 3, scale = 1 }"), 32.0, "levels 3 to 5 the second");
	assert_eq!(u("{ font_level = 1, scale = 2 }"), 32.0);
	assert_eq!(u("{ font_level = 5, scale = 3 }"), 48.0, "never more than the third scale");
	kit.run("pzr.ui.theme.configure({ font_level = 1, scale = 1 })");
	assert_eq!(kit.number("return pzr.ui.theme.metrics.gap"), 4.0);
}

#[test]
fn a_gap_is_never_less_than_two_and_a_scroll_bar_never_less_than_ten() {
	let kit = kit();
	let small = |name: &str| kit.number(&format!("return pzr.ui.metrics_for(4).{name}"));
	assert_eq!([small("gap"), small("scrollbar"), small("handle_min")], [2.0, 10.0, 8.0]);
}

#[test]
fn every_text_colour_reaches_the_contrast_of_four_and_a_half_to_one_in_both_themes() {
	let kit = kit();
	for theme in ["dark", "light"] {
		let source = format!(
			"local ui = pzr.ui local theme = ui.themes.{theme} local least, worst = 100, '' \
			 for _, pair in ipairs(ui.contrast_pairs) do local ratio = ui.contrast(theme[pair[1]], theme[pair[2]]) \
			 if ratio < least then least = ratio worst = pair[1] .. ' on ' .. pair[2] end end return worst .. ' ' .. least"
		);
		let answer = kit.text(&source);
		let ratio: f64 = answer.rsplit(' ').next().unwrap().parse().unwrap();
		assert!(ratio >= 4.5, "{theme}: the weakest pair is {answer}");
	}
}

#[test]
fn a_theme_can_be_switched_and_an_unknown_name_gives_the_dark_one() {
	let kit = kit();
	assert_eq!(
		kit.text("pzr.ui.theme.configure({ theme = 'light' }) return pzr.ui.theme.name"),
		"light"
	);
	assert_eq!(
		kit.text("pzr.ui.theme.configure({ theme = 'nonsense' }) return pzr.ui.theme.name"),
		"dark"
	);
}
