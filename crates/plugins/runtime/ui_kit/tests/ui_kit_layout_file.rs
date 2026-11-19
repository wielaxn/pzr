//! The layout file `pzr/ui-layout.ini` (spec DF19; task DBG-A1a): written after a quiet second and not before, read when a window is first made, a saved
//! position clamped to the screen, an id the build does not know kept, a bad file ignored and its lines kept beside it.

#[allow(dead_code, reason = "the shared fixture also serves the other tests")]
mod support;

use std::fs;
use std::path::{Path, PathBuf};

use support::{Kit, kit, scratch};

fn layout_path(cache: &Path) -> PathBuf {
	cache.join("Lua").join("pzr").join("ui-layout.ini")
}

fn make_window(kit: &Kit) {
	kit.run("W = pzr.ui.window({ id = 'tools', x = 100, y = 80, w = 240, h = 160, content = pzr.ui.label({ text = 'x' }) })");
	kit.frames(2);
}

#[test]
fn a_change_is_written_after_a_quiet_second_and_not_before() {
	let (kit, cache) = (kit(), scratch("layout-write"));
	kit.use_cache(cache.clone());
	make_window(&kit);
	kit.run("W:set_rect(120, 90, 260, 170) pzr.ui.layout_file.note(W)");
	kit.wait_ms(500.0);
	assert!(!layout_path(&cache).exists(), "nothing is written within the quiet second");
	kit.run("W:set_rect(130, 95, 260, 170) pzr.ui.layout_file.note(W)");
	kit.wait_ms(700.0);
	assert!(!layout_path(&cache).exists(), "a second change starts the second again");
	kit.wait_ms(500.0);
	let text = fs::read_to_string(layout_path(&cache)).expect("the file was written");
	assert_eq!(
		text,
		"Version=1\n[ui]\n[window.tools]\nx=130\ny=95\nw=260\nh=170\nopen=true\ncollapsed=false\n"
	);
}

#[test]
fn the_saved_place_and_state_come_back_in_a_new_client_and_a_position_off_screen_is_brought_back() {
	let cache = scratch("layout-read");
	fs::create_dir_all(cache.join("Lua").join("pzr")).unwrap();
	fs::write(
		layout_path(&cache),
		"Version=1\n[ui]\ntheme=light\nscale=2\n[window.tools]\nx=-5000\ny=9000\nw=240\nh=160\nopen=false\ncollapsed=true\n[window.other]\nx=1\ny=2\nw=3\nh=4\nopen=true\ncollapsed=false\n",
	)
	.unwrap();
	let kit = kit();
	kit.use_cache(cache.clone());
	make_window(&kit);
	// The screen is 1280 by 720 and the unit 16: at least two units of the title stay in, the title bar stays above the bottom edge.
	assert_eq!(kit.number("return W.x"), 32.0 - 240.0);
	assert_eq!(kit.number("return W.y"), 720.0 - 24.0);
	assert!(!kit.flag("return W.open"));
	assert!(kit.flag("return W.collapsed"));
	assert_eq!(kit.text("return pzr.ui.layout_file.settings().theme"), "light");
	kit.run("W:set_collapsed(false)");
	kit.wait_ms(1100.0);
	let text = fs::read_to_string(layout_path(&cache)).expect("rewritten");
	assert!(
		text.contains("[window.other]\nx=1\ny=2\nw=3\nh=4\n"),
		"an id the build does not know is kept: {text}"
	);
}

#[test]
fn a_bad_file_is_ignored_and_its_lines_are_kept_beside_it() {
	let (kit, cache) = (kit(), scratch("layout-bad"));
	fs::create_dir_all(cache.join("Lua").join("pzr")).unwrap();
	fs::write(layout_path(&cache), "Version=7\nnonsense\n").unwrap();
	kit.use_cache(cache.clone());
	make_window(&kit);
	assert_eq!(kit.number("return W.x"), 100.0, "the window keeps its own place");
	let kept =
		fs::read_to_string(cache.join("Lua").join("pzr").join("ui-layout-bad.ini")).expect("kept");
	assert_eq!(kept, "Version=7\nnonsense\n");
}

#[test]
fn a_file_with_a_line_that_is_no_setting_is_bad_too() {
	let (kit, cache) = (kit(), scratch("layout-bad-line"));
	fs::create_dir_all(cache.join("Lua").join("pzr")).unwrap();
	fs::write(layout_path(&cache), "Version=1\n[window.tools]\nx=10\nthis is not a setting\n")
		.unwrap();
	kit.use_cache(cache.clone());
	make_window(&kit);
	assert_eq!(kit.number("return W.x"), 100.0);
	assert!(cache.join("Lua").join("pzr").join("ui-layout-bad.ini").exists());
}

#[test]
fn a_window_made_twice_with_one_id_is_one_window() {
	let kit = kit();
	make_window(&kit);
	assert!(kit.flag("return pzr.ui.window({ id = 'tools' }) == W"));
	assert_eq!(kit.number("return #pzr.ui.all_windows()"), 1.0);
}
