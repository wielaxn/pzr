//! The solo start from the main menu through the state machine, without a window and without a GPU (interface step U6, slice step S0.1): the new-game screens' own
//! buttons lead to the queue screen and the loading screen, a click after the intro ends loading, the game screen runs its frames, leaving the game makes the Lua
//! world again and the menu is back. The hand-over to the engine is checked on the way: the start place the shipped listener wrote is a point of the chosen
//! profession's list, the names of the world's set-up answer as the spec says, and no Lua error names them (spec/sim/live-start.md LS5, LS30, LS31, LS36).
//! Skipped with a message when the install or the API list is missing.

#[path = "common/world_slots.rs"]
mod world_slots;

use std::time::Duration;

use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ClientStart, LuaHost, RegistrationKind, Screen, ZoneKind};
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::{Play, PlayInput};
use pz_zombies::logic::population::options::NO_ZOMBIES_LEVEL;
use world_slots::{WorldSlot, WorldSlots};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro (spec/ui/boot-and-flow.md B15) and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The frame the build must have ended by: the screens take a few hundred frames, the build thirty.
const BUILD_FRAME_LIMIT: u32 = 3000;
/// The map of the default new game and its file of start places, below the install.
const SPAWN_POINTS_FILE: &str = "media/maps/Muldraugh, KY/spawnpoints.lua";

/// The screens' buttons the oracle's mod presses to reach the loading screen, and the call that starts the solo game.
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

/// The occupation screen's choice, made as the stock's probe makes it (`tests/oracle/ui/probes/S0_start_hooks.lua`): the profession is selected and each trait added
/// through the screen's own functions, so the screen's list and the description's boosts are what a player's clicks make. `PZR_CHOICE` is set to
/// `{ profession = "policeofficer", traits = { "handy", "smoker" } }` first; the choice is made once, when the occupation screen is up.
const APPLY_CHOICE: &str = r#"
local choice = PZR_CHOICE
local main = MainScreen and MainScreen.instance
local prof = main and main.charCreationProfession
if not choice or PZR_CHOICE_DONE then return end
if not (prof and prof.getIsVisible and prof:getIsVisible() and prof.listboxProf and #prof.listboxProf.items > 0) then return end
local function nameMatches(typeObj, name)
	local s = string.lower(tostring(typeObj))
	return s == name or string.sub(s, -(#name + 1)) == ":" .. name
end
if choice.profession then
	for i, it in ipairs(prof.listboxProf.items) do
		if nameMatches(it.item:getType(), choice.profession) then
			prof.listboxProf.selected = i
			prof:onSelectProf(it.item)
			break
		end
	end
end
local defs = CharacterTraitDefinition.getTraits()
for _, name in ipairs(choice.traits or {}) do
	for i = 0, defs:size() - 1 do
		if nameMatches(defs:get(i):getType(), name) then
			prof:addTrait(defs:get(i))
			prof:checkXPBoost()
			break
		end
	end
end
PZR_CHOICE_DONE = true
"#;

/// A listener of `OnNewGame` that takes the snapshot of the world and the player the checker's rows read (the fields of the stock's probe `S0_start_hooks.lua`),
/// as one JSON object in `PZR_NEW_GAME_JSON`. It is added after the shipped listeners, so it sees the items they hand out.
const NEW_GAME_SNAPSHOT: &str = r#"
local STATS = { "ANGER", "BOREDOM", "DISCOMFORT", "ENDURANCE", "FATIGUE", "FITNESS", "FOOD_SICKNESS", "HUNGER", "IDLENESS", "INTOXICATION", "MORALE",
	"NICOTINE_WITHDRAWAL", "PAIN", "PANIC", "POISON", "SANITY", "SICKNESS", "STRESS", "TEMPERATURE", "THIRST", "UNHAPPINESS", "WETNESS", "ZOMBIE_FEVER", "ZOMBIE_INFECTION" }
local function invList(c)
	local t = {}
	local items = c:getItems()
	for i = 0, items:size() - 1 do
		local it = items:get(i)
		local s = it:getFullType()
		if it:IsInventoryContainer() then s = s .. "[" .. invList(it:getInventory()) .. "]" end
		t[#t + 1] = s
	end
	return table.concat(t, ",")
end
local function quoted(text)
	return '"' .. text:gsub('[%c"\\]', function(c) return string.format("\\u%04x", c:byte()) end) .. '"'
end
local function encode(row)
	local keys = {}
	for k in pairs(row) do keys[#keys + 1] = k end
	table.sort(keys)
	local parts = {}
	for _, k in ipairs(keys) do
		local v = row[k]
		local text
		if type(v) == "number" then text = string.format("%.17g", v) elseif type(v) == "boolean" then text = tostring(v) else text = quoted(tostring(v)) end
		parts[#parts + 1] = quoted(k) .. ":" .. text
	end
	return "{" .. table.concat(parts, ",") .. "}"
end
function PZR_SNAPSHOT(tag, p)
	local row = { tag = tag }
	local function safe(name, fn)
		local ok, v = pcall(fn)
		if ok then
			if type(v) == "number" or type(v) == "boolean" then row[name] = v else row[name] = tostring(v) end
		else
			row[name] = "ERR " .. tostring(v)
		end
	end
	local w = getWorld()
	safe("lua_pos_x", function() return w:getLuaPosX() end)
	safe("lua_pos_y", function() return w:getLuaPosY() end)
	safe("lua_pos_z", function() return w:getLuaPosZ() end)
	safe("screen_w", function() return getCore():getScreenWidth() end)
	safe("screen_h", function() return getCore():getScreenHeight() end)
	local m = getCell():getChunkMap(0)
	safe("chunk_x_min_tiles", function() return m:getWorldXMinTiles() end)
	safe("chunk_x_max_tiles", function() return m:getWorldXMaxTiles() end)
	safe("chunk_y_min_tiles", function() return m:getWorldYMinTiles() end)
	safe("chunk_y_max_tiles", function() return m:getWorldYMaxTiles() end)
	safe("chunk_width_tiles", function() return m:getWidthInTiles() end)
	safe("x", function() return p:getX() end)
	safe("y", function() return p:getY() end)
	safe("z", function() return p:getZ() end)
	safe("dir", function() return p:getDir() end)
	safe("traits", function()
		local t, l = {}, p:getCharacterTraits():getKnownTraits()
		for i = 0, l:size() - 1 do t[#t + 1] = tostring(l:get(i)) end
		table.sort(t)
		return table.concat(t, ",")
	end)
	safe("perks", function()
		local t = {}
		for name, perk in pairs(Perks) do
			local ok, level = pcall(function() return p:getPerkLevel(perk) end)
			if ok and type(level) == "number" then
				local xp = p:getXp():getXP(perk)
				if level ~= 0 or xp ~= 0 then t[#t + 1] = name .. "=" .. level .. "/" .. xp end
			end
		end
		table.sort(t)
		return table.concat(t, " ")
	end)
	safe("recipes", function() return p:getKnownRecipes():size() end)
	safe("weight", function() return p:getNutrition():getWeight() end)
	safe("calories", function() return p:getNutrition():getCalories() end)
	safe("maxw", function() return p:getMaxWeight() end)
	safe("inv_weight", function() return p:getInventory():getCapacityWeight() end)
	safe("inv", function() return invList(p:getInventory()) end)
	safe("primary", function() return p:getPrimaryHandItem() end)
	safe("secondary", function() return p:getSecondaryHandItem() end)
	safe("health", function() return p:getBodyDamage():getHealth() end)
	local s = p:getStats()
	for _, n in ipairs(STATS) do safe("stat." .. n, function() return s:get(CharacterStat[n]) end) end
	return encode(row)
end
Events.OnNewGame.Add(function(p, sq) PZR_NEW_GAME_JSON = PZR_SNAPSHOT("OnNewGame", p) end)
"#;

/// The engine names of the world's set-up and of the Lua library views that the start path calls (groups G1 and G2 of spec/sim/live-start.md), as the
/// placeholders log them: each answers as the spec says, so a call that reaches a placeholder is a failure.
const NAMES_MADE_REAL: &[&str] = &[
	"getMapInfo",
	"setSpawnRegion",
	"mergeTable",
	"ResourceLocation.of",
	"SandboxOptions.copyValuesFrom",
	"SandboxOptions.randomWaterShut",
	"SandboxOptions.randomElectricityShut",
	"StringSandboxOption.getSplitCSVList",
	"WorldGenParams.getSeedString",
	"WorldGenParams.setSeedString",
	"WorldGenUtils.generateSeed",
	"WorldGenUtils.getFile",
	"WorldGenUtils.getFiles",
	"WorldGenUtils.getFilesNum",
	"IsoWorld.getMetaGrid",
	"IsoWorld.registerZone",
	"IsoWorld.registerVehiclesZone",
	"IsoWorld.registerRoomTone",
	"IsoWorld.registerMannequinZone",
	"IsoWorld.registerNavZones",
	"IsoWorld.registerWaterZone",
	"IsoWorld.registerWaterFlow",
	"IsoWorld.checkVehiclesZones",
	"IsoWorld.removeZonesForLotDirectory",
	"IsoMetaGrid.getMinX",
	"IsoMetaGrid.getMaxX",
	"IsoMetaGrid.getMinY",
	"IsoMetaGrid.getMaxY",
	"IsoMetaGrid.registerGeometryZone",
	"IsoMetaGrid.registerWorldGenZone",
	"TileOverlays.addOverlays",
	"ContainerOverlays.addOverlays",
	"BentFences.addFenceTiles",
	"BrokenFences.addBrokenTiles",
	"BrokenFences.addDebrisTiles",
	"MapObjects.OnLoadWithSprite",
	"MapObjects.OnNewWithSprite",
	"IsoSpriteManager.getSprite",
	"PropertyContainer.set",
	"PropertyContainer.unset",
	"Basements.getAPIv1",
	"BasementsV1.addAccessDefinitions",
	"BasementsV1.addBasementDefinitions",
	"BasementsV1.addSpawnLocations",
	"BasementsV1.registerBasementSpawnLocation",
	"ItemPickerJava.fillContainer",
	"KeyNamer.clear",
	"TemplateText.RegisterKey",
	"RainManager.isRaining",
	"ErosionMain.getInstance",
	"ErosionMain.getConfig",
	"GameTime.getModData",
];

/// Whether an error message is about a member: a call of a nil value (`attempted index: <member> of non-table`) or a stop inside the member's own function
/// (`in function '<member>'` of a traceback).
fn names_member(
	message: &str,
	member: &str,
) -> bool {
	message.contains(&format!("attempted index: {member} of"))
		|| message.contains(&format!("in function '{member}'"))
}

/// The member names of [`NAMES_MADE_REAL`]: an error message about one of them is an error of these groups.
fn member_names() -> Vec<&'static str> {
	NAMES_MADE_REAL.iter().map(|label| label.rsplit('.').next().unwrap_or(label)).collect()
}

/// What runs the frames of a session: the Lua host alone (the state machine fires its own events), or the menu of the client with a game behind it (the
/// world is simulated and its stages fire the update events).
enum Frames {
	Host(Box<LuaHost>),
	Menu(Box<LuaMenu>),
}

/// One built world at a time in this process: every session holds a whole game, the test of the freed memory reads the
/// resident size of the process, and several sessions at once run out of the memory cap of a test run (the run is killed with no result line).
static WORLDS: WorldSlots = WorldSlots::new(1);

struct Session {
	frames: Frames,
	/// The time of day of the game clock when the game started, before its first update.
	start_time_of_day: f64,
	step: u32,
	/// The listeners' errors of every frame so far, as `event: message`.
	event_errors: Vec<String>,
	cache: std::path::PathBuf,
	/// The profession and traits the occupation screen was given, for the checker's row of the choice.
	choice: Option<(String, Vec<String>)>,
	/// Held until the session is dropped; the last field, so the world the session holds is freed first.
	_world_slot: WorldSlot,
}

impl Session {
	fn start() -> Option<Session> {
		Session::start_sized(SIZE)
	}

	/// A session whose click on the loading screen starts a game in a world: the client's menu runs the frames, the way the window loop does.
	fn start_with_game() -> Option<Session> {
		Session::start_with(SIZE, true)
	}

	fn host(&self) -> &LuaHost {
		match &self.frames {
			Frames::Host(host) => host,
			Frames::Menu(menu) => menu.host(),
		}
	}

	/// The game the menu runs.
	fn game(&self) -> &pz_client::play::client_game::ClientGame {
		match &self.frames {
			Frames::Menu(menu) => menu.current_game().expect("a game runs"),
			Frames::Host(_) => panic!("this session has no menu"),
		}
	}

	/// One frame of the menu and the game with `held` as the keys held: what the window loop does.
	fn step_with_keys(
		&mut self,
		held: pz_camera::logic::camera::HeldDirections,
	) {
		self.step += 1;
		let now = f64::from(self.step) * FRAME_MS;
		let menu = self.menu();
		menu.frame(now, SIZE).expect("a frame runs");
		if let Some(game) = menu.game() {
			game.step(PlayInput {
				held,
				elapsed: ONE_UPDATE,
				..PlayInput::default()
			});
		}
	}

	/// The menu the session runs.
	fn menu(&mut self) -> &mut LuaMenu {
		match &mut self.frames {
			Frames::Menu(menu) => menu,
			Frames::Host(_) => panic!("this session has no menu"),
		}
	}

	fn start_sized(size: (u32, u32)) -> Option<Session> {
		Session::start_with(size, false)
	}

	fn start_with(
		size: (u32, u32),
		with_game: bool,
	) -> Option<Session> {
		Session::start_with_zombies(size, with_game, None, false)
	}

	/// A session whose new games get `zombies` as the sandbox option `Zombies` in place of the screens' value (none: the screens' own value, 4); `debug`
	/// starts the client with `-debug`.
	fn start_with_zombies(
		size: (u32, u32),
		with_game: bool,
		zombies: Option<u8>,
		debug: bool,
	) -> Option<Session> {
		let Ok(install) = oracle_install() else {
			eprintln!("skipped: no install in .local/config.toml");
			return None;
		};
		if !repo_root().join(".local/lua-api/surface.txt").is_file() {
			eprintln!("skipped: no .local/lua-api/surface.txt");
			return None;
		}
		let world_slot = WORLDS.take();
		let cache =
			std::env::temp_dir().join(format!("pz-solo-flow-{}-{}", std::process::id(), unique()));
		let _ = std::fs::remove_dir_all(&cache);
		std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
		let mut start = ClientStart::default();
		start.resolution.new_width = size.0;
		start.resolution.new_height = size.1;
		start.cache_dir = Some(cache.clone());
		let frames = if with_game {
			let run = client_run(&cache, debug);
			let mut options = MenuOptions::from_store(&run.options.client, Some(cache.clone()))
				.with_debug_mode(run.debug_mode);
			options.new_game_zombies = zombies;
			let menu =
				LuaMenu::boot(&install, size, &options).expect("the menu boots").with_game(run);
			Frames::Menu(Box::new(menu))
		} else {
			Frames::Host(Box::new(
				LuaHost::boot_client(&install, None, &start).expect("the client boots"),
			))
		};
		Some(Session {
			frames,
			start_time_of_day: 0.0,
			step: 0,
			event_errors: Vec::new(),
			cache,
			choice: None,
			_world_slot: world_slot,
		})
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			match &mut self.frames {
				Frames::Host(host) => {
					let report = host.run_frame(now).expect("a frame runs");
					for error in &report.event_errors {
						self.event_errors.push(format!("{}: {}", error.event, error.message));
					}
					if let Some(kind) = report.reset {
						host.reset_lua(kind).expect("the Lua world is made again");
					}
				}
				Frames::Menu(menu) => {
					menu.frame(now, SIZE).expect("a frame runs");
					if let Some(game) = menu.game() {
						game.step(PlayInput {
							elapsed: ONE_UPDATE,
							..PlayInput::default()
						});
					}
				}
			}
		}
	}

	/// The errors of the listeners so far, as `event: message`: those of the frames and, in a game, those of the game's own stages.
	fn all_event_errors(&self) -> Vec<String> {
		match &self.frames {
			Frames::Host(_) => self.event_errors.clone(),
			Frames::Menu(menu) => {
				let game = menu.current_game().map(|game| game.lua_errors().to_vec());
				menu.event_errors().iter().cloned().chain(game.unwrap_or_default()).collect()
			}
		}
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.host().lua().exec(chunk, "=solo-flow").expect("the chunk runs");
	}

	fn click(&mut self) {
		self.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
	}

	/// Plays the creation screens to the loading screen: the occupation named is chosen for the survivor before the world is built.
	fn press_through_the_screens(
		&mut self,
		profession_constant: Option<&str>,
	) {
		self.frames(30);
		assert_eq!(self.host().screen(), Screen::MainMenu);
		self.lua(START_CHUNK);
		self.lua(NEW_GAME_SNAPSHOT);
		if let Some(constant) = profession_constant {
			self.lua(&choose_profession_before_the_build(constant));
		}
		self.press_the_screens();
	}

	/// Plays the creation screens with the occupation screen's choice made through its own functions: the profession (its name in lower case, `policeofficer`)
	/// and the traits (`handy`, `smoker`).
	fn press_through_the_screens_choosing(
		&mut self,
		profession: &str,
		traits: &[&str],
	) {
		self.frames(30);
		assert_eq!(self.host().screen(), Screen::MainMenu);
		self.lua(START_CHUNK);
		self.lua(NEW_GAME_SNAPSHOT);
		let names: Vec<String> = traits.iter().map(|name| format!("'{name}'")).collect();
		self.lua(&format!(
			"PZR_CHOICE = {{ profession = '{profession}', traits = {{ {} }} }}",
			names.join(", ")
		));
		self.choice =
			Some((profession.to_owned(), traits.iter().map(|t| (*t).to_owned()).collect()));
		self.press_the_screens();
	}

	/// Presses the Next buttons from the screen the game was started on to the loading screen.
	fn press_the_screens(&mut self) {
		for _ in 0..10 {
			self.frames(20);
			self.lua(APPLY_CHOICE);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		assert_eq!(self.host().screen(), Screen::GameLoading);
	}

	/// Runs the loading screen until the last step of the build has fired, and answers how long that took in wall time.
	fn wait_for_the_build(&mut self) -> std::time::Duration {
		let begun = std::time::Instant::now();
		while !self.host().fired_events().iter().any(|name| name == "OnSave") {
			assert!(self.step < BUILD_FRAME_LIMIT, "the build did not end");
			self.frames(1);
		}
		begun.elapsed()
	}

	/// Runs the loading screen's intro and the click that ends it.
	fn finish_loading(&mut self) {
		self.frames(LOADING_FRAMES);
		self.click();
		assert_eq!(self.host().screen(), Screen::InGame);
	}

	fn log_errors(&self) -> Vec<String> {
		self.host().log_lines().into_iter().filter(|line| line.starts_with("ERROR")).collect()
	}
}

impl Drop for Session {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

/// The run of a client started with a scratch cache folder (and `-debug` when `debug`): the options of that folder, the install of this machine.
fn client_run(
	cache: &std::path::Path,
	debug: bool,
) -> pz_client::args::ClientRun {
	let mut words = vec!["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	if debug {
		words.push("-debug".to_owned());
	}
	Args::try_parse_from(words).expect("the command line").into_run().expect("the run")
}

/// A number that differs between the sessions of one process, for the scratch folders.
fn unique() -> u64 {
	use std::sync::atomic::{AtomicU64, Ordering};
	static NEXT: AtomicU64 = AtomicU64::new(0);
	NEXT.fetch_add(1, Ordering::Relaxed)
}

/// A chunk that gives the survivor an occupation when the build begins (the shipped listener of the world's set-up reads it then).
fn choose_profession_before_the_build(constant: &str) -> String {
	format!(
		"Events.OnPreMapLoad.Add(function() MainScreen.instance.desc:setCharacterProfession(CharacterProfession.{constant}) end)"
	)
}

/// Whether the start place the Lua wrote is a point of the list the install's start places give the occupation (`key`, the occupation's lower-case name),
/// the unemployed list when the install has none under that name.
fn start_place_is_listed(
	session: &Session,
	key: &str,
) -> bool {
	let install = oracle_install().expect("the install");
	let places =
		std::fs::read_to_string(install.join(SPAWN_POINTS_FILE)).expect("the start places");
	let chunk = format!(
		r#"{places}
local lists = SpawnPoints()
local list = lists["{key}"] or lists.unemployed
local world = getWorld()
local x, y, z = world:getLuaPosX(), world:getLuaPosY(), world:getLuaPosZ()
for _, point in ipairs(list) do
	local px, py = point.posX, point.posY
	if point.worldX then px, py = point.worldX * 300 + px, point.worldY * 300 + py end
	if px == x and py == y and (point.posZ or 0) == z then return true end
end
return false"#
	);
	let answer = session.host().lua().eval(&chunk, "=start-place").expect("the check runs");
	answer[0].as_bool().expect("a boolean")
}

#[test]
fn a_solo_start_goes_through_loading_into_the_game_and_back_to_the_menu() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.press_through_the_screens(None);
	assert!(
		!session.host().lua().eval("return isIngameState()", "=check").unwrap()[0]
			.as_bool()
			.unwrap()
	);
	session.finish_loading();
	let latest =
		std::fs::read_to_string(session.cache.join("latestSave.ini")).expect("latestSave.ini");
	let lines: Vec<&str> = latest.lines().collect();
	assert_eq!(lines.len(), 2);
	assert_eq!(lines[1], "Apocalypse");
	assert!(session.cache.join("Saves/Apocalypse").join(lines[0]).is_dir());
	session.frames(30);
	session.lua("getCore():exitToMenu()");
	session.frames(5);
	assert_eq!(session.host().screen(), Screen::MainMenu);
	let fired = session.host().fired_events();
	assert_eq!(fired.first().map(String::as_str), Some("OnGameBoot"));
	assert!(fired.iter().any(|name| name == "OnMainMenuEnter"));
}

/// Frames of the loading screen after the build has ended, then a click: far short of the intro's 33 seconds.
const FRAMES_AFTER_THE_BUILD: u32 = 5;

/// The screen a click lands on a few frames after the world is built, with the switch `skip-new-game-intro-wait` set as given.
fn screen_after_the_build_and_a_click(skip_the_wait: bool) -> Option<Screen> {
	let mut session = Session::start()?;
	session.host().client().skip_new_game_intro_wait.set(skip_the_wait);
	session.press_through_the_screens(None);
	session.wait_for_the_build();
	session.frames(FRAMES_AFTER_THE_BUILD);
	session.click();
	Some(session.host().screen())
}

#[test]
fn with_the_intro_wait_skipped_a_click_just_after_the_build_enters_the_game() {
	if let Some(screen) = screen_after_the_build_and_a_click(true) {
		assert_eq!(screen, Screen::InGame);
	}
}

#[test]
fn without_the_skip_the_same_click_leaves_the_new_games_loading_screen_up() {
	if let Some(screen) = screen_after_the_build_and_a_click(false) {
		assert_eq!(screen, Screen::GameLoading);
	}
}

/// The tutorial's start (the main menu's own call): no loading screen, no game, no save; one line says why and the menu is made again.
const START_TUTORIAL: &str = "MainScreen.instance:startTutorial()";
const TUTORIAL_LINE: &str = "the tutorial is not built yet: back to the main menu";
const TUTORIAL_FRAME_LIMIT: u32 = 40;

fn is_tutorial(session: &Session) -> bool {
	session.host().lua().eval("return getCore():isTutorial()", "=check").unwrap()[0]
		.as_bool()
		.unwrap()
}

#[test]
fn a_tutorial_start_builds_no_world_says_so_and_returns_to_the_menu() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.frames(30);
	assert_eq!(session.host().screen(), Screen::MainMenu);
	assert!(!is_tutorial(&session));
	session.lua(START_TUTORIAL);
	assert!(is_tutorial(&session), "the screens set the tutorial's game mode");
	let mut asked_for_reset = false;
	for _ in 0..TUTORIAL_FRAME_LIMIT {
		session.step += 1;
		let now = f64::from(session.step) * FRAME_MS;
		let Frames::Host(host) = &mut session.frames else {
			unreachable!("this session runs the host alone");
		};
		let report = host.run_frame(now).expect("a frame runs");
		assert!(
			matches!(report.screen, Screen::MainMenu),
			"a tutorial start left the menu for {:?}",
			report.screen
		);
		if report.reset.is_some() {
			assert!(host.log_lines().iter().any(|line| line == TUTORIAL_LINE));
			asked_for_reset = true;
			break;
		}
	}
	assert!(asked_for_reset, "a tutorial start did not return to the menu");
}

fn walk(folder: &std::path::Path) -> Vec<String> {
	let Ok(entries) = std::fs::read_dir(folder) else {
		return Vec::new();
	};
	entries
		.flatten()
		.flat_map(|entry| {
			let path = entry.path();
			let mut found = vec![path.display().to_string()];
			found.extend(walk(&path));
			found
		})
		.collect()
}

#[test]
fn a_tutorial_start_in_the_client_enters_no_game_and_saves_nothing() {
	let Some(mut session) = Session::start_with_game() else {
		return;
	};
	session.frames(30);
	session.lua(START_TUTORIAL);
	session.frames(TUTORIAL_FRAME_LIMIT);
	assert_eq!(session.host().screen(), Screen::MainMenu);
	assert!(session.menu().current_game().is_none());
	assert!(!is_tutorial(&session), "the menu made again is not the tutorial");
	assert!(!session.cache.join("latestSave.ini").exists());
	// the Lua's own call makes the world's folder; nothing is saved into it
	let saved: Vec<_> = walk(&session.cache.join("Saves")).into_iter().filter(|path| std::path::Path::new(path).is_file()).collect();
	assert!(saved.is_empty(), "a tutorial start saved files: {saved:?}");
	session.press_through_the_screens(None);
	session.finish_loading();
	assert!(session.menu().current_game().is_some(), "a new game after the tutorial start is unchanged");
}

#[test]
fn the_start_place_the_lua_wrote_is_a_point_of_the_occupations_list() {
	// the unemployed default, an occupation with a list of its own in the install (police officers: houses and the station) and one whose lower-case name the
	// list does not have (fitness instructors fall to the unemployed list)
	let cases = [
		(None, "unemployed"),
		(Some("POLICE_OFFICER"), "policeofficer"),
		(Some("FITNESS_INSTRUCTOR"), "fitnessinstructor"),
	];
	for (constant, key) in cases {
		let Some(mut session) = Session::start() else {
			return;
		};
		session.press_through_the_screens(constant);
		session.finish_loading();
		assert!(
			start_place_is_listed(&session, key),
			"the start place of {key} is not in its list"
		);
		let place = session.host().lua().eval("return getWorld():getLuaPosX()", "=x").unwrap();
		assert!(place[0].as_number().unwrap() > 0.0, "{key}: no start place was written");
	}
}

#[test]
fn the_names_of_the_worlds_set_up_answer_and_no_lua_error_names_them() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.press_through_the_screens(None);
	session.finish_loading();
	session.frames(60);
	let placeholders = session.host().client().not_yet.calls();
	let reached: Vec<&&str> =
		NAMES_MADE_REAL.iter().filter(|label| placeholders.contains_key(**label)).collect();
	assert!(reached.is_empty(), "these names still answer as placeholders: {reached:?}");
	let members = member_names();
	let mut all_errors = session.all_event_errors();
	all_errors.extend(session.log_errors());
	let errors: Vec<&String> = all_errors
		.iter()
		.filter(|text| members.iter().any(|member| names_member(text, member)))
		.collect();
	assert!(errors.is_empty(), "Lua errors name the set-up's names: {errors:?}");
}

#[test]
fn the_zones_the_maps_lua_registers_are_stored() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.press_through_the_screens(None);
	session.finish_loading();
	let client = session.host().client();
	let zones = client.zones.borrow();
	// the stock's census counts 201.7 vehicle zones, 128.3 room tones and 43.3 plain zones in its sample of a start; our host counts every call, and the
	// sample is one call in 60 (vehicle zones 12,099 / 201.7 = 60.0, room tones 7,701 / 128.3 = 60.0 in the run that set these bounds)
	assert!(
		zones.count(ZoneKind::Vehicles) > 10_000,
		"vehicle zones: {}",
		zones.count(ZoneKind::Vehicles)
	);
	assert!(
		zones.count(ZoneKind::RoomTone) > 6_000,
		"room tones: {}",
		zones.count(ZoneKind::RoomTone)
	);
	// the shipped loader registers a plain zone too when a vehicle zone's registration answers nil, so a registration that answers its zone leaves few
	assert!(
		zones.count(ZoneKind::Plain) > 0
			&& zones.count(ZoneKind::Plain) * 10 < zones.count(ZoneKind::Vehicles)
	);
	assert!(zones.count(ZoneKind::Mannequin) > 0);
	assert!(zones.count(ZoneKind::Geometry) > 0 && zones.count(ZoneKind::WorldGen) > 0);
	assert!(!zones.water_zones().is_empty() && !zones.water_flows().is_empty());
	let registry = client.map_data.borrow();
	for kind in [
		RegistrationKind::TileOverlays,
		RegistrationKind::ContainerOverlays,
		RegistrationKind::BentFences,
		RegistrationKind::BrokenFenceTiles,
		RegistrationKind::DebrisTiles,
		RegistrationKind::SpriteLoadHandler,
		RegistrationKind::SpriteNewHandler,
		RegistrationKind::BasementDefinitions,
		RegistrationKind::BasementSpawnLocation,
		RegistrationKind::TemplateKey,
	] {
		assert!(registry.count(kind) > 0, "nothing was registered as {kind:?}");
	}
}

/// The events of the start in the order of spec/sim/live-start.md LS12, the ones this build fires and the stock's own (the events of the character and the world's content wait for the
/// steps that make them; the weather period events are the forecast's, made while the map loads).
const START_EVENT_ORDER: [&str; 24] = [
	"OnSpawnRegionsLoaded",
	"OnPreMapLoad",
	"OnClimateManagerInit",
	"OnPreDistributionMerge",
	"OnDistributionMerge",
	"OnPostDistributionMerge",
	"OnInitWorld",
	"OnLoadedTileDefinitions",
	"OnTemplateTextInit",
	"OnInitRecordedMedia",
	"OnLoadRadioScripts",
	"OnInitGlobalModData",
	"OnInitSeasons",
	"OnWeatherPeriodStop",
	"OnWeatherPeriodStart",
	"OnLoadMapZones",
	"OnLoadedMapZones",
	"OnPostMapLoad",
	"OnNewGame",
	"OnGameTimeLoaded",
	"OnSGlobalObjectSystemInit",
	"OnCGlobalObjectSystemInit",
	"OnSave",
	"OnCreateUI",
];

/// The names of the events in the order they first fired.
fn first_firings(fired: &[String]) -> Vec<&str> {
	let mut seen: Vec<&str> = Vec::new();
	for name in fired {
		if !seen.contains(&name.as_str()) {
			seen.push(name);
		}
	}
	seen
}

/// A listener that keeps what `OnPostMapLoad` was given, and one that notes the window the cell holds then.
const KEEP_POST_MAP_LOAD: &str = r#"
Events.OnPostMapLoad.Add(function(cell, chunkX, chunkY)
	local map = cell and cell:getChunkMap(0)
	PZR_POST_MAP_LOAD = {
		cell = cell ~= nil, x = chunkX, y = chunkY,
		x_min = map and map:getWorldXMinTiles(), x_max = map and map:getWorldXMaxTiles(),
		y_min = map and map:getWorldYMinTiles(), y_max = map and map:getWorldYMaxTiles(),
		width = map and map:getWidthInTiles(),
	}
end)
"#;

/// The numbers the listener kept, by field.
fn post_map_load(session: &Session) -> std::collections::HashMap<String, f64> {
	let kept = session
		.host()
		.lua()
		.eval(
			"local t = PZR_POST_MAP_LOAD if not t then return nil end local out = {} for k, v in pairs(t) do out[#out + 1] = k .. '=' .. tostring(v) end return table.concat(out, ';')",
			"=post-map-load",
		)
		.expect("the listener's numbers");
	let text = kept[0].as_text().expect("OnPostMapLoad fired and was kept");
	text.split(';')
		.filter_map(|pair| pair.split_once('='))
		.map(|(name, value)| {
			let number = match value {
				"true" => 1.0,
				other => other.parse().unwrap_or(f64::NAN),
			};
			(name.to_owned(), number)
		})
		.collect()
}

/// The chunks the build made in the world it kept: how many, and the window's width.
fn chunks_made(session: &Session) -> (usize, i32) {
	let kept = session.host().client().started_world.borrow();
	let world = kept.as_ref().expect("the build kept the world it made");
	(world.chunks.len(), world.window.width())
}

/// The row of the world and the player at the new-game event: what the listener of [`NEW_GAME_SNAPSHOT`] took.
fn new_game_row(session: &Session) -> String {
	let taken =
		session.host().lua().eval("return PZR_NEW_GAME_JSON", "=rows").expect("the rows read")[0]
			.as_text();
	let snapshot: serde_json::Value =
		serde_json::from_str(&taken.expect("OnNewGame fired and its snapshot was taken"))
			.expect("the snapshot is JSON");
	serde_json::json!({"kind": "probe", "tag": "s0_snap", "d": snapshot}).to_string()
}

/// The row of the player some updates into the game (`settled_2` of the checker), when the game took the snapshot of it.
fn settled_row(session: &Session) -> Option<String> {
	let taken = session.host().lua().eval("return PZR_SETTLED_JSON", "=rows").ok()?;
	let snapshot: serde_json::Value =
		serde_json::from_str(taken.first()?.as_text()?.as_str()).ok()?;
	Some(serde_json::json!({"kind": "probe", "tag": "s0_snap", "d": snapshot}).to_string())
}

/// The lines `check_s0_start.py --ours` reads, when `PZR_S0_ROWS_DIR` names a folder: the events in the order they fired, and the world after the build.
/// How the clock ran in a live game, for the rows T1 and T2 of the checker: the time of day the game began at, the hours it advanced and over how many updates.
struct ClockRun {
	start_time_of_day: f64,
	hours: f64,
	updates: u32,
}

fn write_checker_rows(
	session: &Session,
	name: &str,
	build_seconds: f64,
	clock: Option<ClockRun>,
) {
	let Ok(folder) = std::env::var("PZR_S0_ROWS_DIR") else {
		return;
	};
	let mut lines: Vec<String> = first_firings(&session.host().fired_events())
		.iter()
		.enumerate()
		.map(|(at, event)| {
			serde_json::json!({"kind": "probe", "tag": "s0_event", "d": {"name": event, "ms": at}})
				.to_string()
		})
		.collect();
	lines.push(new_game_row(session));
	lines.extend(settled_row(session));
	lines.extend(zombie_row(session));
	if let Some((profession, traits)) = &session.choice {
		lines.push(
			serde_json::json!({"kind": "probe", "tag": "s0_choice", "d": {
				"profession": profession, "traits": traits.join(","),
			}})
			.to_string(),
		);
	}
	lines.push(
		serde_json::json!({"kind": "probe", "tag": "s0_build", "d": {"seconds": build_seconds}})
			.to_string(),
	);
	if let Some(clock) = clock {
		lines.extend(clock_rows(session, &clock));
	}
	let folder = std::path::Path::new(&folder).join(name);
	std::fs::create_dir_all(&folder).expect("the rows folder");
	std::fs::write(folder.join("mod_output.jsonl"), lines.join("\n") + "\n").expect("the rows");
}

/// The rows of the clock of a live game: the start values (T1) and the rate over the updates run (T2).
fn clock_rows(
	session: &Session,
	clock: &ClockRun,
) -> Vec<String> {
	let option = |name: &str| {
		session.number(&format!("return getSandboxOptions():getOptionByName('{name}'):getValue()"))
	};
	let time = |call: &str| session.number(&format!("return getGameTime():{call}()"));
	let snapshot = serde_json::json!({
		"tag": "live_clock", "year": time("getYear"), "month": time("getMonth"), "day": time("getDay"),
		"time_of_day": clock.start_time_of_day, "minutes_per_day": time("getMinutesPerDay"),
		"opt.StartYear": option("StartYear"), "opt.StartMonth": option("StartMonth"),
		"opt.StartDay": option("StartDay"), "opt.StartTime": option("StartTime"),
	});
	vec![
		serde_json::json!({"kind": "probe", "tag": "s0_snap", "d": snapshot}).to_string(),
		serde_json::json!({"kind": "probe", "tag": "s0_clock", "d": {
			"frames": clock.updates, "world_age_hours_delta": clock.hours, "frames_per_second": 60.0,
		}})
		.to_string(),
	]
}

#[test]
fn the_build_fires_the_start_events_in_the_stocks_order_with_the_stocks_arguments() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.lua(KEEP_POST_MAP_LOAD);
	session.press_through_the_screens(None);
	let build_seconds = session.wait_for_the_build().as_secs_f64();
	session.finish_loading();
	write_checker_rows(&session, "1280x720", build_seconds, None);
	let fired = session.host().fired_events();
	let seen = first_firings(&fired);
	let wanted: Vec<&str> =
		START_EVENT_ORDER.iter().copied().filter(|name| seen.contains(name)).collect();
	assert_eq!(wanted.len(), START_EVENT_ORDER.len(), "events missing from the start: {seen:?}");
	let in_fired_order: Vec<&str> =
		seen.iter().copied().filter(|name| START_EVENT_ORDER.contains(name)).collect();
	assert_eq!(in_fired_order, wanted, "the events first fired in this order");
	let regions = fired.iter().filter(|name| *name == "OnSpawnRegionsLoaded").count();
	assert_eq!(regions, 2, "OnSpawnRegionsLoaded fires with the screens and again in the build");
	let kept = post_map_load(&session);
	let place = session.host().client().setup.borrow().position;
	assert_eq!(kept["cell"], 1.0, "OnPostMapLoad gets the cell");
	assert_eq!(kept["x"], (place[0] / 8.0).floor() as f64);
	assert_eq!(kept["y"], (place[1] / 8.0).floor() as f64);
}

#[test]
fn the_chunk_window_is_thirteen_by_thirteen_at_1280_by_720() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.lua(KEEP_POST_MAP_LOAD);
	session.press_through_the_screens(None);
	session.finish_loading();
	assert_eq!(chunks_made(&session), (169, 13));
	let kept = post_map_load(&session);
	let (cx, cy) = (kept["x"] as i32, kept["y"] as i32);
	assert_eq!(kept["x_min"], f64::from(8 * (cx - 6)));
	assert_eq!(kept["x_max"], f64::from(8 * (cx - 6) + 104));
	assert_eq!(kept["y_min"], f64::from(8 * (cy - 6)));
	assert_eq!(kept["y_max"], f64::from(8 * (cy - 6) + 104));
	assert_eq!(kept["width"], 104.0);
}

#[test]
fn the_chunk_window_is_nineteen_by_nineteen_at_1920_by_1080() {
	let Some(mut session) = Session::start_sized((1920, 1080)) else {
		return;
	};
	session.press_through_the_screens(None);
	let build_seconds = session.wait_for_the_build().as_secs_f64();
	session.finish_loading();
	write_checker_rows(&session, "1920x1080", build_seconds, None);
	assert_eq!(chunks_made(&session), (361, 19));
}

#[test]
fn the_build_keeps_the_world_the_start_place_and_the_clock_for_the_steps_after_it() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.press_through_the_screens(None);
	session.finish_loading();
	let started = session.host().take_started_world().expect("the world the build made");
	assert!(session.host().take_started_world().is_none(), "the world is handed over once");
	let from_lua = session
		.host()
		.lua()
		.eval(
			"return getWorld():getLuaPosX(), getWorld():getLuaPosY(), getWorld():getLuaPosZ()",
			"=place",
		)
		.unwrap();
	assert_eq!(f64::from(started.place.x), from_lua[0].as_number().unwrap());
	assert_eq!(f64::from(started.place.y), from_lua[1].as_number().unwrap());
	assert_eq!(f64::from(started.place.z), from_lua[2].as_number().unwrap());
	assert_eq!(started.window.centre(), started.place.chunk());
	let date = started.clock.date();
	assert_eq!((date.year, date.month, date.day), (1993, 6, 8), "9 July 1993");
	assert_eq!(started.clock.hour_of_day(), 9.0);
	assert_eq!(started.clock.minutes_per_day(), 90.0);
	use pz_world::WorldView;
	let square = pz_world::SquarePos::new(started.place.x, started.place.y, 0);
	assert!(started.map.chunk(square.chunk()).is_some(), "the start's chunk is made");
	let objects = started.map.square(square).map_or(0, |square| square.objects().count());
	assert!(
		objects > 0,
		"the start square has the objects of the maps (the default map setting is resolved to the install's folders)"
	);
	let folders = &started.map.setup().map_setting;
	assert!(folders.ends_with("Muldraugh, KY"), "{folders}");
}

#[test]
fn the_sandbox_values_the_screens_chose_are_the_options_when_the_build_has_run() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.lua("Events.OnPreMapLoad.Add(function() SandboxVars.StartMonth = 3 SandboxVars.StartTime = 3 SandboxVars.ZombieLore.PlayerSpawnZombieRemoval = 2 end)");
	session.press_through_the_screens(None);
	session.finish_loading();
	let answer = session
		.host()
		.lua()
		.eval(
			"local o = getSandboxOptions() return o:getOptionByName('StartMonth'):getValue(), o:getOptionByName('StartTime'):getValue(), o:getOptionByName('ZombieLore.PlayerSpawnZombieRemoval'):getValue()",
			"=sandbox",
		)
		.unwrap();
	let numbers: Vec<f64> = answer.iter().map(|value| value.as_number().unwrap()).collect();
	assert_eq!(numbers, vec![3.0, 3.0, 2.0]);
	let started = session.host().take_started_world().unwrap();
	assert_eq!(started.clock.date().month, 2, "the clock starts in March");
	assert_eq!(started.clock.hour_of_day(), 12.0, "StartTime 3 is noon");
}

#[test]
fn the_sprites_the_lua_looks_up_have_the_tile_definitions_properties() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.press_through_the_screens(None);
	session.finish_loading();
	let table = pz_world::read_tile_table(&oracle_install().expect("the install")).unwrap();
	let (name, sprite) = table
		.sprites
		.iter()
		.filter(|(_, sprite)| !sprite.properties.is_empty())
		.min_by_key(|(name, _)| name.to_string())
		.expect("a sprite with a stored property");
	let key = sprite.properties.keys().next().expect("a key");
	let chunk = format!(
		"local sprite = IsoSpriteManager.instance:getSprite('{name}') local missing = IsoSpriteManager.instance:getSprite('zz_nowhere_0') return sprite:getProperties():has('{key}'), missing:getProperties():has('{key}')"
	);
	let answer = session.host().lua().eval(&chunk, "=sprites").expect("the lookup runs");
	assert_eq!(
		answer[0].as_bool(),
		Some(true),
		"{name} has the property {key} of its tile definition"
	);
	assert_eq!(answer[1].as_bool(), Some(false), "a name no file defines has none");
}

// ----- the live game behind the loading screen (slice S0.4, spec/sim/live-start.md LS21 to LS25, LS37) -----

/// Counts the events of an update and keeps the order of the first ones.
const WATCH_EVENTS: &str = r#"
TICKS, PLAYER_UPDATES, EVEN_PAUSED, ORDER = 0, 0, 0, {}
Events.OnTick.Add(function(n) TICKS = TICKS + 1 ORDER[#ORDER + 1] = "OnTick" end)
Events.OnPlayerUpdate.Add(function(p) PLAYER_UPDATES = PLAYER_UPDATES + 1 ORDER[#ORDER + 1] = "OnPlayerUpdate" end)
Events.OnTickEvenPaused.Add(function(n) EVEN_PAUSED = EVEN_PAUSED + 1 ORDER[#ORDER + 1] = "OnTickEvenPaused" end)
Events.EveryOneMinute.Add(function() ORDER[#ORDER + 1] = "EveryOneMinute" end)
Events.EveryTenMinutes.Add(function() ORDER[#ORDER + 1] = "EveryTenMinutes" end)
"#;
/// What the live game's update events still fail on, each a name of a later step (the report of S0.4 lists them with their owners): the timed action queue
/// (S2) and the global object systems whose set-up fails (S3: `SCampfireSystem`, `SFarmingSystem`, `STrapSystem`, `SRainBarrelSystem` have no instance).
const LATER_STEPS_ERRORS: &[&str] = &[
	"attempted index: isEmpty of non-table",
	"attempted index: nearCamp of non-table",
	"attempted index: EveryTenMinutes of non-table",
	"attempted index: system of non-table",
	"attempted index: checkRain of non-table",
	"attempted index: lowerFuelAmount of non-table",
];

/// The errors of the game's update events that no later step owns.
fn errors_nobody_owns(errors: &[String]) -> Vec<&String> {
	errors
		.iter()
		.filter(|error| {
			let from_the_update = error.starts_with("OnTick")
				|| error.starts_with("OnPlayerUpdate")
				|| error.starts_with("Every");
			from_the_update && !LATER_STEPS_ERRORS.iter().any(|known| error.contains(known))
		})
		.collect()
}

/// How far the keys must walk the player in the room it starts in, in squares: the room is a few squares wide.
const MIN_WALK: f64 = 1.0;
/// The clock the Lua reads, as hours since the world began.
const WORLD_AGE: &str = "return getGameTime():getWorldAgeHours()";
/// What the speed control calls do.
const SPEED_CONTROLS: &str = "UIManager.getSpeedControls()";
/// The hours a game clock advances in one update at the default day length (90 minutes) and the multiplier 0.8 of 60 updates a second (LS23).
const HOURS_PER_UPDATE: f64 = 1.0 / 90.0 / 60.0 * 0.8 / 2.0;
/// The tolerance of the clock's rate (LS23, the checker's row T2).
const RATE_TOLERANCE: f64 = 0.02;

impl Session {
	fn number(
		&self,
		chunk: &str,
	) -> f64 {
		self.host().lua().eval(chunk, "=number").expect("the chunk runs")[0]
			.as_number()
			.expect("a number")
	}

	fn text(
		&self,
		chunk: &str,
	) -> String {
		self.host().lua().eval(chunk, "=text").expect("the chunk runs")[0]
			.as_text()
			.unwrap_or_default()
	}

	/// Plays the screens, the build and the loading screen's click, and counts the events of the game from its first update.
	fn start_the_game() -> Option<Session> {
		let mut session = Session::start_with_game()?;
		session.press_through_the_screens(None);
		session.frames(LOADING_FRAMES);
		session.lua(WATCH_EVENTS);
		session.start_time_of_day = session.number("return getGameTime():getTimeOfDay()");
		session.click();
		assert_eq!(session.host().screen(), Screen::InGame);
		Some(session)
	}

	fn game_ticks(&self) -> f64 {
		self.number("return TICKS")
	}

	fn world_age(&self) -> f64 {
		self.number(WORLD_AGE)
	}
}

/// Runs `frames` updates and answers how many hours the clock advanced in them.
fn hours_over(
	session: &mut Session,
	frames: u32,
) -> f64 {
	let before = session.world_age();
	session.frames(frames);
	session.world_age() - before
}

#[test]
fn the_click_that_ends_the_loading_screen_starts_a_game_with_a_player_in_its_world() {
	let Some(session) = Session::start_with_game() else {
		return;
	};
	let mut session = session;
	session.press_through_the_screens(None);
	assert_eq!(
		session.text("return tostring(getSpecificPlayer(0))"),
		"nil",
		"no player before the game"
	);
	session.frames(LOADING_FRAMES);
	session.click();
	session.frames(2);
	assert!(session.menu().current_game().is_some(), "the click enters the game with a world");
	assert_eq!(session.number("return getSpecificPlayer(0):getIndex()"), 0.0);
	assert_eq!(session.text("return tostring(getSpecificPlayer(0):isLocalPlayer())"), "true");
	let place = session.host().client().setup.borrow().position;
	let (x, y) = (
		session.number("return getSpecificPlayer(0):getX()"),
		session.number("return getSpecificPlayer(0):getY()"),
	);
	assert!(
		(x - (f64::from(place[0]) + 0.5)).abs() < 0.2,
		"the player stands at the centre of the start square: {x}"
	);
	assert!((y - (f64::from(place[1]) + 0.5)).abs() < 0.2, "{y}");
	let errors = session.all_event_errors();
	assert!(
		!errors.iter().any(|error| error.contains("getIndex")),
		"the update events find the player (OnTick no longer stops on `getIndex` of nil)"
	);
	assert!(errors_nobody_owns(&errors).is_empty(), "{:?}", errors_nobody_owns(&errors));
}

#[test]
fn a_game_of_600_updates_runs_the_clock_at_the_stocks_rate_and_fires_the_events_in_the_stocks_order()
 {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	assert_eq!(
		session.text("return table.concat(ORDER, ' ', 1, 5)"),
		"OnTickEvenPaused EveryTenMinutes EveryOneMinute OnPlayerUpdate OnTick",
		"the first update: the pause-proof tick first, the clock's events, the player, OnTick last"
	);
	let (ticks_before, players_before, even_before) = (
		session.number("return TICKS"),
		session.number("return PLAYER_UPDATES"),
		session.number("return EVEN_PAUSED"),
	);
	let delta = hours_over(&mut session, 600);
	let model = HOURS_PER_UPDATE * 600.0;
	assert!(
		(delta - model).abs() <= RATE_TOLERANCE * model,
		"world age +{delta:.6} h in 600 updates, model {model:.6} h"
	);
	let counted = |name: &str, before: f64| session.number(&format!("return {name}")) - before;
	assert_eq!(counted("TICKS", ticks_before), 600.0, "OnTick fires once an update");
	assert_eq!(
		counted("PLAYER_UPDATES", players_before),
		600.0,
		"as many OnPlayerUpdate as OnTick"
	);
	assert_eq!(counted("EVEN_PAUSED", even_before), 600.0, "and OnTickEvenPaused");
	let errors = session.all_event_errors();
	assert!(
		errors_nobody_owns(&errors).is_empty(),
		"the update events raise only the errors of later steps: {:?}",
		errors_nobody_owns(&errors)
	);
	let clock = ClockRun {
		start_time_of_day: session.start_time_of_day,
		hours: delta,
		updates: 600,
	};
	write_checker_rows(&session, "1280x720-live", 0.0, Some(clock));
}

#[test]
fn a_paused_game_runs_no_update_and_fires_only_the_pause_proof_tick() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(60);
	let age = session.world_age();
	let place = session.game().player_at().expect("a player");
	session.lua(&format!("{SPEED_CONTROLS}:ButtonClicked('Pause')"));
	assert_eq!(session.number("return getGameSpeed()"), 0.0);
	let (ticks, even_paused) = (session.game_ticks(), session.number("return EVEN_PAUSED"));
	session.frames(60);
	assert_eq!(session.game_ticks(), ticks, "no OnTick while paused");
	assert_eq!(session.number("return PLAYER_UPDATES"), ticks, "no OnPlayerUpdate while paused");
	assert_eq!(
		session.number("return EVEN_PAUSED"),
		even_paused + 60.0,
		"OnTickEvenPaused(0) once a frame"
	);
	assert_eq!(session.world_age(), age, "the clock stands");
	let still = session.game().player_at().expect("a player");
	assert_eq!((still.x, still.y), (place.x, place.y));
	session.lua(&format!("{SPEED_CONTROLS}:ButtonClicked('Pause')"));
	assert_eq!(
		session.number("return getGameSpeed()"),
		1.0,
		"the resume goes back to the speed before the pause"
	);
	session.frames(60);
	assert_eq!(session.game_ticks(), ticks + 60.0);
}

#[test]
fn the_speed_buttons_scale_the_clock_by_5_20_and_40() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(5);
	let normal = hours_over(&mut session, 60);
	for (button, speed, factor) in [
		("Fast Forward x 1", 2.0, 5.0),
		("Fast Forward x 2", 3.0, 20.0),
		("Wait", 4.0, 40.0),
		("Play", 1.0, 1.0),
	] {
		session.lua(&format!("{SPEED_CONTROLS}:ButtonClicked('{button}')"));
		assert_eq!(session.number("return getGameSpeed()"), speed, "{button}");
		let faster = hours_over(&mut session, 60);
		let ratio = faster / normal;
		assert!(
			(ratio - factor).abs() <= RATE_TOLERANCE * factor,
			"{button}: the clock ran {ratio:.3} times faster, want {factor}"
		);
	}
}

#[test]
fn the_keys_walk_the_player_and_the_lua_and_the_chunk_window_follow_it() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(60);
	let start = session.game().player_at().expect("a player");
	let mut walked = 0.0;
	// the start is inside a room: each way is tried for a while until the player has walked a few squares
	for (up, right, down, left) in [
		(true, false, false, false),
		(false, true, false, false),
		(false, false, true, false),
		(false, false, false, true),
		(true, false, false, false),
		(false, true, false, false),
	] {
		let before = session.game().player_at().expect("a player");
		let keys = pz_camera::logic::camera::HeldDirections {
			up,
			right,
			down,
			left,
		};
		for _ in 0..90 {
			session.step_with_keys(keys);
		}
		let after = session.game().player_at().expect("a player");
		walked += (after.x - before.x).hypot(after.y - before.y);
		if walked > MIN_WALK {
			break;
		}
	}
	let now = session.game().player_at().expect("a player");
	assert!(
		walked > MIN_WALK,
		"the held keys walked the player {walked:.2} squares ({start:?} to {now:?})"
	);
	let (lua_x, lua_y) = (
		session.number("return getSpecificPlayer(0):getX()"),
		session.number("return getSpecificPlayer(0):getY()"),
	);
	assert!(
		(lua_x - now.x).abs() < 0.01 && (lua_y - now.y).abs() < 0.01,
		"the Lua's player stands where the played body does"
	);
	let centre = (now.x.floor() as i32 / 8, now.y.floor() as i32 / 8);
	let half = 6;
	let middle = (session.number("return getCell():getChunkMap(0):getWorldXMinTiles()") + 6.0 * 8.0)
		as i32
		/ 8;
	assert_eq!(middle, centre.0, "the chunk window of the Lua is centred on the player's chunk");
	let chunk_is_made = |chunk: (i32, i32)| {
		use pz_world::Terrain;
		let terrain = session.game().runner().resources.read::<Terrain>().expect("the terrain");
		terrain.view().chunk(chunk).is_some()
	};
	for chunk in [
		(centre.0 - half, centre.1),
		(centre.0 + half, centre.1),
		(centre.0, centre.1 - half),
		(centre.0, centre.1 + half),
	] {
		assert!(chunk_is_made(chunk), "the chunk {chunk:?} at the edge of the window is loaded");
	}
}

#[test]
fn exit_to_the_menu_tears_the_game_down_and_a_second_game_starts_new() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(120);
	session.lua("getCore():exitToMenu()");
	session.frames(5);
	assert_eq!(session.host().screen(), Screen::MainMenu);
	assert!(session.menu().current_game().is_none(), "the world is gone");
	assert_eq!(session.text("return tostring(getSpecificPlayer(0))"), "nil");
	session.press_through_the_screens(None);
	session.frames(LOADING_FRAMES);
	session.lua(WATCH_EVENTS);
	session.click();
	session.frames(60);
	assert!(session.menu().current_game().is_some(), "the second game has a world");
	let ticks = session.game_ticks();
	assert!((60.0..70.0).contains(&ticks), "its updates are counted anew: {ticks}");
	let time_of_day = session.number("return getGameTime():getTimeOfDay()");
	assert!(
		(9.0..9.02).contains(&time_of_day),
		"its clock starts at the sandbox start again: {time_of_day}"
	);
}

#[test]
fn quit_in_a_game_goes_to_the_menu_and_does_not_end_the_process() {
	// spec/ui/boot-and-flow.md B24: in a game `quit()` sets the same exiting flag as `exitToMenu()`; only `quitToDesktop()` ends the process
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(120);
	session.lua("getCore():quit()");
	session.frames(5);
	assert_eq!(session.host().screen(), Screen::MainMenu);
	assert!(session.menu().current_game().is_none(), "the world is gone");
}

// ----- the character from the creation screens (slice S0.3, spec/sim/live-start.md LS9, LS15 to LS17; spec/sim/player-creation.md) -----

/// The events the character step fires and the handlers they run: an error of one of them is the character's.
const CHARACTER_EVENTS: [&str; 4] = ["OnCreateLivingCharacter", "LevelPerk", "OnNewGame", "OnLoad"];
/// The shipped files whose handlers act on the new character (the level handler and the starting items).
const CHARACTER_HANDLERS: [&str; 3] = ["XpUpdate", "SpawnItems", "XpSystem"];

/// The updates a game runs before the checker's `settled_2` row is read (ten seconds of the stock's start).
const SETTLED_UPDATES: u32 = 600;

/// Starts a game from the main menu with the occupation screen's choice (none: the screens' defaults), plays it for a second and writes its rows for the
/// checker (`PZR_S0_ROWS_DIR`) under `name`.
fn play_the_choice(
	name: &str,
	choice: Option<(&str, &[&str])>,
) -> Option<Session> {
	let mut session = Session::start_with_game()?;
	match choice {
		Some((profession, traits)) => {
			session.press_through_the_screens_choosing(profession, traits)
		}
		None => session.press_through_the_screens(None),
	}
	session.frames(LOADING_FRAMES);
	session.click();
	assert_eq!(session.host().screen(), Screen::InGame);
	session.frames(SETTLED_UPDATES);
	session.lua("PZR_SETTLED_JSON = PZR_SNAPSHOT('settled_2', getSpecificPlayer(0))");
	write_checker_rows(&session, name, 0.0, None);
	Some(session)
}

/// The fields of the snapshot taken at the new-game event.
fn character_row(session: &Session) -> serde_json::Value {
	let taken =
		session.host().lua().eval("return PZR_NEW_GAME_JSON", "=rows").expect("the rows read");
	serde_json::from_str(&taken[0].as_text().expect("the new-game snapshot was taken"))
		.expect("JSON")
}

/// The errors of the character step: those of its events and of the shipped handlers that act on the new character.
fn character_errors(session: &Session) -> Vec<String> {
	session
		.all_event_errors()
		.into_iter()
		.filter(|error| {
			CHARACTER_EVENTS.iter().any(|event| error.starts_with(&format!("{event}:")))
				|| CHARACTER_HANDLERS.iter().any(|file| error.contains(file))
		})
		.collect()
}

/// The skill level of the played body, read from the game's own world: the entity the Lua holds.
fn played_level(
	session: &Session,
	perk: pz_actors::perks::Perk,
) -> u8 {
	session
		.game()
		.with_world(|world, _| {
			let mut query = world.query::<(&pz_actors::LocalPlayer, &pz_actors::Skills)>();
			let (_, skills) = query.iter().next().expect("the played player has skills");
			skills.level(perk)
		})
		.expect("the game's world is in the host between the updates")
}

fn inventory_of(row: &serde_json::Value) -> &str {
	row["inv"].as_str().expect("the inventory list")
}

#[test]
fn an_unemployed_start_makes_the_character_the_screens_describe_at_the_centre_of_the_start_square()
{
	let Some(session) = play_the_choice("s0-base", None) else {
		return;
	};
	let row = character_row(&session);
	let place = session.host().client().setup.borrow().position;
	assert_eq!(row["x"].as_f64(), Some(f64::from(place[0]) + 0.5), "x at the centre of the square");
	assert_eq!(row["y"].as_f64(), Some(f64::from(place[1]) + 0.5));
	assert_eq!(row["dir"].as_str(), Some("SE"), "facing south-east");
	assert_eq!(row["perks"].as_str(), Some("Fitness=5/37500 Strength=5/37500"));
	assert_eq!(row["weight"].as_f64(), Some(80.0));
	assert_eq!(row["calories"].as_f64(), Some(800.0));
	assert_eq!(row["recipes"].as_f64(), Some(0.0));
	assert_eq!(row["traits"].as_str(), Some(""), "the unemployed have no trait");
	assert_eq!(row["health"].as_f64(), Some(100.0));
	assert_eq!(row["primary"].as_str(), Some("nil"));
	assert_eq!(row["secondary"].as_str(), Some("nil"));
	for (stat, value) in [
		("ENDURANCE", 1.0),
		("MORALE", 1.0),
		("SANITY", 1.0),
		("TEMPERATURE", 37.0),
		("HUNGER", 0.0),
	] {
		assert_eq!(row[format!("stat.{stat}")].as_f64(), Some(value), "{stat}");
	}
	let inventory = inventory_of(&row);
	assert!(
		inventory.contains("Base.IDcard") || inventory.contains("Base.Passport"),
		"{inventory}"
	);
	assert!(inventory.contains("Base.KeyRing"), "{inventory}");
	assert_eq!(character_errors(&session), Vec::<String>::new());
}

#[test]
fn a_police_officer_with_handy_and_smoker_starts_with_the_levels_traits_recipes_and_badge_of_the_choice()
 {
	let Some(session) = play_the_choice("s0-police", Some(("policeofficer", &["handy", "smoker"])))
	else {
		return;
	};
	let row = character_row(&session);
	let perks = row["perks"].as_str().expect("the levels");
	for want in [
		"Aiming=4/1275",
		"Fitness=5/37500",
		"Strength=5/37500",
		"Nimble=1/75",
		"Reloading=1/75",
		"Woodwork=1/75",
		"Carving=1/75",
	] {
		assert!(perks.contains(want), "{want} in {perks}");
	}
	assert_eq!(row["traits"].as_str(), Some("base:handy,base:smoker"));
	assert_eq!(
		row["recipes"].as_f64(),
		Some(24.0),
		"the recipes the handy trait grants and those the new levels unlock"
	);
	assert!(inventory_of(&row).contains("Base.Badge"), "{}", inventory_of(&row));
	assert_eq!(
		played_level(&session, pz_actors::perks::Perk::Aiming),
		4,
		"the played body has the levels too"
	);
	assert_eq!(character_errors(&session), Vec::<String>::new());
}

#[test]
fn a_doctor_who_is_athletic_starts_at_fitness_9_with_a_pager_and_the_three_unlocked_recipes() {
	for run in 0..2 {
		let Some(session) =
			play_the_choice(&format!("s0-doctor-{run}"), Some(("doctor", &["athletic"])))
		else {
			return;
		};
		let row = character_row(&session);
		let perks = row["perks"].as_str().expect("the levels");
		for want in ["Doctor=6/5775", "Fitness=9/337500", "Strength=5/37500", "SmallBlade=1/75"] {
			assert!(perks.contains(want), "{want} in {perks}");
		}
		assert_eq!(row["recipes"].as_f64(), Some(3.0));
		assert_eq!(row["traits"].as_str(), Some("base:athletic"));
		assert!(inventory_of(&row).contains("Base.Pager"), "{}", inventory_of(&row));
		assert_eq!(played_level(&session, pz_actors::perks::Perk::Fitness), 9);
		assert_eq!(character_errors(&session), Vec::<String>::new());
	}
}

#[test]
fn the_played_body_is_drawn_with_the_look_of_the_description() {
	let Some(session) = play_the_choice("s0-look", None) else {
		return;
	};
	let body = session.game().played_body().expect("a played body");
	let look = body.look.as_ref().expect("the description's clothes and hair make a look");
	assert!(!look.meshes.is_empty(), "the clothes and the hair are drawn");
	let female = session.host().client().survivor.borrow().female;
	assert_eq!(body.sex == pz_render_shared::character_model::BodySex::Female, female);
}

// ----- one character: the Lua's player is the entity the simulation moves (the ONE-CHAR task; spec/sim/live-start.md LS16, LS32) -----

/// The game's player entity and the container of its inventory, read from the game's own world.
fn played_inventory(session: &Session) -> pz_items::inventory::ContainerId {
	session
		.game()
		.with_world(|world, _| {
			let mut query = world.query::<(&pz_actors::LocalPlayer, &pz_actors::Inventory)>();
			query.iter().next().expect("the played player has an inventory").1.container
		})
		.expect("the game's world is in the host between the updates")
}

/// The full types of the items the simulation's inventory of the played player holds.
fn simulated_inventory(session: &Session) -> Vec<String> {
	let inventory = played_inventory(session);
	session
		.game()
		.with_world(|_, items| {
			items
				.container(inventory)
				.items()
				.iter()
				.map(|item| items.item(*item).full_type().to_owned())
				.collect()
		})
		.expect("the game's world is in the host between the updates")
}

#[test]
fn the_lua_reads_the_position_the_simulation_moved_the_player_to_after_each_update() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(5);
	let keys = pz_camera::logic::camera::HeldDirections {
		down: true,
		..pz_camera::logic::camera::HeldDirections::default()
	};
	let mut moved = false;
	let mut before = session.game().player_at().expect("a player");
	for _ in 0..120 {
		session.step_with_keys(keys);
		let body = session.game().player_at().expect("a player");
		let (lua_x, lua_y, lua_z) = (
			session.number("return getPlayer():getX()"),
			session.number("return getPlayer():getY()"),
			session.number("return getPlayer():getZ()"),
		);
		assert!((lua_x - body.x).abs() < 1e-3, "x: the Lua {lua_x}, the simulation {}", body.x);
		assert!((lua_y - body.y).abs() < 1e-3, "y: the Lua {lua_y}, the simulation {}", body.y);
		assert_eq!(lua_z, body.level);
		moved |= (body.x - before.x).hypot(body.y - before.y) > 0.0;
		before = body;
	}
	assert!(moved, "the held key moved the player: the test compared more than a standing point");
}

#[test]
fn the_lua_and_the_simulation_share_the_one_inventory() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(30);
	let before = simulated_inventory(&session);
	assert_eq!(
		session.number("return getPlayer():getInventory():getItems():size()") as usize,
		before.len(),
		"the Lua counts the items the simulation holds"
	);
	// the Lua adds an item: the simulation's inventory holds it, as the one made by the script
	session.lua("PZR_AXE = getPlayer():getInventory():AddItem('Base.Axe')");
	let after = simulated_inventory(&session);
	assert_eq!(after.len(), before.len() + 1, "{after:?}");
	assert!(after.contains(&"Base.Axe".to_owned()), "{after:?}");
	// the simulation takes the key ring out of the inventory: the Lua's inventory no longer has it
	assert_eq!(
		session.text("return tostring(getPlayer():getInventory():contains('KeyRing'))"),
		"true"
	);
	let inventory = played_inventory(&session);
	session.menu().current_game_mut().expect("a game").with_runner(|runner| {
		let mut items = runner.resources.write::<pz_items::inventory::ItemStore>().expect("items");
		let ring = *items
			.container(inventory)
			.items()
			.iter()
			.find(|item| items.item(**item).full_type() == "Base.KeyRing")
			.expect("the key ring the starting items gave");
		items.remove_item(ring);
	});
	session.frames(2);
	assert_eq!(
		session.text("return tostring(getPlayer():getInventory():contains('KeyRing'))"),
		"false"
	);
	assert_eq!(session.text("return tostring(getPlayer():getInventory():contains('Axe'))"), "true");
}

#[test]
fn the_carry_limit_and_the_statistics_the_lua_reads_follow_the_simulation() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	// the build's character reads 8 at the new-game event; the first update sets it from Strength, 12 at 5
	let first_reading = session.number("return getPlayer():getMaxWeight()");
	assert!(first_reading == 8.0 || first_reading == 12.0, "{first_reading}");
	session.frames(2);
	assert_eq!(session.number("return getPlayer():getMaxWeight()"), 12.0);
	let before = session.number("return getPlayer():getStats():get(CharacterStat.HUNGER)");
	session.frames(600);
	let hunger = session.number("return getPlayer():getStats():get(CharacterStat.HUNGER)");
	assert!(
		hunger > before,
		"the Lua's hunger {before} grew to {hunger} with the simulation's updates"
	);
	let simulated = session
		.game()
		.with_world(|world, _| {
			let mut query =
				world.query::<(&pz_actors::LocalPlayer, &pz_actors::stats::BodyStats)>();
			let (_, stats) = query.iter().next().expect("the played player has statistics");
			stats.get(pz_actors::stats::Stat::Hunger)
		})
		.expect("the world");
	assert_eq!(f64::from(simulated), hunger, "the Lua's hunger is the simulation's");
	assert_eq!(session.number("return getPlayer():getMaxWeight()"), 12.0);
}

#[test]
fn the_world_of_a_game_holds_one_character_after_play() {
	let Some(mut session) = Session::start_the_game() else {
		return;
	};
	session.frames(30);
	let characters = session
		.game()
		.with_world(|world, _| world.query::<&pz_actors::Skills>().iter().count())
		.expect("the world");
	assert_eq!(characters, 1, "the played body and the Lua's character are the same entity");
	let lua_player_is_the_played_entity = session
		.game()
		.with_world(|world, _| world.contains(session.game().player()))
		.expect("the world");
	assert!(lua_player_is_the_played_entity);
	assert_eq!(session.text("return tostring(getPlayer() == getSpecificPlayer(0))"), "true");
	session.lua("getPlayer():getModData().PZR_MARK = 42");
	session.frames(30);
	assert_eq!(session.number("return getSpecificPlayer(0):getModData().PZR_MARK"), 42.0);
}

// ----- the zombie switch and the population at the start (slice S0.6, spec/sim/live-start.md LS11, LS19) -----

/// How far from the player a zombie may not stand with the sandbox option `ZombieLore.PlayerSpawnZombieRemoval` at its default (live-start LS11), in squares.
const ZOMBIE_FREE_REACH: f64 = 15.0;

/// A zombie's place: x, y and level.
type Place = (f64, f64, i32);

/// The places of the zombies of the game's world, from the entities.
fn zombie_places(session: &Session) -> Vec<Place> {
	session
		.game()
		.with_world(|world, _| {
			world
				.query::<pz_entities::hecs::With<&pz_actors::placement::Position, &pz_actors::ZombieKind>>(
				)
				.iter()
				.map(|position| (position.x, position.y, position.level))
				.collect()
		})
		.expect("the game's world")
}

fn player_place(session: &Session) -> Place {
	let at = session.game().player_at().expect("the player stands somewhere");
	(at.x, at.y, at.level as i32)
}

/// Whether the two places are in one building of the world.
fn in_the_building_of(
	session: &Session,
	(a, b): (Place, Place),
) -> bool {
	use pz_world::view::SquarePos;
	let terrain = session.game().runner().resources.read::<pz_world::Terrain>().expect("terrain");
	let world = terrain.view();
	let building = |(x, y, level): Place| {
		world.building_at(SquarePos::new(x.floor() as i32, y.floor() as i32, level))
	};
	building(a).is_some() && building(a) == building(b)
}

/// The checker's row of the zombies of a running game (`zombies_at_start`, the fields of the stock's probe): how many there are, how many stand within 15,
/// 30 and 60 squares of the player and in the start building, and the option the game was made with. None for a session with no game.
fn zombie_row(session: &Session) -> Option<String> {
	let Frames::Menu(menu) = &session.frames else {
		return None;
	};
	menu.current_game()?;
	let player = player_place(session);
	let zombies = zombie_places(session);
	let within = |reach: f64| {
		zombies
			.iter()
			.filter(|z| (z.0 - player.0).abs().max((z.1 - player.1).abs()) <= reach)
			.count()
	};
	let closest = zombies
		.iter()
		.map(|z| (z.0 - player.0).abs().max((z.1 - player.1).abs()))
		.fold(99999.0, f64::min);
	let in_building = zombies.iter().filter(|z| in_the_building_of(session, (**z, player))).count();
	let bands = format!(
		"within15={} within30={} within60={} in_spawn_building={in_building} closest={closest}",
		within(15.0),
		within(30.0),
		within(60.0)
	);
	let option = session.number("return getSandboxOptions():getOptionByName('Zombies'):getValue()");
	Some(
		serde_json::json!({"kind": "probe", "tag": "s0_snap", "d": {
			"tag": "zombies_at_start", "zombies": zombies.len(), "zombie_bands": bands, "opt.Zombies": option,
		}})
		.to_string(),
	)
}

/// Plays the default choice to the first seconds of the game with `zombies` as the new-game count and writes the rows for the checker under `name`.
fn play_with_zombies(
	name: &str,
	zombies: Option<u8>,
) -> Option<Session> {
	play_with_zombies_in_mode(name, zombies, false)
}

/// As [`play_with_zombies`], the client started with `-debug` when `debug`.
fn play_with_zombies_in_mode(
	name: &str,
	zombies: Option<u8>,
	debug: bool,
) -> Option<Session> {
	let mut session = Session::start_with_zombies(SIZE, true, zombies, debug)?;
	session.press_through_the_screens(None);
	session.frames(LOADING_FRAMES);
	session.click();
	assert_eq!(session.host().screen(), Screen::InGame);
	session.frames(SETTLED_UPDATES);
	session.lua("PZR_SETTLED_JSON = PZR_SNAPSHOT('settled_2', getSpecificPlayer(0))");
	write_checker_rows(&session, name, 0.0, None);
	Some(session)
}

#[test]
fn a_new_game_with_the_sandbox_zombies_at_none_has_no_zombie_and_the_lua_list_says_so() {
	let Some(session) = play_with_zombies("zombies-none", Some(NO_ZOMBIES_LEVEL)) else {
		return;
	};
	assert_eq!(
		session.number("return getSandboxOptions():getOptionByName('Zombies'):getValue()"),
		6.0
	);
	assert_eq!(session.number("return getCell():getZombieList():size()"), 0.0);
	assert!(zombie_places(&session).is_empty());
	let errors = session.all_event_errors();
	assert!(
		!errors.iter().any(|error| error.to_lowercase().contains("zombie")),
		"no Lua error comes from the zombie side: {errors:?}"
	);
}

#[test]
fn the_count_the_screens_set_stands() {
	let Some(mut session) = Session::start_with_game() else {
		return;
	};
	session.lua("Events.OnPreMapLoad.Add(function() SandboxVars.Zombies = 3 end)");
	session.press_through_the_screens(None);
	session.wait_for_the_build();
	assert_eq!(
		session.number("return getSandboxOptions():getOptionByName('Zombies'):getValue()"),
		3.0,
		"a count the screens set stands"
	);
}

#[test]
fn the_count_the_command_line_names_replaces_the_one_the_screens_set() {
	let Some(mut session) = Session::start_with_zombies(SIZE, true, Some(2), false) else {
		return;
	};
	session.lua("Events.OnPreMapLoad.Add(function() SandboxVars.Zombies = 3 end)");
	session.press_through_the_screens(None);
	session.wait_for_the_build();
	assert_eq!(
		session.number("return getSandboxOptions():getOptionByName('Zombies'):getValue()"),
		2.0
	);
}

#[test]
fn with_zombies_on_the_window_holds_the_normal_population_and_the_start_is_free() {
	let Some(session) = play_with_zombies("zombies-normal", None) else {
		return;
	};
	assert_eq!(
		session.number("return getSandboxOptions():getOptionByName('Zombies'):getValue()"),
		4.0
	);
	let zombies = zombie_places(&session);
	// 18, 24 and 40 zombies in the stock's three default starts (live-start LS19): the population of a 13 by 13 window is a few tens
	assert!((3..=120).contains(&zombies.len()), "{} zombies in the window", zombies.len());
	assert_eq!(session.number("return getCell():getZombieList():size()"), zombies.len() as f64);
	let player = player_place(&session);
	let nearest = zombies
		.iter()
		.map(|z| (z.0 - player.0).abs().max((z.1 - player.1).abs()))
		.fold(f64::INFINITY, f64::min);
	assert!(nearest > ZOMBIE_FREE_REACH, "the nearest zombie is {nearest} squares from the player");
	assert!(
		!zombies.iter().any(|z| in_the_building_of(&session, (*z, player))),
		"no zombie in the start building"
	);
}

// ledger: zombie.testbed.live.001
/// A game started with `-debug` is the same game with the debug tools on: with the default sandbox it lists the zombies, with the places and the Lua's list, that
/// the same game without `-debug` lists, and the sandbox option decides how many there are.
#[test]
fn a_debug_game_holds_the_same_population_as_a_game_without_debug() {
	// one world at a time: the first game is dropped before the second starts
	let Some((plain_places, plain_list)) = population_of("zombies-plain", false) else {
		return;
	};
	let Some((debug_places, debug_list)) = population_of("zombies-debug", true) else {
		return;
	};
	assert!(!plain_places.is_empty(), "the default sandbox has a population");
	assert_eq!(debug_places, plain_places);
	assert_eq!(debug_list, plain_list);
	assert_eq!(plain_list, plain_places.len() as f64);
}

/// The places of the zombies and the size of the Lua's zombie list of a game played with the screens' own sandbox option, started with `-debug` or not.
fn population_of(
	name: &str,
	debug: bool,
) -> Option<(Vec<Place>, f64)> {
	let session = play_with_zombies_in_mode(name, None, debug)?;
	let list = session.number("return getCell():getZombieList():size()");
	Some((zombie_places(&session), list))
}

/// The sandbox option `Zombies` at none empties the field of a `-debug` game, as it does any game.
#[test]
fn a_debug_game_with_the_sandbox_zombies_at_none_has_an_empty_field() {
	let Some(session) =
		play_with_zombies_in_mode("zombies-debug-none", Some(NO_ZOMBIES_LEVEL), true)
	else {
		return;
	};
	assert!(zombie_places(&session).is_empty());
	assert_eq!(session.number("return getCell():getZombieList():size()"), 0.0);
}

// ledger: zombie.crowd.contact.001
// D273, D1520: the zombies of the population carry what a placed zombie carries: a fight state, the name the game reports, a skin and a place in the separation
// of characters, and the ones that do not sit against a wall wander.
#[test]
fn the_population_zombies_fight_wander_and_are_drawn_like_placed_ones() {
	let Some(session) = play_with_zombies("zombies-normal-behaviour", None) else {
		return;
	};
	let (zombies, equipped, wanderers, standing) = session
		.game()
		.with_world(|world, _| {
			let zombies = world.query::<&pz_actors::ZombieKind>().iter().count();
			let equipped = world
				.query::<(
					&pz_zombies::Fight,
					&pz_actors::StateName,
					&pz_zombie_testbed::ZombieSkin,
					&pz_player::Separation,
				)>()
				.with::<&pz_actors::ZombieKind>()
				.iter()
				.count();
			let wanderers = world.query::<&pz_zombies::Wanderer>().iter().count();
			let standing = world
				.query::<&pz_zombies::logic::population::SitsAgainstWall>()
				.iter()
				.filter(|sitting| !sitting.0)
				.count();
			(zombies, equipped, wanderers, standing)
		})
		.expect("the game's world");
	assert!(zombies > 0);
	assert_eq!(equipped, zombies, "every zombie is fighting, named, skinned and in the separation");
	assert_eq!(wanderers, standing, "every standing zombie wanders");
}

/// Plays the screens to the end of the build with `hook` run at the entry of the loading screen, and answers the place the build registered as zombie-free
/// and whether the start square is in a building.
fn registered_free_place(hook: &str) -> Option<(Option<pz_world::ZombieFreePlace>, bool)> {
	use pz_world::view::{SquarePos, WorldView};
	let mut session = Session::start_with_game()?;
	session.lua(&format!("Events.OnPreMapLoad.Add(function() {hook} end)"));
	session.press_through_the_screens(None);
	session.wait_for_the_build();
	let started = session.host().take_started_world().expect("the build kept its world");
	let square = SquarePos::new(started.place.x, started.place.y, started.place.z);
	let in_a_building = started.map.building_at(square).is_some();
	Some((started.zombie_free, in_a_building))
}

#[test]
fn the_build_registers_the_start_building_and_15_squares_round_it_as_zombie_free_with_the_default_option()
 {
	let Some((place, in_a_building)) = registered_free_place("") else {
		return;
	};
	match (place, in_a_building) {
		(Some(pz_world::ZombieFreePlace::Rectangle(area)), true) => {
			assert!(
				area.high.0 - area.low.0 > 2 * 15,
				"the building's bounds and 15 squares on each side: {area:?}"
			);
		}
		(None, false) => {}
		other => panic!(
			"a start in a building registers a rectangle and a start outside registers nothing: {other:?}"
		),
	}
}

#[test]
fn the_option_at_2_registers_the_building_and_the_option_at_4_registers_nothing() {
	let Some((in_building, in_a_building)) =
		registered_free_place("SandboxVars.ZombieLore.PlayerSpawnZombieRemoval = 2")
	else {
		return;
	};
	if in_a_building {
		assert!(
			matches!(in_building, Some(pz_world::ZombieFreePlace::Building(_))),
			"{in_building:?}"
		);
	}
	let (nothing, _) = registered_free_place("SandboxVars.ZombieLore.PlayerSpawnZombieRemoval = 4")
		.expect("the same install");
	assert_eq!(nothing, None);
}

/// The resident memory of this process in MB, from the kernel's own count.
fn resident_mb() -> f64 {
	let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
	let kb = status
		.lines()
		.find_map(|line| line.strip_prefix("VmRSS:"))
		.and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse::<f64>().ok());
	kb.unwrap_or(0.0) / 1024.0
}

/// Worlds played and dropped one after another in one process: the first ones fill the allocator's free lists, then the resident memory stays where it is.
const WORLDS_TO_DROP: u32 = 5;
const WORLDS_BEFORE_THE_BASE: u32 = 2;
/// What the allocator's retained free memory may add between the base and the last world; a world that is not freed adds about 550 MB.
const FLAT_WITHIN_MB: f64 = 150.0;

#[test]
fn worlds_dropped_one_after_another_end_flat() {
	let mut base = 0.0;
	let mut last = 0.0;
	for number in 1..=WORLDS_TO_DROP {
		let Some(world) = Session::start_the_game() else {
			return;
		};
		drop(world);
		last = resident_mb();
		if number == WORLDS_BEFORE_THE_BASE {
			base = last;
		}
	}
	assert!(
		last - base < FLAT_WITHIN_MB,
		"worlds leave memory behind: {base:.0} MB after world {WORLDS_BEFORE_THE_BASE}, {last:.0} MB after world {WORLDS_TO_DROP}"
	);
}

/// Memory and speed by allocator (queue task MEM9, `docs/performance/allocators.md`). Runs only when `PZR_ALLOCATOR_PROBE` is set, and prints one JSON line per world to
/// the error output: the wall time of the build (the creation screens and the world), of the loading screen's intro frames (the Lua at work) and of the click that starts the game,
/// the mean, the 1 percent lows and the worst of 3000 game frames, a Lua churn timing, and the resident memory after the world is dropped.
const PROBE_GAME_FRAMES: u32 = 3000;
const PROBE_LUA_CHURN: &str = r#"
local rows = {}
for i = 1, 250000 do rows[i] = { id = i, name = "row" .. i, tags = { i, i + 1, i + 2 } } end
local joined = {}
for i = 1, #rows, 7 do joined[#joined + 1] = rows[i].name .. ":" .. #rows[i].tags end
return #table.concat(joined, ",")
"#;

/// The peak resident memory of this process so far in MB.
fn peak_resident_mb() -> f64 {
	let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
	let kb = status
		.lines()
		.find_map(|line| line.strip_prefix("VmHWM:"))
		.and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse::<f64>().ok());
	kb.unwrap_or(0.0) / 1024.0
}

/// The process's minor page faults and its user and system cpu time in milliseconds, from the kernel's own count (clock ticks of 10 ms).
fn faults_and_cpu() -> (u64, u64, u64) {
	let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
	let after_name = stat.rsplit_once(')').map_or("", |(_, rest)| rest);
	let field = |index: usize| {
		after_name.split_whitespace().nth(index).and_then(|n| n.parse::<u64>().ok()).unwrap_or(0)
	};
	(field(7), field(11) * 10, field(12) * 10)
}

/// The mean and the 99th percentile (the 1 percent lows' frame time) of the frame times in milliseconds.
fn frame_statistics(times_ms: &mut [f64]) -> (f64, f64, f64) {
	times_ms.sort_by(f64::total_cmp);
	let mean = times_ms.iter().sum::<f64>() / times_ms.len() as f64;
	let p99 = times_ms[(times_ms.len() * 99 / 100).min(times_ms.len() - 1)];
	(mean, p99, times_ms[times_ms.len() - 1])
}

#[test]
fn allocator_probe() {
	if std::env::var_os("PZR_ALLOCATOR_PROBE").is_none() {
		return;
	}
	let worlds: u32 =
		std::env::var("PZR_ALLOCATOR_WORLDS").ok().and_then(|n| n.parse().ok()).unwrap_or(5);
	for number in 1..=worlds {
		let begun = std::time::Instant::now();
		let (faults_before, user_before, system_before) = faults_and_cpu();
		let Some(mut session) = Session::start_with_game() else {
			return;
		};
		let booted_ms = begun.elapsed().as_secs_f64() * 1000.0;
		let screens = std::time::Instant::now();
		session.press_through_the_screens(None);
		let screens_ms = screens.elapsed().as_secs_f64() * 1000.0;
		let loading = std::time::Instant::now();
		session.frames(LOADING_FRAMES);
		let loading_ms = loading.elapsed().as_secs_f64() * 1000.0;
		let click = std::time::Instant::now();
		session.click();
		let click_ms = click.elapsed().as_secs_f64() * 1000.0;
		let mut times = Vec::new();
		for _ in 0..PROBE_GAME_FRAMES {
			let frame = std::time::Instant::now();
			session.frames(1);
			times.push(frame.elapsed().as_secs_f64() * 1000.0);
		}
		let (mean, p99, worst) = frame_statistics(&mut times);
		let churn = std::time::Instant::now();
		for _ in 0..3 {
			session.lua(PROBE_LUA_CHURN);
		}
		let churn_ms = churn.elapsed().as_secs_f64() * 1000.0 / 3.0;
		let in_world_mb = resident_mb();
		drop(session);
		let release = std::time::Instant::now();
		pz_allocator::release_free_memory();
		let release_ms = release.elapsed().as_secs_f64() * 1000.0;
		let (faults, user, system) = faults_and_cpu();
		eprintln!(
			"{{\"allocator\":\"{}\",\"world\":{number},\"boot_ms\":{booted_ms:.0},\"screens_and_build_ms\":{screens_ms:.0},\"loading_frames_ms\":{loading_ms:.0},\"click_ms\":{click_ms:.0},\"frame_mean_ms\":{mean:.3},\"frame_p99_ms\":{p99:.3},\"frame_worst_ms\":{worst:.3},\"lua_churn_ms\":{churn_ms:.1},\"release_ms\":{release_ms:.1},\"minor_faults\":{},\"user_ms\":{},\"system_ms\":{},\"in_world_mb\":{in_world_mb:.0},\"peak_mb\":{:.0},\"after_drop_mb\":{:.0}}}",
			pz_client::allocator_name(),
			faults - faults_before,
			user - user_before,
			system - system_before,
			peak_resident_mb(),
			resident_mb()
		);
	}
}
