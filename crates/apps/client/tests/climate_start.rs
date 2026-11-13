//! The climate on the start path of a solo game (slice step S0.5, spec/sim/live-start.md LS18, LS34), through the Lua host and its state machine, without a
//! window: every climate channel reads 0 when the new game's event fires and is live when the game starts, `OnClimateTick` fires when the game screen is
//! entered, the manager is the argument of `OnClimateManagerInit`, and no Lua error of the start path names the climate. With `PZR_S0_ROWS_DIR` the rows
//! `check_s0_start.py --ours` reads (row W1) are written. Skipped with a message when the install or the API list is missing.

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ClientStart, LuaHost, Screen};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due, and the build's limit (as in `solo_flow`).
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;

const PRESS_NEXT_CHUNK: &str = r#"
local main = MainScreen.instance
local function press(screen)
	if screen and screen.getIsVisible and screen:getIsVisible() then screen:onOptionMouseDown({ internal = "NEXT" }) return true end
end
if press(WorldSelect and WorldSelect.instance) then return end
if main.sandOptions and main.sandOptions:getIsVisible() then main.sandOptions:onOptionMouseDown({ internal = "PLAY" }) return end
if press(MapSpawnSelect and MapSpawnSelect.instance) then return end
if press(main.charCreationProfession) then return end
press(main.charCreationMain)
"#;
const START_CHUNK: &str = r#"
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
solo:onItemClick(solo.panels[1], 0, 0)
solo:clickPlay()
"#;

/// Records the climate at the two events the checker row W1 compares, and what `OnClimateManagerInit` was given.
const WATCH_THE_CLIMATE: &str = r#"
local NAMES = { "getTemperature", "getHumidity", "getWindIntensity", "getCloudIntensity", "getFogIntensity", "getRainIntensity", "getSnowIntensity",
	"getNightStrength", "getDayLightStrength", "getGlobalLightIntensity", "getAirMassTemperature", "getBaseTemperature" }
S05 = { ticks = 0 }
local function take(into)
	local c = getClimateManager()
	for _, n in ipairs(NAMES) do into[n] = c[n](c) end
	into.raining = c:isRaining()
	into.dawn = c:getSeason():getDawn()
	into.dusk = c:getSeason():getDusk()
end
Events.OnClimateManagerInit.Add(function(manager) S05.init_argument = manager ~= nil and manager:getSeason():getDawn() end)
Events.OnNewGame.Add(function() S05.new = {} take(S05.new) end)
Events.OnClimateTick.Add(function(manager) S05.ticks = S05.ticks + 1 S05.tick_argument = manager ~= nil end)
Events.OnGameStart.Add(function() S05.start = {} take(S05.start) end)
"#;

const NAMES: [&str; 12] = [
	"getTemperature",
	"getHumidity",
	"getWindIntensity",
	"getCloudIntensity",
	"getFogIntensity",
	"getRainIntensity",
	"getSnowIntensity",
	"getNightStrength",
	"getDayLightStrength",
	"getGlobalLightIntensity",
	"getAirMassTemperature",
	"getBaseTemperature",
];
/// The names of the climate and the season that an error of the start path must not mention.
const CLIMATE_MEMBERS: [&str; 6] = [
	"getColNightNoMoon",
	"getSeason",
	"getDawn",
	"getDusk",
	"getClimateManager",
	"getWeatherPeriod",
];

struct Session {
	host: LuaHost,
	step: u32,
	event_errors: Vec<String>,
	cache: std::path::PathBuf,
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
		let cache = std::env::temp_dir().join(format!("pz-climate-start-{}", std::process::id()));
		let _ = std::fs::remove_dir_all(&cache);
		std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
		let mut start = ClientStart::default();
		start.resolution.new_width = SIZE.0;
		start.resolution.new_height = SIZE.1;
		start.cache_dir = Some(cache.clone());
		let host = LuaHost::boot_client(&install, None, &start).expect("the client boots");
		Some(Session {
			host,
			step: 0,
			event_errors: Vec::new(),
			cache,
		})
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let report =
				self.host.run_frame(f64::from(self.step) * FRAME_MS).expect("a frame runs");
			for error in &report.event_errors {
				self.event_errors.push(format!("{}: {}", error.event, error.message));
			}
			if let Some(kind) = report.reset {
				self.host.reset_lua(kind).expect("the Lua world is made again");
			}
		}
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.host.lua().exec(chunk, "=climate-start").expect("the chunk runs");
	}

	fn number(
		&self,
		expression: &str,
	) -> f64 {
		self.host.lua().eval(&format!("return {expression}"), "=climate-start").expect("the value")
			[0]
		.as_number()
		.expect("a number")
	}

	fn play_to_the_game(&mut self) {
		self.frames(30);
		self.lua(WATCH_THE_CLIMATE);
		self.lua(START_CHUNK);
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		assert_eq!(self.host.screen(), Screen::GameLoading);
		self.frames(LOADING_FRAMES);
		self.host.with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.host.with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.host.with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
		assert_eq!(self.host.screen(), Screen::InGame);
	}
}

impl Drop for Session {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

#[test]
fn the_climate_reads_zero_at_the_new_game_and_is_live_at_the_game_start() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.play_to_the_game();
	for name in NAMES {
		assert_eq!(session.number(&format!("S05.new.{name}")), 0.0, "{name} at OnNewGame");
	}
	let temperature = session.number("S05.start.getTemperature");
	assert!((5.0..30.0).contains(&temperature), "the temperature at OnGameStart: {temperature}");
	assert_eq!(session.number("S05.start.getNightStrength"), 0.0, "09:00 is day");
	assert!(session.number("S05.start.getDayLightStrength") > 0.7);
	assert!((session.number("S05.start.dawn") - 7.05).abs() < 0.05);
	assert!((session.number("S05.start.dusk") - 21.58).abs() < 0.05);
	assert_eq!(
		session.number("S05.ticks"),
		1.0,
		"OnClimateTick fires once when the game screen is entered"
	);
	write_rows(&session);
}

#[test]
fn the_manager_is_the_argument_of_the_climate_events_and_no_start_error_names_the_climate() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.play_to_the_game();
	session.frames(60);
	let lua = session.host.lua();
	let flag = |expression: &str| {
		lua.eval(&format!("return {expression}"), "=climate-start").expect("the value")[0].as_bool()
	};
	assert_eq!(flag("S05.tick_argument"), Some(true));
	assert!(session.number("S05.init_argument") > 0.0, "OnClimateManagerInit got the manager");
	let mut errors = session.event_errors.clone();
	errors.extend(session.host.log_lines().into_iter().filter(|line| line.starts_with("ERROR")));
	let about_the_climate: Vec<&String> = errors
		.iter()
		.filter(|text| CLIMATE_MEMBERS.iter().any(|member| text.contains(member)))
		.collect();
	assert!(about_the_climate.is_empty(), "Lua errors name the climate: {about_the_climate:?}");
	assert!(
		!session
			.host
			.client()
			.not_yet
			.calls()
			.keys()
			.any(|label| label.starts_with("ClimateManager.")),
		"a climate name answers as a placeholder: {:?}",
		session.host.client().not_yet.calls().keys().collect::<Vec<_>>()
	);
}

/// The rows `check_s0_start.py --ours` reads for row W1: the climate numbers at `OnNewGame` and at `OnGameStart`.
fn write_rows(session: &Session) {
	let Ok(folder) = std::env::var("PZR_S0_ROWS_DIR") else {
		return;
	};
	let snapshot = |event: &str, key: &str| {
		let mut row = serde_json::Map::new();
		row.insert("tag".to_owned(), event.into());
		for name in NAMES {
			row.insert(
				format!("climate.{name}"),
				session.number(&format!("S05.{key}.{name}")).into(),
			);
		}
		serde_json::json!({"kind": "probe", "tag": "s0_snap", "d": row}).to_string()
	};
	let lines = [snapshot("OnNewGame", "new"), snapshot("OnGameStart", "start")];
	let folder = std::path::Path::new(&folder).join("climate-1280x720");
	std::fs::create_dir_all(&folder).expect("the rows folder");
	std::fs::write(folder.join("mod_output.jsonl"), lines.join("\n") + "\n").expect("the rows");
}
