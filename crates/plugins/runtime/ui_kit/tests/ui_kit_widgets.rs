//! The widgets of the first slice headless, over the built-in font (task DBG-A1a; ledger `ui.dbgfw.*`): a window of each widget draws the rectangles
//! and text calls the layout gives, drags, resizes, raises, collapses and closes; `fill` weights and clamps follow a table; a press on a button calls the
//! handler once and a press that leaves does not.

#[allow(dead_code, reason = "the shared fixture also serves the other tests")]
mod support;

use support::{Kit, kit};

const WINDOW: &str = "pzr.ui.window({ id = 'w', title = 'Window', x = 10, y = 20, w = 200, h = 100, content = pzr.ui.column({ padding = 0, \
	pzr.ui.button({ id = 'go', text = 'Go', width = 60, height = 20, on_click = function() CLICKS = (CLICKS or 0) + 1 end }) }) })";

fn open_window(kit: &Kit) {
	kit.run(&format!("CLICKS = 0 W = {WINDOW}"));
	kit.frames(3);
}

#[test]
fn a_window_draws_its_frame_title_bar_and_content_at_the_metrics_of_the_unit() {
	let kit = kit();
	open_window(&kit);
	let rects = kit.rectangles();
	// The unit is the 16-pixel line of the built-in font: the title bar is 24 pixels high, the frame one pixel.
	assert_eq!(
		(rects[0].0, rects[0].1, rects[0].2, rects[0].3),
		(10.0, 20.0, 200.0, 100.0),
		"the window's own ground"
	);
	assert_eq!(
		(rects[1].0, rects[1].1, rects[1].2, rects[1].3),
		(11.0, 21.0, 198.0, 24.0),
		"the title bar"
	);
	let button = rects.iter().find(|r| (r.0, r.1, r.2, r.3) == (11.0, 45.0, 60.0, 20.0));
	assert!(button.is_some(), "the button is at the content's top left: {rects:?}");
	assert!(
		!kit.glyphs().is_empty(),
		"the title and the button text are drawn with the built-in font"
	);
}

#[test]
fn the_title_bar_drags_the_window_and_the_position_stays_on_the_screen() {
	let kit = kit();
	open_window(&kit);
	kit.move_pointer(100.0, 30.0);
	kit.frames(2);
	kit.press();
	kit.frames(2);
	kit.move_pointer(160.0, 70.0);
	kit.frames(2);
	kit.release();
	kit.frames(2);
	assert_eq!(kit.number("return W.x"), 70.0);
	assert_eq!(kit.number("return W.y"), 60.0);
	// Dragged far to the left, at least two units of the title stay on the screen.
	kit.move_pointer(80.0, 70.0);
	kit.frames(2);
	kit.press();
	kit.frames(2);
	kit.move_pointer(-2000.0, 70.0);
	kit.frames(2);
	kit.release();
	kit.frames(2);
	assert_eq!(kit.number("return W.x"), 32.0 - 200.0);
}

#[test]
fn the_corner_grip_resizes_the_window_down_to_its_content() {
	let kit = kit();
	open_window(&kit);
	kit.move_pointer(208.0, 118.0);
	kit.frames(2);
	kit.press();
	kit.frames(2);
	kit.move_pointer(300.0, 200.0);
	kit.frames(2);
	kit.release();
	kit.frames(2);
	assert_eq!((kit.number("return W.w"), kit.number("return W.h")), (292.0, 182.0));
	kit.move_pointer(300.0, 200.0);
	kit.frames(2);
	kit.press();
	kit.frames(2);
	kit.move_pointer(0.0, 0.0);
	kit.frames(2);
	kit.release();
	kit.frames(2);
	// The least size is the content's: the button's 60 pixels plus the frame, the title bar plus the button's 20 pixels (24 + 2 + 20).
	assert_eq!((kit.number("return W.w"), kit.number("return W.h")), (62.0, 46.0));
}

#[test]
fn a_press_raises_the_window_to_the_front() {
	let kit = kit();
	kit.run(
		"A = pzr.ui.window({ id = 'a', x = 10, y = 10, w = 120, h = 60, content = pzr.ui.label({ text = 'a' }) }) \
		 B = pzr.ui.window({ id = 'b', x = 60, y = 10, w = 120, h = 60, content = pzr.ui.label({ text = 'b' }) })",
	);
	kit.frames(3);
	let order = |kit: &Kit| -> Vec<f32> {
		kit.rectangles().iter().filter(|r| r.2 == 120.0 && r.3 == 60.0).map(|r| r.0).collect()
	};
	assert_eq!(order(&kit), [10.0, 60.0], "the second window made is in front");
	kit.click_at(20.0, 20.0);
	assert_eq!(order(&kit), [60.0, 10.0], "a press on the first window raises it");
}

#[test]
fn a_double_press_on_the_title_collapses_the_window_to_its_title_bar_and_again_opens_it() {
	let kit = kit();
	open_window(&kit);
	kit.move_pointer(100.0, 30.0);
	kit.frames(2);
	for _ in 0..2 {
		kit.press();
		kit.frames(1);
		kit.release();
		kit.frames(2);
	}
	assert!(kit.flag("return W.collapsed"));
	assert_eq!(kit.number("return W.el:getHeight()"), 26.0);
	for _ in 0..2 {
		kit.press();
		kit.frames(1);
		kit.release();
		kit.frames(2);
	}
	assert!(!kit.flag("return W.collapsed"));
	assert_eq!(kit.number("return W.el:getHeight()"), 100.0);
}

#[test]
fn the_close_button_closes_the_window_and_calls_its_handler_once() {
	let kit = kit();
	kit.run("CLOSED = 0 W = pzr.ui.window({ id = 'c', x = 10, y = 20, w = 200, h = 100, on_close = function() CLOSED = CLOSED + 1 end, content = pzr.ui.label({ text = 'x' }) })");
	kit.frames(3);
	// The close button is a square of the title bar's height less six, three pixels from its corner.
	kit.click_at(10.0 + 200.0 - 1.0 - 18.0 - 3.0 + 9.0, 20.0 + 1.0 + 3.0 + 9.0);
	assert!(!kit.flag("return W.open"));
	assert!(!kit.flag("return W.el:isVisible()"));
	assert_eq!(kit.number("return CLOSED"), 1.0);
}

#[test]
fn a_press_and_release_on_a_button_calls_the_handler_once() {
	let kit = kit();
	open_window(&kit);
	kit.click_at(30.0, 50.0);
	assert_eq!(kit.number("return CLICKS"), 1.0);
}

#[test]
fn a_press_that_leaves_the_button_before_the_release_does_not_click() {
	let kit = kit();
	open_window(&kit);
	kit.move_pointer(30.0, 50.0);
	kit.frames(2);
	kit.press();
	kit.frames(2);
	kit.move_pointer(150.0, 90.0);
	kit.frames(2);
	kit.release();
	kit.frames(2);
	assert_eq!(kit.number("return CLICKS"), 0.0);
}

/// One case of the layout table: the box's direction and size, its children as `{size, weight, min, max}` of the main axis (a number, or `fill`), and the sizes
/// along the main axis the arrange pass must give.
struct Case {
	name: &'static str,
	dir: &'static str,
	extent: u32,
	gap: u32,
	children: &'static str,
	expected: &'static [i32],
}

const CASES: &[Case] = &[
	Case {
		name: "fixed sizes are taken first and fill children share what is left by weight",
		dir: "row",
		extent: 200,
		gap: 0,
		children: "{ width = 50 }, { width = 'fill', weight = 1 }, { width = 'fill', weight = 3 }",
		expected: &[50, 38, 112],
	},
	Case {
		name: "the remainder pixels go one each to the first fill children",
		dir: "row",
		extent: 100,
		gap: 0,
		children: "{ width = 'fill' }, { width = 'fill' }, { width = 'fill' }",
		expected: &[34, 33, 33],
	},
	Case {
		name: "gaps and margins are taken out before the share",
		dir: "row",
		extent: 100,
		gap: 10,
		children: "{ width = 'fill' }, { width = 'fill', margin = 5 }",
		expected: &[40, 40],
	},
	Case {
		name: "a size is clamped to its minimum and maximum",
		dir: "row",
		extent: 100,
		gap: 0,
		children: "{ width = 'fill', max_width = 20 }, { width = 'fill', min_width = 70 }",
		expected: &[20, 70],
	},
	Case {
		name: "a column shares its height the same way",
		dir: "column",
		extent: 90,
		gap: 0,
		children: "{ height = 'fill', weight = 2 }, { height = 'fill', weight = 1 }",
		expected: &[60, 30],
	},
	Case {
		name: "a hidden child takes no room and no gap",
		dir: "row",
		extent: 100,
		gap: 10,
		children: "{ width = 'fill' }, { width = 30, visible = false }, { width = 'fill' }",
		expected: &[45, 45],
	},
];

#[test]
fn fill_weights_gaps_and_clamps_follow_the_table() {
	for case in CASES {
		let kit = kit();
		let main = if case.dir == "row" {
			"w"
		} else {
			"h"
		};
		let source = format!(
			"local ui = pzr.ui local specs = {{ {children} }} local boxes = {{}} \
			 for i, spec in ipairs(specs) do spec.id = 'c' .. i boxes[i] = ui.panel({{ width = spec.width, height = spec.height, weight = spec.weight, \
			 min_width = spec.min_width, max_width = spec.max_width, margin = spec.margin, visible = spec.visible, padding = 0 }}) end \
			 local box = ui.{dir}({{ gap = {gap}, padding = 0, children = boxes }}) \
			 ui.layout.measure(box) ui.layout.place(box, 0, 0, {w}, {h}) \
			 local sizes = {{}} for _, child in ipairs(boxes) do if child:get('visible') ~= false then sizes[#sizes + 1] = child.{main} end end \
			 return table.concat(sizes, ',')",
			children = case.children,
			dir = case.dir,
			gap = case.gap,
			w = if case.dir == "row" {
				case.extent
			} else {
				50
			},
			h = if case.dir == "column" {
				case.extent
			} else {
				50
			},
			main = main,
		);
		let expected: Vec<String> = case.expected.iter().map(i32::to_string).collect();
		assert_eq!(kit.text(&source), expected.join(","), "{}", case.name);
	}
}
