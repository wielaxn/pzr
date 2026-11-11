//! The window of the menu changes size (interface step U5; spec/ui/scaling.md S1, S2, S11): the core's screen takes the window's size at the next frame, `OnResolutionChange` fires once with the
//! old and the new size, the Lua lays its screens out again for the new size, the automatic font size level follows the height while the fonts already built stay, and a window of no size
//! (minimised) changes nothing. Skipped with a message when the install or the API list is missing.

use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_window::menu_window::MenuFrames;

const FRAME_MS: f64 = 1000.0 / 60.0;
const FIRST_SIZE: (u32, u32) = (1280, 720);
const SECOND_SIZE: (u32, u32) = (1920, 1080);
const SETTLE_FRAMES: u32 = 90;

struct Session {
	menu: LuaMenu,
	step: u32,
}

impl Session {
	fn start() -> Option<Session> {
		let Ok(install) = oracle_install() else {
			eprintln!("skipped: no install in .local/config.toml");
			return None;
		};
		if !repo_root().join(".local/lua-api/surface.txt").is_file() {
			eprintln!("skipped: no .local/lua-api/surface.txt");
			return None;
		}
		let menu =
			LuaMenu::boot(&install, FIRST_SIZE, &MenuOptions::default()).expect("the menu boots");
		let mut session = Session {
			menu,
			step: 0,
		};
		session.run(SETTLE_FRAMES, FIRST_SIZE);
		Some(session)
	}

	fn run(
		&mut self,
		frames: u32,
		window: (u32, u32),
	) {
		for _ in 0..frames {
			self.step += 1;
			self.menu.frame(f64::from(self.step) * FRAME_MS, window).expect("a frame runs");
		}
	}

	fn text(
		&self,
		chunk: &str,
	) -> String {
		self.menu.lua_text(chunk)
	}
}

#[test]
fn a_window_that_changes_size_gives_the_lua_its_new_size_once_and_the_screens_follow() {
	let Some(mut menu) = Session::start() else {
		return;
	};
	menu.menu.run_lua(
		"CHANGES = {} Events.OnResolutionChange.Add(function(a, b, c, d) CHANGES[#CHANGES + 1] = a .. 'x' .. b .. '>' .. c .. 'x' .. d end)",
	);
	menu.run(2, SECOND_SIZE);
	menu.run(10, SECOND_SIZE);
	assert_eq!(
		menu.text("return table.concat(CHANGES, ';')"),
		"1280x720>1920x1080",
		"one event, with the old and the new size"
	);
	assert_eq!(
		menu.text("return getCore():getScreenWidth() .. 'x' .. getCore():getScreenHeight()"),
		"1920x1080"
	);
	assert_eq!(
		menu.text("local m = MainScreen.instance return m:getWidth() .. 'x' .. m:getHeight()"),
		"1920x1080",
		"the main screen is laid out again for the new size"
	);
	assert!(menu.menu.callback_errors().is_empty(), "{:?}", menu.menu.callback_errors());
}

#[test]
fn the_automatic_font_size_follows_the_height_but_the_fonts_built_at_the_start_stay() {
	let Some(mut menu) = Session::start() else {
		return;
	};
	let height_of_small = "return getTextManager():getFontHeight(UIFont.Small) .. ''";
	let before = menu.text(height_of_small);
	assert_eq!(menu.text("return getCore():getOptionFontSizeReal() .. ''"), "1");
	menu.run(3, SECOND_SIZE);
	assert_eq!(
		menu.text("return getCore():getOptionFontSizeReal() .. ''"),
		"2",
		"at 1080 pixels high the automatic size is 2"
	);
	assert_eq!(
		menu.text(height_of_small),
		before,
		"the fonts are not built again when the window changes (S11)"
	);
}

#[test]
fn a_window_of_no_size_and_a_window_of_the_same_size_change_nothing() {
	let Some(mut menu) = Session::start() else {
		return;
	};
	menu.menu
		.run_lua("CHANGES = 0 Events.OnResolutionChange.Add(function() CHANGES = CHANGES + 1 end)");
	menu.run(3, (0, 0));
	menu.run(3, FIRST_SIZE);
	assert_eq!(menu.text("return CHANGES .. ''"), "0");
	assert_eq!(
		menu.text("return getCore():getScreenWidth() .. 'x' .. getCore():getScreenHeight()"),
		"1280x720"
	);
}
