//! A garage door opened by the player in a live game over the real map (spec/sim/world-interaction.md WI5 step 7): the Open Door entry of the menu on one leaf of
//! the four-leaf door of the garage at (10769, 10260 to 10263) opens every leaf, whichever leaf was asked, and the next Close Door shuts them all.

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_zombies::logic::population::options::NO_ZOMBIES_LEVEL;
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

/// The leaves of the garage door (west edge x 10769): first y and the number of leaves.
const DOOR_FIRST_Y: i32 = 10260;
const LEAVES: i32 = 4;
/// The square inside the garage, beside the door's leaves, the player stands on.
const INSIDE: (f64, f64) = (10768.5, 10261.5);
/// How many frames the walk and the action may take.
const FRAME_LIMIT: u32 = 1500;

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
const DOOR_LUA: &str = r#"
function PZR_LEAF(y)
	local objs = getCell():getGridSquare(10769, y, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
function PZR_OPEN_LEAVES()
	local open = ""
	for y = 10260, 10263 do open = open .. (PZR_LEAF(y):IsOpen() and "1" or "0") end
	return open
end
function PZR_CLOSE_CHARACTER_WINDOW()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
end
function PZR_OPEN_MENU(leaf)
	local sq = leaf:getSquare()
	local sx, sy = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, sq:getZ())
	PZR_CTX = ISContextManager.getInstance().createWorldMenu(0, leaf, { leaf }, sx, sy)
	return PZR_CTX
end
local function find(ctx, label)
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o.name == label then return o end
		if o.subOption then
			local found = find(ctx:getSubMenu(o.subOption), label)
			if found then return found end
		end
	end
end
function PZR_PICK(label)
	local o = find(PZR_CTX, label)
	if not o then return "no entry " .. label end
	o.onSelect(o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10)
	PZR_CTX:hideAndChildren()
	return "picked"
end
"#;

struct Game {
	menu: LuaMenu,
	step: u32,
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
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held: HeldDirections::default(),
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
		self.menu.host().lua().exec(chunk, "=garage-door").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=garage-door")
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

	/// Runs frames until the leaves read `wanted` (a text of 1 and 0, first y first) or the limit is reached; the leaves as they read then.
	fn frames_until_leaves(
		&mut self,
		wanted: &str,
	) -> String {
		let mut leaves = self.text("PZR_OPEN_LEAVES()");
		let mut frames = 0;
		while frames < FRAME_LIMIT && leaves != wanted {
			self.frames(10);
			frames += 10;
			leaves = self.text("PZR_OPEN_LEAVES()");
		}
		leaves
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
	let cache = std::env::temp_dir().join(format!("pz-garage-door-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let mut options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	// the sandbox option `Zombies` at none: the garage is the test's, no population walks in
	options.new_game_zombies = Some(NO_ZOMBIES_LEVEL);
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		cache,
	};
	game.play();
	Some(game)
}

/// The player inside the garage asks for the door through the leaf at `y`: the entry the menu shows for it is picked, and the leaves are read until all
/// are open; then the same through the same leaf to shut them.
fn open_and_shut_through(
	game: &mut Game,
	y: i32,
) {
	let all_shut = "0".repeat(LEAVES as usize);
	let all_open = "1".repeat(LEAVES as usize);
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({}) p:setY({})", INSIDE.0, INSIDE.1));
	game.frames(60);
	assert_eq!(game.text("PZR_OPEN_LEAVES()"), all_shut, "the door starts shut");
	game.lua(&format!("PZR_OPEN_MENU(PZR_LEAF({y}))"));
	assert_eq!(game.text("PZR_PICK('Open Door')"), "picked", "the leaf at y {y} offers Open Door");
	let opened = game.frames_until_leaves(&all_open);
	assert_eq!(opened, all_open, "every leaf opens with the leaf at y {y}");
	game.lua(&format!("PZR_OPEN_MENU(PZR_LEAF({y}))"));
	assert_eq!(
		game.text("PZR_PICK('Close Door')"),
		"picked",
		"the leaf at y {y} offers Close Door"
	);
	let shut = game.frames_until_leaves(&all_shut);
	assert_eq!(shut, all_shut, "every leaf shuts with the leaf at y {y}");
}

#[test]
fn the_open_door_entry_of_any_leaf_of_a_four_leaf_garage_door_opens_all_four_and_the_close_entry_shuts_them()
 {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10771.5) p:setY(10258.5)");
	game.frames(90);
	game.lua(DOOR_LUA);
	game.lua("PZR_CLOSE_CHARACTER_WINDOW()");
	for leaf in 0..LEAVES {
		open_and_shut_through(&mut game, DOOR_FIRST_Y + leaf);
	}
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}
