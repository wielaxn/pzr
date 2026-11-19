//! The sprint key pressed right after climbing out of a window while carrying a heavy load, in the live game over the real map with the shipped climb action
//! (the owner's report of 2026-11-17: moving faster as a sprint after the landing, which stops a few updates after the start). At heavy-load level 2 the
//! character never sprints and its run is the loaded speed from the sixth update of the start (items-containers W7, animation-state AS37, player-locomotion
//! PL-G4a; the stock's rows are in `animation/tests/over_encumbered_start.rs`).

use std::time::Duration;

use pz_animation::ActionMachine;
use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);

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
struct Game {
	menu: LuaMenu,
	step: u32,
	cache: std::path::PathBuf,
}

impl Game {
	fn frames_holding(
		&mut self,
		count: u32,
		held: HeldDirections,
	) {
		self.frames_with(count, held, HeldGaitKeys::default());
	}

	/// `count` frames, each one update, with these keys held.
	fn frames_with(
		&mut self,
		count: u32,
		held: HeldDirections,
		gait: HeldGaitKeys,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held,
					gait,
					elapsed: ONE_UPDATE,
					..PlayInput::default()
				});
			}
		}
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		self.frames_holding(count, HeldDirections::default());
	}

	/// The action state the machine of the local player is in, in lower case; empty before the game runs.
	fn machine_state(&mut self) -> String {
		let Some(game) = self.menu.current_game() else {
			return String::new();
		};
		game.with_world(|world, _| {
			let mut query = world.query::<(&pz_actors::LocalPlayer, &ActionMachine)>();
			query.iter().next().map(|(_, machine)| machine.0.current.clone())
		})
		.flatten()
		.unwrap_or_default()
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=timed-actions").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=timed-actions")
			.expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	/// The menu, the creation screens, the build, the loading screen and the click that starts the game.
	fn play(&mut self) {
		self.frames(30);
		self.lua(START_CHUNK);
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
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started() -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-sprint-window-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		cache,
	};
	game.play();
	Some(game)
}


const WINDOW_LUA: &str = r#"
function PZR_WINDOW()
	local objs = getCell():getGridSquare(10725, 10266, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoWindow") then return objs:get(i) end
	end
end
function PZR_OVERLOAD(share)
	local p = getSpecificPlayer(0)
	local box = p:getInventory()
	local want = share * p:getMaxWeight()
	for _ = 1, 200 do
		if box:getCapacityWeight() >= want then break end
		box:AddItem("Base.Axe")
	end
	return box:getCapacityWeight() / p:getMaxWeight()
end
"#;

const EAST: HeldDirections = HeldDirections { up: false, down: true, left: false, right: true };
/// Heavy-load level 2: the carried weight between 1.25 and 1.5 times the limit.
const LEVEL_2_SHARE: f64 = 1.35;
/// The steady run speed at level 2 in tiles a second (the stock's 3.34 to 3.40), and the updates after the climb in which the sprint key is watched: the
/// player runs into a fence about 45 updates after the landing.
const LEVEL_2_STEADY: (f64, f64) = (3.30, 3.45);
const WATCHED_UPDATES: usize = 40;
/// The update after the climb by which the loaded speed is reached (the landing's own start lasts 13 updates).
const STEADY_BY: usize = 25;

fn place_of(game: &Game) -> (f64, f64) {
	let text = game.text("getSpecificPlayer(0):getX() .. ' ' .. getSpecificPlayer(0):getY()");
	let mut parts = text.split(' ').map(|part| part.parse::<f64>().expect("a number"));
	(parts.next().expect("x"), parts.next().expect("y"))
}

/// The updates after the shipped climb action ended with the sprint key held from its first update: the state and the speed of each.
fn sprint_after_the_climb(game: &mut Game) -> Vec<(String, f64)> {
	game.lua("local p = getSpecificPlayer(0) ISTimedActionQueue.clear(p) p:setX(10724.6) p:setY(10266.5) local w = PZR_WINDOW() if not w:IsOpen() then w:ToggleWindow(p) end w:setIsLocked(false)");
	game.frames(30);
	let share: f64 = game.text(&format!("PZR_OVERLOAD({LEVEL_2_SHARE})")).parse().expect("a number");
	assert!(share >= 1.25 && share < 1.5, "the load is {share} times the limit");
	game.frames(60);
	game.frames_holding(4, EAST);
	game.frames(20);
	game.lua("local p = getSpecificPlayer(0) ISTimedActionQueue.add(ISClimbThroughWindow:new(p, PZR_WINDOW(), 0))");
	let mut climbing = false;
	for _ in 0..600 {
		game.frames_with(1, HeldDirections::default(), HeldGaitKeys::default());
		if game.machine_state() == "climbwindow" {
			climbing = true;
		} else if climbing {
			break;
		}
	}
	assert!(climbing, "the shipped action climbed through the window");
	let sprint = HeldGaitKeys { sprint: true, ..HeldGaitKeys::default() };
	let mut last = place_of(game);
	(0..WATCHED_UPDATES)
		.map(|_| {
			game.frames_with(1, EAST, sprint);
			let now = place_of(game);
			let speed = (now.0 - last.0).hypot(now.1 - last.1) * 60.0;
			last = now;
			(game.machine_state(), speed)
		})
		.collect()
}

// ledger: sim.player.loco.speed.overencumbered.001
#[test]
fn the_sprint_key_after_climbing_out_of_a_window_at_heavy_load_level_2_never_sprints_and_never_passes_the_loaded_speed() {
	let Some(mut game) = started() else { return };
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(WINDOW_LUA);
	let updates = sprint_after_the_climb(&mut game);
	eprintln!("{updates:?}");
	assert!(updates.iter().all(|(state, _)| state != "sprint"), "the character never sprints at level 2: {updates:?}");
	for (update, (_, speed)) in updates.iter().enumerate() {
		assert!(*speed <= LEVEL_2_STEADY.1, "update {update} after the climb: {speed:.2} tiles a second is over the loaded speed {updates:?}");
	}
	let first_steady = updates
		.iter()
		.position(|(_, speed)| (LEVEL_2_STEADY.0..=LEVEL_2_STEADY.1).contains(speed))
		.expect("it reached the loaded speed");
	assert!(first_steady <= STEADY_BY, "the loaded speed came {first_steady} updates after the climb: {updates:?}");
	assert!(
		updates[first_steady..].iter().all(|(_, speed)| (LEVEL_2_STEADY.0..=LEVEL_2_STEADY.1).contains(speed)),
		"after that the speed stays the loaded speed: {updates:?}"
	);
}
