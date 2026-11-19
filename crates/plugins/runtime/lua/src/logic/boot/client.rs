//! The client start after the Lua files have run: the events that fire before the first frame and the screens up to the main menu, in the
//! order of spec/ui/boot-and-flow.md (B1 steps 16 and 18, B3, B5, B6). Errors in listeners are never fatal; they go in the report's log.

use std::path::PathBuf;

use pz_lua::{HOST_OBJECT_KIND, HandleBits, Lua, LuaError, Value};
use pz_lua_classes::classes::zombie::game_states::terms_of_service_state::CLASS_NAME as TERMS_CLASS;
use pz_lua_classes::support::client::ClientState;
use pz_lua_classes::support::random_seed::FIXED_RANDOM_SEED;
use pz_options::ClientOptionsStore;

use super::BootError;
use super::report::{BootReport, TermsScreen};
use super::start_kind::StartKind;
use crate::logic::host::EventRegistry;

/// The event that fires once the sound banks are loaded, before the world texture packs (spec/ui/boot-and-flow.md B1 step 16).
const EVENT_LOAD_SOUND_BANKS: &str = "OnLoadSoundBanks";
/// The event that closes the boot work (B1 step 18); the frame loop begins after it.
const EVENT_GAME_BOOT: &str = "OnGameBoot";
/// The event of a changed screen size: old width and height, then new width and height (spec/ui/events.md).
const EVENT_RESOLUTION_CHANGE: &str = "OnResolutionChange";
/// The event the terms screen fires on entry, with the screen object (B5).
const EVENT_GAME_STATE_ENTER: &str = "OnGameStateEnter";
/// The event the main menu fires on every entry (B6).
const EVENT_MAIN_MENU_ENTER: &str = "OnMainMenuEnter";
/// The event that closes an explicit reset of the Lua world, with the reason (B14b).
const EVENT_RESET_LUA: &str = "OnResetLua";

/// The language of a first start (spec/data/translations.md L1).
const DEFAULT_LANGUAGE: &str = "EN";

/// The version of the terms of this build (spec/ui/options.md O20).
const ACCEPTED_TERMS_VERSION: &str = "1";
/// The sandbox option `Zombies` value that means no zombie at all (zombie-population P3).
const NO_ZOMBIES: u8 = 6;

/// The video modes of the oracle's virtual display, which the headless client lists in the options screen (spec/ui/options.md O11; oracle
/// `screenresolution.ini`). The window's own size is added when it is not one of them.
// pzr:dev D206 the video modes the options screen offers are this fixed list plus the window's size; the stock lists the modes of the display
pub const DEFAULT_DISPLAY_MODES: [(u32, u32); 16] = [
	(320, 200),
	(320, 240),
	(640, 350),
	(640, 400),
	(720, 400),
	(640, 480),
	(720, 480),
	(768, 480),
	(800, 500),
	(864, 486),
	(800, 600),
	(928, 580),
	(960, 600),
	(1024, 576),
	(1152, 720),
	(1280, 720),
];

/// The window size change the stock client reports once at start-up: the window is made small, then set to the size of the options.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolutionChange {
	pub old_width: u32,
	pub old_height: u32,
	pub new_width: u32,
	pub new_height: u32,
}

impl ResolutionChange {
	fn arguments(self) -> [Value; 4] {
		[self.old_width, self.old_height, self.new_width, self.new_height]
			.map(|number| Value::Number(f64::from(number)))
	}
}

/// What the client starts with.
#[derive(Clone, Debug)]
pub struct ClientStart {
	pub resolution: ResolutionChange,
	/// The folder the client keeps its files in; none: the Lua's files do not exist (a key file read is empty).
	pub cache_dir: Option<PathBuf>,
	/// The client options: the values of `options.ini` and the command line, and the file the options screen writes. The language (a code of a
	/// folder of `Translate`, compared ignoring letter case; an empty or unknown code gives English, spec/data/translations.md L5), the font size,
	/// the dyslexic font and the version of the terms the player accepted (the terms dialog shows when it differs from the Lua's own) are read
	/// from it.
	pub options: ClientOptionsStore,
	/// The video modes the options screen lists; none: the headless list.
	pub display_modes: Vec<(u32, u32)>,
	/// Why this Lua world is made.
	pub kind: StartKind,
	/// Whether a character the font of a text lacks is drawn with the install's Chinese, Japanese, Korean and Thai fonts instead of as `?` (the
	/// render switch of registry row Q333; drawing only, measures do not change). Off for a start that follows the stock's picture.
	pub fallback_glyph_font: bool,
	/// Whether the clips a failed `prerender` or `render` left open are closed when it ends (the switch `fix-close-failed-clips`, registry row Q345).
	/// Off keeps the original's leak, which blanks the rest of the interface.
	pub close_failed_clips: bool,
	/// Whether a new game's loading screen shows its click prompt as soon as the world is ready, without the intro texts' 33 seconds (the switch
	/// `skip-new-game-intro-wait`, registry row Q348). Off keeps the original's wait.
	pub skip_new_game_intro_wait: bool,
	/// The number of zombies a new game gets when the screens leave the sandbox option `Zombies` at its default (6 is none); none: the screens' value stands.
	pub new_game_zombies: Option<u8>,
	/// The seed of the host's random generator (the world seed box, the start point and the outfit draws): a start made in this process keeps the library's
	/// fixed seed; the client program gives the clock's, or the one a setting pins (`number.extra-random-seed`).
	pub random_seed: u64,
	/// Debug mode for the process (`-debug`, spec/ui/debug-mode.md DB1): `getDebug()` answers true, the debug options read their stored values and the
	/// classes of the reflection helpers exist. It is fixed for the run (DB4).
	pub debug_mode: bool,
}

impl Default for ClientStart {
	/// The window of the stock client at the first start (spec/ui/boot-and-flow.md B1 step 2): 640 by 480, then 1280 by 720, with no options file.
	fn default() -> Self {
		let mut options = ClientOptionsStore::defaults();
		options.set("language", DEFAULT_LANGUAGE).expect("the default language is a language");
		// pzr:dev D122 the client starts with the terms of service accepted; a first start of the stock shows the terms dialog
		options.set("termsOfServiceVersion", ACCEPTED_TERMS_VERSION).expect("a version number");
		ClientStart {
			resolution: ResolutionChange {
				old_width: 640,
				old_height: 480,
				new_width: 1280,
				new_height: 720,
			},
			cache_dir: None,
			options,
			display_modes: Vec::new(),
			kind: StartKind::default(),
			fallback_glyph_font: false,
			close_failed_clips: false,
			skip_new_game_intro_wait: false,
			// pzr:dev D350 a new game has no zombies (`Zombies` 6) unless the screens set another count: the slice's world is calm until zombies are drawn
			new_game_zombies: Some(NO_ZOMBIES),
			random_seed: FIXED_RANDOM_SEED,
			debug_mode: false,
		}
	}
}

/// The accepted version of the terms the options start with: none (spec/ui/options.md O20).
const NO_TERMS_ACCEPTED: &str = "-1";

impl ClientStart {
	/// The start with these options in place of the defaults. Options that came from no file and name no accepted version of the terms get the accepted version of
	/// this build, as the defaults of a start do.
	pub fn with_options(
		mut self,
		mut options: ClientOptionsStore,
	) -> ClientStart {
		// pzr:dev D122 a client started with no options file starts with the terms of service accepted; a first start of the stock shows the terms dialog
		if !options.read_from_file()
			&& options.value("termsOfServiceVersion") == Some(NO_TERMS_ACCEPTED)
		{
			options.set("termsOfServiceVersion", ACCEPTED_TERMS_VERSION).expect("a version number");
		}
		self.options = options;
		self
	}

	/// Sets one option for this start; a name or value the stock refuses is an error.
	pub fn set_option(
		&mut self,
		name: &str,
		text: &str,
	) -> Result<(), String> {
		self.options.set(name, text).map_err(|why| why.to_string())
	}

	/// The option `language`.
	pub fn language(&self) -> String {
		self.options.value("language").unwrap_or(DEFAULT_LANGUAGE).to_owned()
	}

	/// The option `fontSize`: 1 to 5, or 6 for the size the window's height gives (spec/ui/fonts-and-text.md F16).
	pub fn font_size(&self) -> u32 {
		self.options.value("fontSize").and_then(|text| text.parse().ok()).unwrap_or(6)
	}

	/// The option `enableDyslexicFont` (F4).
	pub fn dyslexic_font(&self) -> bool {
		self.options.value("enableDyslexicFont") == Some("true")
	}

	/// The video modes the options screen lists: the given ones or the headless list, with the window's own size last when it is missing.
	pub fn modes(&self) -> Vec<(u32, u32)> {
		let mut modes = if self.display_modes.is_empty() {
			DEFAULT_DISPLAY_MODES.to_vec()
		} else {
			self.display_modes.clone()
		};
		let window = (self.resolution.new_width, self.resolution.new_height);
		if !modes.contains(&window) {
			modes.push(window);
		}
		modes
	}
}

/// Fires the boot events, enters the terms screen and then the main menu, and applies the root list changes the menu's Lua asked for (what the
/// first frame's interface update does first, spec/ui/element-tree.md T19).
pub fn start_client(
	lua: &Lua,
	events: &EventRegistry,
	options: &ClientStart,
	client: &ClientState,
	report: &mut BootReport,
) -> Result<(), BootError> {
	client.screen.set((options.resolution.new_width, options.resolution.new_height));
	if options.kind == StartKind::ProcessStart {
		fire(client, events, EVENT_LOAD_SOUND_BANKS, &[], report)?;
	}
	fire(client, events, EVENT_GAME_BOOT, &[], report)?;
	if options.kind == StartKind::ProcessStart {
		fire(client, events, EVENT_RESOLUTION_CHANGE, &options.resolution.arguments(), report)?;
	}
	enter_terms_screen(lua, events, client, report)?;
	fire(client, events, EVENT_MAIN_MENU_ENTER, &[], report)?;
	if let StartKind::AfterReset(reason) = &options.kind {
		fire(client, events, EVENT_RESET_LUA, &[Value::text(reason)], report)?;
	}
	client.tree.borrow_mut().apply_root_changes();
	report.fired_events = events.fired_events();
	Ok(())
}

/// Enters the terms screen: fires its event with the screen object and notes whether the Lua took the screen over and let it go (B5).
fn enter_terms_screen(
	lua: &Lua,
	events: &EventRegistry,
	client: &ClientState,
	report: &mut BootReport,
) -> Result<(), BootError> {
	let bits = HandleBits {
		raw: 0,
		kind: HOST_OBJECT_KIND,
	};
	let screen = lua.make_object(bits, TERMS_CLASS)?;
	fire(client, events, EVENT_GAME_STATE_ENTER, &[screen], report)?;
	report.terms_screen =
		match (client.terms_screen_created.get(), client.terms_screen_exit_asked.get()) {
			(false, _) => TermsScreen::LeftAtOnce,
			(true, true) => TermsScreen::Exited,
			(true, false) => TermsScreen::Waiting,
		};
	Ok(())
}

fn fire(
	client: &ClientState,
	events: &EventRegistry,
	name: &str,
	arguments: &[Value],
	report: &mut BootReport,
) -> Result<(), LuaError> {
	client.not_yet.set_context(name);
	for error in events.trigger(name, arguments)? {
		report
			.log
			.push(format!("ERROR: Lua event {}> {}{}", error.event, error.message, error.stack));
		report.event_errors.push(error);
	}
	Ok(())
}
