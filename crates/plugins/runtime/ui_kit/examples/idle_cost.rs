//! Measures what a window of the library costs each frame when nothing changes: `cargo run -p pz-ui-kit --example idle_cost`. It runs the frames of the
//! headless client (the interface update, the pointer routing, the render order and the Lua draw of every window) for one window and for ten windows and
//! prints the milliseconds of a frame and the quads and clip edits of the draw list. No gate number is set from it yet (spec DBG-A1, "measured, no gate number").

#[allow(dead_code, reason = "the example uses part of the test fixture")]
#[path = "../tests/support/mod.rs"]
mod support;

use std::time::Instant;

const WARM_FRAMES: u32 = 30;
const TIMED_FRAMES: u32 = 300;

const WINDOW: &str = "local ui = pzr.ui local rows = {} for i = 1, 12 do rows[i] = ui.label({ text = 'Row ' .. i }) end \
	ui.window({ id = 'idle' .. N, title = 'Window ' .. N, x = 10 * N, y = 10 * N, w = 260, h = 180, content = ui.column({ padding = 8, gap = 4, \
	ui.row({ gap = 4, ui.button({ text = 'One' }), ui.button({ text = 'Two' }), ui.button({ glyph = 'gear' }) }), \
	ui.scroll({ width = 'fill', height = 'fill', content = ui.column({ width = 'fill', children = rows }) }) }) })";

fn measure(windows: u32) {
	let kit = support::kit();
	for n in 1..=windows {
		kit.run(&format!("N = {n} {WINDOW}"));
	}
	kit.frames(WARM_FRAMES);
	let start = Instant::now();
	kit.frames(TIMED_FRAMES);
	let per_frame = start.elapsed().as_secs_f64() * 1000.0 / f64::from(TIMED_FRAMES);
	let items = kit.items();
	println!(
		"{windows:>2} windows: {per_frame:.3} ms a frame, {} draw items (quads and clip edits)",
		items.len()
	);
}

fn main() {
	println!(
		"idle windows of the library, dev profile, headless client (the draw list is made, not painted)"
	);
	measure(1);
	measure(10);
}
