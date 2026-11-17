//! The weather of the played game reaches the pictures (task W5L): a weather period, a fog and a snowfall that the shipped Lua calls start in a game
//! started from the menu are in the climate the game hands its window each frame (`Play::live_weather`), with the options of the client and the sandbox,
//! and the climate of the sky carries the manager's own light colour. The pictures themselves are checked beside it: `weather_over_canvas` (the layers
//! over a canvas) and `tools/parity/client_window/weather_live.py` (the window of the game). No window, no GPU. Skipped with a message when the install or
//! the API list is missing.

use std::time::Duration;

use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::lighting::sky::sky_light_of;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::SceneFile;
use pz_render_ui::UiFrame;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The most frames a weather takes to reach the window's channels: a game minute at the fastest speed is 3.75 seconds of a game hour's 225 updates,
/// and the shipped start stage of a period lasts an hour.
const WEATHER_FRAMES: u32 = 700;
/// The most frames the fastest speed takes to run the clock to an hour of the day: a game hour is about 225 updates, a day 5,400.
const HOUR_FRAMES_LIMIT: u32 = 6000;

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
const FASTEST: &str = r#"UIManager.getSpeedControls():ButtonClicked("Wait")"#;
const NORMAL: &str = r#"UIManager.getSpeedControls():ButtonClicked("Play")"#;
/// The shipped calls that start a rain period and a snowfall, and the admin values of the fog (the ids are `ClimateManager.FLOAT_*` and `BOOL_*`).
const TRIGGER_RAIN: &str = "getClimateManager():triggerCustomWeatherStage(2, 4)";
const FORCE_FOG: &str = r#"
local fog = getClimateManager():getClimateFloat(ClimateManager.FLOAT_FOG_INTENSITY)
fog:setEnableAdmin(true)
fog:setAdminValue(0.9)
"#;
const FORCE_SNOW: &str = r#"
local climate = getClimateManager()
local snow = climate:getClimateBool(ClimateManager.BOOL_IS_SNOW)
snow:setEnableAdmin(true)
snow:setAdminValue(true)
local precipitation = climate:getClimateFloat(ClimateManager.FLOAT_PRECIPITATION_INTENSITY)
precipitation:setEnableAdmin(true)
precipitation:setAdminValue(0.7)
"#;
const CLEAR_ALL: &str = "local c = getClimateManager() c:stopWeatherAndThunder() c:resetAdmin()";

struct Game {
	menu: LuaMenu,
	step: u32,
	last: UiFrame,
	cache: std::path::PathBuf,
}

impl Game {
	fn frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.last = self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					elapsed: ONE_UPDATE,
					..PlayInput::default()
				});
			}
		}
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=weather-live").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=weather-live")
			.expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	fn play(&mut self) {
		self.frames(30);
		self.lua(START_CHUNK);
		for _ in 0..30 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
			if self.text("MainScreen.instance.charCreationMain and MainScreen.instance.charCreationMain:getIsVisible()") == "true" {
				break;
			}
		}
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		self.frames(LOADING_FRAMES);
		self.menu.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
		assert_eq!(self.menu.host().screen(), Screen::InGame);
	}

	/// The weather the game hands its window now.
	fn weather(&mut self) -> pz_render_shared::weather::LiveWeather {
		self.menu
			.game()
			.expect("a game is played")
			.live_weather()
			.expect("the climate manager has updated")
	}

	/// The sky light of an open square the picture of the game gets now, in the bytes of its channels: the climate the game hands its window, put in a plain
	/// shot the way the frame maker does.
	fn sky_light(&mut self) -> [u8; 3] {
		let climate = self.menu.game().expect("a game is played").live_climate().expect("the climate manager has updated");
		let mut shot = SceneFile::parse(r#"{"x": 1}"#, "t").unwrap().shots().remove(0);
		climate.apply_to(&mut shot);
		let light = sky_light_of(&shot, &RenderRules::FAITHFUL);
		[light.red, light.green, light.blue]
	}

	/// Runs frames until the game's clock reads `hour` (to within a fifth of an hour).
	fn until_hour(
		&mut self,
		hour: f64,
	) {
		for _ in 0..HOUR_FRAMES_LIMIT / 20 {
			self.frames(20);
			let now: f64 = self.text("getGameTime():getTimeOfDay()").parse().expect("a number");
			let apart = (now - hour + 12.0).rem_euclid(24.0) - 12.0;
			if apart.abs() < 0.2 {
				return;
			}
		}
		panic!("the clock did not reach {hour} o'clock");
	}

	/// Runs frames until `done` holds of the weather, at most `WEATHER_FRAMES`; the last weather.
	fn until(
		&mut self,
		what: &str,
		done: impl Fn(&pz_render_shared::weather::LiveWeather) -> bool,
	) -> pz_render_shared::weather::LiveWeather {
		for _ in 0..WEATHER_FRAMES / 10 {
			self.frames(10);
			let weather = self.weather();
			if done(&weather) {
				return weather;
			}
		}
		panic!("{what}: not in the window's weather after {WEATHER_FRAMES} frames: {:?}", self.weather());
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started() -> Option<Game> {
	started_with("")
}

/// A game started with `before_the_build` run as a Lua chunk once the game's Lua is up (the sandbox choice, an event listener).
fn started_with(before_the_build: &str) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-weather-live-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		last: UiFrame::default(),
		cache,
	};
	game.lua(before_the_build);
	game.play();
	Some(game)
}

#[test]
fn rain_fog_and_snow_that_the_lua_starts_are_in_the_climate_the_window_draws() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(FASTEST);
	let clear = game.weather();
	assert!(clear.channels.precipitation == 0.0 && clear.channels.fog == 0.0, "a new game starts clear: {clear:?}");

	game.lua(TRIGGER_RAIN);
	let rain = game.until("rain", |w| w.channels.precipitation > 0.2 && !w.channels.is_snow);
	eprintln!("rain: {:?}", rain.channels);
	game.lua(CLEAR_ALL);
	game.until("clear after rain", |w| w.channels.precipitation == 0.0);

	game.lua(FORCE_FOG);
	let fog = game.until("fog", |w| w.channels.fog > 0.8);
	eprintln!("fog: {:?}", fog.channels);
	game.lua(CLEAR_ALL);
	game.until("clear after fog", |w| w.channels.fog < 0.5);

	game.lua(FORCE_SNOW);
	let snow = game.until("snow", |w| w.channels.precipitation > 0.5 && w.channels.is_snow);
	eprintln!("snow: {:?}", snow.channels);
	game.lua(NORMAL);
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The full light of a clear day, and the range the dark of night on open ground lies in: the stock's 47 of 255 on the start date's night (moon 0.75, LS11),
/// a little less on the next night, whose moon is thinner (0.5; the moon lifts the floor of the night by 0.15 times its float).
const FULL_LIGHT: u8 = 255;
const NIGHT_GREY: std::ops::RangeInclusive<u8> = 35..=47;

#[test]
fn the_games_sky_light_is_the_climate_managers_own_colour_by_day_and_by_night() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(FASTEST);
	game.until_hour(12.0);
	game.frames(150);
	let noon = game.sky_light();
	game.until_hour(3.0);
	game.frames(150);
	let night = game.sky_light();
	eprintln!("noon {noon:02x?} night {night:02x?}");
	assert_eq!(noon, [FULL_LIGHT; 3], "a clear noon is lit fully");
	assert!(night[0] == night[1] && night[1] == night[2], "the night is grey: {night:02x?}");
	assert!(NIGHT_GREY.contains(&night[0]), "the dark of night: {night:02x?}");
}

/// The sandbox's endless-snow cycle (`ClimateCycle` 5) holds the ground under snow whatever the season: the picture's ground carries the forced fraction.
const ENDLESS_SNOW: &str = "Events.OnPreMapLoad.Add(function() SandboxVars.ClimateCycle = 5 end)";

#[test]
fn the_endless_snow_cycle_puts_snow_on_the_ground_of_the_picture_and_summer_does_not() {
	let Some(mut plain) = started() else {
		return;
	};
	plain.frames(400);
	let none = plain.menu.game().expect("a game").live_climate().expect("updated");
	assert_eq!(none.snow_target, None, "a summer day has bare ground");
	drop(plain);
	let Some(mut snowy) = started_with(ENDLESS_SNOW) else {
		return;
	};
	snowy.frames(400);
	let forced = snowy.menu.game().expect("a game").live_climate().expect("updated");
	assert_eq!(forced.snow_target, Some(70), "the forced ground shows 70 percent snow");
}
