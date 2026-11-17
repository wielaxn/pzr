//! The wheel over the library's windows (spec DF15, DF16; task DBG-A1a): a turn over a whole window is taken, the title bar and the parts that do not
//! scroll included, so the camera's `InterfaceWheel` is left no turn over it; a turn over the bare view is not taken; a collapsed window's body takes
//! nothing; the innermost scroll area takes the notch and keeps it at the end of its range.

#[allow(dead_code, reason = "the shared fixture also serves the other tests")]
mod support;

use support::{Kit, kit};

const PLAIN_WINDOW: &str = "W = pzr.ui.window({ id = 'plain', x = 10, y = 20, w = 200, h = 100, content = pzr.ui.label({ text = 'still' }) })";

/// Whether the interface took a turn of the wheel with the pointer at (x, y).
fn taken(
	kit: &Kit,
	x: f32,
	y: f32,
) -> bool {
	kit.move_pointer(x, y);
	kit.frames(2);
	kit.turn_wheel(-1);
	kit.frame();
	let taken = kit.client().input.wheel_taken.get();
	kit.frames(2);
	taken
}

#[test]
fn a_turn_over_any_part_of_a_window_is_taken_and_over_the_bare_view_it_is_not() {
	let kit = kit();
	kit.run(PLAIN_WINDOW);
	kit.frames(3);
	assert!(taken(&kit, 100.0, 30.0), "the title bar");
	assert!(taken(&kit, 100.0, 100.0), "a part that does not scroll");
	assert!(taken(&kit, 12.0, 118.0), "the corner of the frame");
	assert!(!taken(&kit, 500.0, 400.0), "the bare view is left to the camera");
}

#[test]
fn a_collapsed_windows_body_takes_nothing_and_its_title_still_does() {
	let kit = kit();
	kit.run(PLAIN_WINDOW);
	kit.frames(3);
	kit.run("W:set_collapsed(true)");
	kit.frames(3);
	assert!(taken(&kit, 100.0, 30.0), "the title bar of a collapsed window");
	assert!(!taken(&kit, 100.0, 100.0), "where the body was");
}

const SCROLL_WINDOW: &str = "local ui = pzr.ui local rows = {} for i = 1, 30 do rows[i] = ui.label({ id = 'r' .. i, text = 'row ' .. i }) end \
	S = ui.scroll({ id = 's', width = 'fill', height = 'fill', content = ui.column({ width = 'fill', children = rows }) }) \
	W = ui.window({ id = 'scrolling', x = 10, y = 20, w = 200, h = 100, content = S })";

#[test]
fn a_scroll_area_takes_the_notch_moves_by_whole_pixels_and_keeps_the_notch_at_the_end() {
	let kit = kit();
	kit.run(SCROLL_WINDOW);
	kit.frames(3);
	assert_eq!(kit.number("return S.scroll_y"), 0.0);
	assert!(taken(&kit, 100.0, 60.0));
	assert_eq!(kit.number("return S.scroll_y"), 48.0, "a notch is three units of 16 pixels");
	for _ in 0..40 {
		taken(&kit, 100.0, 60.0);
	}
	assert_eq!(
		kit.number("return S.scroll_y"),
		kit.number("return S.range_y"),
		"kept inside the range"
	);
	assert!(taken(&kit, 100.0, 60.0), "a notch at the end of the range is still taken");
}

#[test]
fn the_innermost_scroll_area_takes_the_notch_and_the_outer_one_does_not_move() {
	let kit = kit();
	kit.run(
		"local ui = pzr.ui local rows = {} for i = 1, 30 do rows[i] = ui.label({ text = 'inner ' .. i }) end \
		 INNER = ui.scroll({ id = 'inner', width = 'fill', height = 60, content = ui.column({ width = 'fill', children = rows }) }) \
		 local more = {} for i = 1, 20 do more[i] = ui.label({ text = 'outer ' .. i }) end \
		 OUTER = ui.scroll({ id = 'outer', width = 'fill', height = 'fill', content = ui.column({ width = 'fill', INNER, ui.column({ children = more }) }) }) \
		 W = ui.window({ id = 'nested', x = 10, y = 20, w = 200, h = 150, content = OUTER })",
	);
	kit.frames(3);
	for _ in 0..40 {
		taken(&kit, 60.0, 60.0);
	}
	assert_eq!(kit.number("return INNER.scroll_y"), kit.number("return INNER.range_y"));
	assert_eq!(kit.number("return OUTER.scroll_y"), 0.0, "no chaining to the outer area");
}
