//! The options the client follows while it runs (harness `ui_options`, docs/parity/options-audit.md): what a change made on an options screen, or by the Lua's own calls, does to
//! the state the window loop and the game read: the window the screens ask for, the pacing of the loop, the video modes the screens list, the options and the key bindings the
//! game follows, and the pointer's confinement. The interface is the shipped Lua; the window itself is not opened here (`tools/parity/ui_options/window_options.py` runs the
//! window half on a private display). Skipped with a message when the install or the API list is missing.

use pz_client::menu::lua_menu::{DEFAULT_WINDOW, LuaMenu, MenuOptions, start_window_asked};
use pz_core::local_config::{oracle_install, repo_root};
use pz_options::ClientOptionsStore;
use pz_render_window::logic::live_options::{Pacing, WindowRequest};
use pz_render_window::menu_window::MenuFrames;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
const SETTLE_FRAMES: u32 = 40;
/// The OPTIONS button of the main menu, in window pixels at 1280 by 720.
const OPTIONS_AT: (f32, f32) = (160.0, 523.0);

struct Session {
	menu: LuaMenu,
	step: u32,
}

impl Session {
	fn start() -> Option<Session> {
		Session::start_with(MenuOptions::default())
	}

	fn start_with(options: MenuOptions) -> Option<Session> {
		let Ok(install) = oracle_install() else {
			eprintln!("skipped: no install in .local/config.toml");
			return None;
		};
		if !repo_root().join(".local/lua-api/surface.txt").is_file() {
			eprintln!("skipped: no .local/lua-api/surface.txt");
			return None;
		}
		let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots");
		let mut session = Session { menu, step: 0 };
		session.run(SETTLE_FRAMES);
		// what the start itself changed is followed once, as the window loop does on its first passes
		session.menu.take_changed_options();
		session.menu.take_changed_key_bindings();
		Some(session)
	}

	fn run(&mut self, frames: u32) {
		for _ in 0..frames {
			self.step += 1;
			self.menu
				.frame(f64::from(self.step) * FRAME_MS, SIZE)
				.expect("a frame runs");
		}
	}

	fn lua(&mut self, chunk: &str) {
		self.menu.run_lua(chunk);
		self.run(2);
	}
}

#[test]
fn a_resolution_and_mode_the_screens_set_reach_the_window_once() {
	let Some(mut session) = Session::start() else {
		return;
	};
	assert_eq!(
		session.menu.take_window_request(),
		None,
		"no screen asked for a window"
	);
	session.lua("getCore():setResolutionAndFullScreen(1024, 768, false)");
	assert_eq!(
		session.menu.take_window_request(),
		Some(WindowRequest {
			width: 1024,
			height: 768,
			full_screen: false,
			borderless: false
		})
	);
	assert_eq!(
		session.menu.take_window_request(),
		None,
		"a request is taken once"
	);
	session.lua(
		"getCore():setOptionBorderlessWindow(true) getCore():setResolutionAndFullScreen(1280, 720, true)",
	);
	let full = session.menu.take_window_request().expect("a request");
	assert!(full.full_screen && full.borderless && (full.width, full.height) == (1280, 720));
	session.lua("getCore():setWindowed(true)");
	let windowed = session.menu.take_window_request().expect("a request");
	assert!(!windowed.full_screen && (windowed.width, windowed.height) == (1280, 720));
}

#[test]
fn the_vertical_sync_and_the_frame_rate_of_the_screens_pace_the_loop() {
	let Some(mut session) = Session::start() else {
		return;
	};
	assert_eq!(
		session.menu.pacing(),
		Some(Pacing::STOCK),
		"the stock's defaults: no sync, 60 a second"
	);
	session.lua("getCore():setOptionVSync(true) getPerformance():setFramerate(120)");
	assert_eq!(
		session.menu.pacing(),
		Some(Pacing {
			vsync: true,
			frame_limit: 120
		})
	);
	session.lua("getPerformance():setFramerateUncapped(true)");
	assert_eq!(
		session.menu.pacing().map(|pacing| pacing.frame_limit),
		Some(0),
		"an uncapped run has no limit"
	);
}

#[test]
fn the_pause_on_focus_loss_and_the_pointer_lock_follow_their_options() {
	let Some(mut session) = Session::start() else {
		return;
	};
	assert!(
		session.menu.pauses_without_focus(),
		"the stock pauses on focus loss by default"
	);
	session.lua("getCore():setOptionPauseOnFocusloss(false)");
	assert!(!session.menu.pauses_without_focus());
	assert_eq!(
		session.menu.pointer_mode(),
		pz_render_ui::PointerMode::Shown
	);
	session.lua("getCore():setOptionLockCursorToWindow(true)");
	assert_eq!(
		session.menu.pointer_mode(),
		pz_render_ui::PointerMode::Captured
	);
}

#[test]
fn a_changed_option_is_handed_to_the_window_and_the_game_once() {
	let Some(mut session) = Session::start() else {
		return;
	};
	assert!(
		session.menu.take_changed_options().is_none(),
		"nothing changed since the start"
	);
	session.lua("getCore():setOptionZoom(false) getCore():setOptionPanCameraWhileAiming(false)");
	let store = session
		.menu
		.take_changed_options()
		.expect("two options changed");
	assert_eq!(store.value("zoom"), Some("false"));
	assert_eq!(store.value("panCameraWhileAiming"), Some("false"));
	assert!(
		session.menu.take_changed_options().is_none(),
		"the change is handed over once"
	);
	session.lua("getCore():setOptionZoom(false)");
	assert!(
		session.menu.take_changed_options().is_none(),
		"the same value is no change"
	);
}

#[test]
fn a_rebound_key_is_handed_to_the_window_once_with_its_codes() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.lua("getCore():addKeyBinding('Forward', 200, 0, false, false, false)");
	let keys = session
		.menu
		.take_changed_key_bindings()
		.expect("a binding changed");
	let forward = keys.get("Forward").expect("the table names Forward");
	assert_eq!((forward.key, forward.alt_key), (200, 0));
	assert!(
		session.menu.take_changed_key_bindings().is_none(),
		"the change is handed over once"
	);
}

#[test]
fn the_screens_list_the_resolutions_the_window_offers_in_the_stocks_format() {
	let Some(mut session) = Session::start_with(MenuOptions::default().with_display_modes(vec![
		(800, 600),
		(1280, 720),
		(1366, 768),
		(1920, 1080),
	])) else {
		return;
	};
	session
		.menu
		.with_input(&mut |input| input.move_pointer(OPTIONS_AT.0, OPTIONS_AT.1));
	session.run(3);
	session.menu.with_input(&mut |input| input.press_button(0));
	session.run(4);
	session
		.menu
		.with_input(&mut |input| input.release_button(0));
	session.run(40);
	let listed = session.menu.lua_text(
		"local list = getCore():getScreenModes() local out = {} for i = 1, #list do out[#out + 1] = list[i] end return table.concat(out, '|')",
	);
	assert_eq!(listed, "800 x 600|1280 x 720|1366 x 768|1920 x 1080");
	let combo = session.menu.lua_text(
		"local box = nil for _, option in ipairs(MainOptions.instance.gameOptions.options) do if option.name == 'resolution' then box = option.control end end \
		 local out = {} for i = 1, #box.options do local item = box.options[i] out[#out + 1] = type(item) == 'table' and item.text or tostring(item) end return table.concat(out, '|')",
	);
	assert_eq!(
		combo, "1280 x 720 (CURRENT)|1280 x 720|1366 x 768|1920 x 1080",
		"the current size first, then the modes not smaller than it, in the display's order"
	);
}

#[test]
fn the_options_file_asks_for_its_window_only_when_the_program_names_none_and_the_file_exists() {
	let file = |text: &str| ClientOptionsStore::from_file_text(None, Some(text)).expect("a file");
	let asked = file("version=8\nwidth=1600\nheight=900\nfullScreen=false\n");
	assert_eq!(
		start_window_asked(&asked, DEFAULT_WINDOW),
		Some((1600, 900, false))
	);
	assert_eq!(
		start_window_asked(&asked, (800, 600)),
		None,
		"a window named on the command line stands"
	);
	let full = file("version=8\nwidth=1280\nheight=720\nfullScreen=true\n");
	assert_eq!(
		start_window_asked(&full, DEFAULT_WINDOW),
		Some((1280, 720, true))
	);
	let same = file("version=8\nwidth=1280\nheight=720\n");
	assert_eq!(
		start_window_asked(&same, DEFAULT_WINDOW),
		None,
		"the window the program opens is the one asked for"
	);
	assert_eq!(
		start_window_asked(&ClientOptionsStore::defaults(), DEFAULT_WINDOW),
		None,
		"no file, no request"
	);
}

#[test]
fn a_window_the_file_asked_for_is_handed_to_the_window_loop_on_the_first_frame() {
	let options = MenuOptions::default().with_start_window(Some((1600, 900, false)));
	let Some(mut session) = Session::start_with(options) else {
		return;
	};
	// the session start drained the options, not the window request
	assert_eq!(
		session
			.menu
			.take_window_request()
			.map(|request| (request.width, request.height)),
		Some((1600, 900))
	);
}
