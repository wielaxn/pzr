//! The post-death flow in the live game (task DANGER-8, spec player-death PE9, PE10; player-danger P3.6): a character bitten to death in a `-debug` game
//! gets the shipped post-death panel, its texts come from the engine's death-screen calls, the buttons show 3 to 4 seconds after the kill and the respawn
//! button makes a new living character in the same world with an empty body at the death square.

use std::time::Duration;

use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_parts::Injuries;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;
use pz_zombies::logic::population::options::NO_ZOMBIES_LEVEL;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
const UPDATES_PER_SECOND: u32 = 60;
/// The update the bite lands at after the attack starts (ZC-RUN-1).
const BITE_UPDATES: u32 = 33;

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
static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

struct Game {
	menu: LuaMenu,
	step: u32,
	cache: std::path::PathBuf,
}

impl Game {
	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					elapsed: ONE_UPDATE,
					..PlayInput::default()
				});
			}
		}
	}

	/// The number a chunk returns.
	fn number(&self, chunk: &str) -> f64 {
		match self
			.menu
			.host()
			.lua()
			.eval(chunk, "=post-death-live")
			.expect("the chunk runs")
			.first()
		{
			Some(pz_lua::Value::Number(number)) => *number,
			other => panic!("a number was expected: {other:?}"),
		}
	}

	fn lua(&self, chunk: &str) {
		self.menu
			.host()
			.lua()
			.exec(chunk, "=post-death-live")
			.expect("the chunk runs");
	}

	fn play(&mut self) {
		self.frames(30);
		self.lua(START_CHUNK);
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		self.frames(LOADING_FRAMES);
		self.menu
			.host()
			.with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.menu
			.host()
			.with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu
			.host()
			.with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
		assert_eq!(self.menu.host().screen(), Screen::InGame);
	}

	fn game(&self) -> &pz_client::play::client_game::ClientGame {
		self.menu.current_game().expect("a game is played")
	}

	fn commands(&mut self, text: &str) -> bool {
		self.menu
			.current_game_mut()
			.expect("a game is played")
			.give_zombie_commands(text)
	}

	/// The text a chunk returns.
	fn text(&self, chunk: &str) -> String {
		match self
			.menu
			.host()
			.lua()
			.eval(chunk, "=post-death-live")
			.expect("the chunk runs")
			.first()
		{
			Some(value) => value.as_text().unwrap_or_else(|| format!("{value:?}")),
			None => String::new(),
		}
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started(debug: bool) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!(
		"pz-zombie-live-{}-{}",
		std::process::id(),
		NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let mut words = vec![
		"pz-client".to_owned(),
		"-nosound".to_owned(),
		format!("-cachedir={}", cache.display()),
	];
	if debug {
		words.push("-debug".to_owned());
	}
	let run = Args::try_parse_from(words)
		.expect("the command line")
		.into_run()
		.expect("the run");
	let mut options = MenuOptions::from_store(&run.options.client, Some(cache.clone()))
		.with_debug_mode(run.debug_mode);
	// the sandbox option `Zombies` at none: the field is empty but for what a test places
	options.new_game_zombies = Some(NO_ZOMBIES_LEVEL);
	let menu = LuaMenu::boot(&install, SIZE, &options)
		.expect("the menu boots")
		.with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		cache,
	};
	game.play();
	Some(game)
}

/// Makes the player die of the bites of a placed zombie and returns once its body exists.
fn bitten_to_death(game: &mut Game) {
	let player = game.game().player();
	game.menu
		.current_game_mut()
		.expect("a game is played")
		.with_runner(|runner| {
			let mut injuries = runner.world.get::<&mut Injuries>(player).expect("injuries");
			injuries.reduce_general_health(99.0);
			let mut body = runner.world.get::<&mut BodyHealth>(player).expect("a body");
			body.overall = injuries.overall_health();
		});
	assert!(game.commands("place -3 0 health=3 active speed=fast"));
	for _ in 0..(40 * UPDATES_PER_SECOND) {
		game.frames(1);
		if game.number("return getPlayer():isOnDeathDone() and 1 or 0") == 1.0 {
			return;
		}
	}
	panic!("the player did not die of the bites");
}

/// The panel's three buttons are visible when each of the three flags is set.
const BUTTONS_CHUNK: &str = "local ui = ISPostDeathUI.instance[0] \
	return (ui.buttonRespawn:getIsVisible() and 1 or 0) + (ui.buttonExit:getIsVisible() and 2 or 0) + (ui.buttonQuit:getIsVisible() and 4 or 0)";
/// The real seconds the panel waits before its buttons show: 3 to 4 in the stock (P3.6), by the whole seconds of the clock it reads.
const BUTTON_WAIT: Duration = Duration::from_millis(4300);

// ledger: sim.player.death.screen.001
// spec player-death PE9, player-danger P3.6: a character bitten to death gets the shipped post-death panel; its texts are the engine's death-screen
// texts ("You survived for ...", "You killed 0 zombies.", "Game mode: Apocalypse (DEBUG)"), the three buttons ("CONTINUE WITH NEW CHARACTER", "QUIT
// TO MENU", "QUIT TO DESKTOP") are hidden for the first seconds and visible after 3 to 4 real seconds, no listener of the death raises, and "QUIT TO MENU"
// leaves the game for the main menu.
#[test]
fn the_post_death_panel_tells_the_survived_time_and_its_buttons_show_after_three_seconds() {
	let Some(mut game) = started(true) else {
		return;
	};
	bitten_to_death(&mut game);
	game.frames(UPDATES_PER_SECOND);
	assert_eq!(
		game.number("return ISPostDeathUI.instance[0] and 1 or 0"),
		1.0,
		"the panel is made at the death"
	);
	assert_eq!(
		game.number(BUTTONS_CHUNK),
		0.0,
		"no button shows in the first seconds"
	);
	let texts = game.text(
		"local p = getPlayer() local time = getGameTime() \
		 return time:getDeathString(p) .. '|' .. time:getZombieKilledText(p) .. '|' .. time:getGameModeText() .. '|' .. time:getTimeSurvived(p)",
	);
	let words: Vec<&str> = texts.split('|').collect();
	assert!(
		words[0].starts_with("You survived for ") && words[0].ends_with('.'),
		"{texts}"
	);
	assert_eq!(words[1], "You killed 0 zombies.");
	assert_eq!(words[2], "Game mode: Apocalypse (DEBUG)");
	assert!(
		words[3].contains("minutes") && words[3].contains("seconds"),
		"{texts}"
	);
	assert_eq!(game.number("return ISPostDeathUI.instance[0].buttonRespawn.title == 'CONTINUE WITH NEW CHARACTER' and 1 or 0"), 1.0);
	assert_eq!(
		game.number(
			"return ISPostDeathUI.instance[0].buttonExit.title == 'QUIT TO MENU' and 1 or 0"
		),
		1.0
	);
	assert_eq!(
		game.number(
			"return ISPostDeathUI.instance[0].buttonQuit.title == 'QUIT TO DESKTOP' and 1 or 0"
		),
		1.0
	);
	std::thread::sleep(BUTTON_WAIT);
	game.frames(2);
	assert_eq!(
		game.number(BUTTONS_CHUNK),
		7.0,
		"all three buttons show after the wait"
	);
	let raised: Vec<String> = game.game().lua_errors().to_vec();
	assert!(raised.is_empty(), "the death raised: {raised:?}");
	game.lua("ISPostDeathUI.instance[0].buttonExit:forceClick()");
	game.frames(UPDATES_PER_SECOND);
	assert_ne!(
		game.menu.host().screen(),
		Screen::InGame,
		"quitting to the menu leaves the game"
	);
}
