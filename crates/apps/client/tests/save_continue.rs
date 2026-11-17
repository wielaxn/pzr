//! The single-player save and Continue (slice steps S0.7 and S0.8, roadmap A6): a new game writes its folder when the build ends, the character is written every ten
//! seconds and when the game is left, and Continue reads the folder back: the character stands where it stood with what it carried, the clock shows the saved time,
//! the sandbox options are the saved ones and the item that was dropped lies where it was dropped. The menu runs the frames, the way the window loop does; no window.
//! Skipped with a message when the install or the API list is missing.

use std::path::{Path, PathBuf};
use std::time::Duration;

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
/// One update of the game's fixed rate, a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
const BUILD_FRAME_LIMIT: u32 = 3000;
const WALK_UPDATES: u32 = 90;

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

/// What the played character and the world are, as a text of facts, for the equality of two moments of one game.
const FACTS: &str = r#"
local p = getPlayer()
local function list(container)
	local t = {}
	local items = container:getItems()
	for i = 0, items:size() - 1 do t[#t + 1] = items:get(i):getFullType() end
	table.sort(t)
	return table.concat(t, ",")
end
local worn = {}
local w = p:getWornItems()
for i = 0, w:size() - 1 do worn[#worn + 1] = tostring(w:get(i):getLocation()) .. "=" .. w:get(i):getItem():getFullType() end
table.sort(worn)
local sq = p:getCurrentSquare()
local floor = {}
local objects = sq:getWorldObjects()
for i = 0, objects:size() - 1 do floor[#floor + 1] = objects:get(i):getItem():getFullType() end
table.sort(floor)
local gt = getGameTime()
local sb = getSandboxOptions()
return string.format("name=%s %s|x=%.2f|y=%.2f|z=%d|inv=%s|worn=%s|floor=%s|hour=%.2f|month=%d|day=%d|zombies=%s|daylength=%s|hunger=%.3f|trait=%s|carpentry=%d",
	p:getDescriptor():getForename(), p:getDescriptor():getSurname(), p:getX(), p:getY(), p:getZ(), list(p:getInventory()), table.concat(worn, ";"), table.concat(floor, ","),
	gt:getTimeOfDay(), gt:getMonth(), gt:getDay(), tostring(sb:getOptionByName("Zombies"):getValue()), tostring(sb:getOptionByName("DayLength"):getValue()),
	p:getStats():get(CharacterStat.HUNGER), tostring(p:getCharacterTraits():get(CharacterTrait.BRAVE)), p:getPerkLevel(Perks.Woodwork))
"#;

fn unique() -> u64 {
	use std::sync::atomic::{AtomicU64, Ordering};
	static NEXT: AtomicU64 = AtomicU64::new(0);
	NEXT.fetch_add(1, Ordering::Relaxed)
}

struct Session {
	menu: Box<LuaMenu>,
	step: u32,
	cache: PathBuf,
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
		let cache = std::env::temp_dir().join(format!("pz-save-continue-{}-{}", std::process::id(), unique()));
		let _ = std::fs::remove_dir_all(&cache);
		std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
		let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
		let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
		let mut options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
		options.new_game_zombies = Some(6);
		let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
		Some(Session { menu: Box::new(menu), step: 0, cache })
	}

	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.update(pz_camera::logic::camera::HeldDirections::default());
		}
	}

	fn update(&mut self, held: pz_camera::logic::camera::HeldDirections) {
		self.step += 1;
		let now = f64::from(self.step) * FRAME_MS;
		self.menu.frame(now, SIZE).expect("a frame runs");
		if let Some(game) = self.menu.game() {
			game.step(PlayInput {
				held,
				elapsed: ONE_UPDATE,
				..PlayInput::default()
			});
		}
	}

	fn host(&self) -> &pz_lua_api::LuaHost {
		self.menu.host()
	}

	fn lua(&self, chunk: &str) {
		self.host().lua().exec(chunk, "=save-continue").expect("the chunk runs");
	}

	fn text(&self, chunk: &str) -> String {
		self.host().lua().eval(chunk, "=save-continue").expect("the chunk answers")[0].as_text().unwrap_or_default()
	}

	fn click(&mut self) {
		self.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
	}

	/// A click on the middle of the interface element the Lua expression names.
	fn click_at_element(&mut self, element: &str) {
		let place = self.host().lua().eval(&format!("local e = {element} return e:getAbsoluteX() + e:getWidth() / 2, e:getAbsoluteY() + e:getHeight() / 2"), "=place").expect("the place");
		let (x, y) = (place[0].as_number().expect("x") as f32, place[1].as_number().expect("y") as f32);
		self.host().with_input(|input| input.move_pointer(x, y));
		self.frames(3);
		self.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(3);
	}

	/// Plays the new-game screens to the game: Play, the Next buttons, the loading screen's intro and the click that ends it.
	fn new_game(&mut self) {
		self.frames(30);
		assert_eq!(self.host().screen(), Screen::MainMenu);
		self.lua(START_CHUNK);
		for _ in 0..10 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
		}
		self.frames(10);
		assert_eq!(self.host().screen(), Screen::GameLoading);
		while !self.host().fired_events().iter().any(|name| name == "OnSave") {
			assert!(self.step < BUILD_FRAME_LIMIT, "the build did not end");
			self.frames(1);
		}
		self.frames(LOADING_FRAMES);
		self.click();
		assert_eq!(self.host().screen(), Screen::InGame);
		self.frames(30);
	}

	fn walk(&mut self) {
		let held = pz_camera::logic::camera::HeldDirections {
			right: true,
			..pz_camera::logic::camera::HeldDirections::default()
		};
		for _ in 0..WALK_UPDATES {
			self.update(held);
		}
	}

	fn world_folder(&self) -> PathBuf {
		let latest = std::fs::read_to_string(self.cache.join("latestSave.ini")).expect("latestSave.ini");
		let lines: Vec<&str> = latest.lines().collect();
		self.cache.join("Saves").join(lines[1]).join(lines[0])
	}
}

impl Drop for Session {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn names_in(folder: &Path) -> Vec<String> {
	let mut names: Vec<String> = std::fs::read_dir(folder)
		.map(|entries| entries.flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect())
		.unwrap_or_default();
	names.sort();
	names
}

fn copy_folder(from: &Path, to: &Path) {
	std::fs::create_dir_all(to).expect("the folder to keep");
	for entry in std::fs::read_dir(from).expect("the world folder").flatten() {
		let target = to.join(entry.file_name());
		if entry.path().is_dir() {
			copy_folder(&entry.path(), &target);
		} else {
			std::fs::copy(entry.path(), target).expect("a file of the folder");
		}
	}
}

#[test]
fn a_new_game_writes_its_folder_when_the_build_ends() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.new_game();
	let folder = session.world_folder();
	let names = names_in(&folder);
	for wanted in ["map_ver.bin", "map_sand.bin", "map_worldgen.bin", "map_t.bin", "players.db", "vehicles.db", "WorldDictionary.bin", "mods.txt"] {
		assert!(names.iter().any(|name| name == wanted), "the first save writes {wanted}: {names:?}");
	}
	let rows = pz_save::database::read_local_players(&folder.join("players.db")).expect("the player database reads");
	assert_eq!(rows.len(), 1);
	assert_eq!(rows[0].id, pz_save::database::LOCAL_PLAYER_ID);
	assert!(!rows[0].is_dead);
	assert!(rows[0].name.contains(' '), "the row is named by the character: {}", rows[0].name);
}

/// The fact named `key` in a text of facts.
fn fact<'a>(facts: &'a str, key: &str) -> &'a str {
	facts
		.split('|')
		.find_map(|part| part.strip_prefix(&format!("{key}=")))
		.unwrap_or_else(|| panic!("no fact {key} in {facts}"))
}

/// The facts without the ones that move while a game runs (the clock).
fn still_facts(facts: &str) -> String {
	facts.split('|').filter(|part| !part.starts_with("hour=")).collect::<Vec<_>>().join("|")
}

#[test]
fn a_game_that_is_left_is_continued_with_the_same_character_world_and_dropped_item() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.new_game();
	session.walk();
	session.lua(r#"
local p = getPlayer()
local inv = p:getInventory()
local item = inv:AddItem("Base.Apple")
inv:Remove(item)
p:getCurrentSquare():AddWorldInventoryItem(item, 0.3, 0.6, 0)
p:getInventory():AddItem("Base.Axe")
getSandboxOptions():getOptionByName("DayLength"):setValue(7)
ActiveMods.getById("currentGame"):setModActive("pzr_probe_mod", true)
"#);
	session.frames(5);
	let before = session.text(FACTS);
	session.lua("getCore():exitToMenu()");
	session.frames(70);
	assert_eq!(session.host().screen(), Screen::MainMenu);
	let rows = pz_save::database::read_local_players(&session.world_folder().join("players.db")).expect("the player database reads");
	assert_eq!(rows.len(), 1, "the exit saved the character");
	let mods = std::fs::read_to_string(session.world_folder().join("mods.txt")).expect("mods.txt");
	assert!(mods.contains("    mod = pzr_probe_mod,\n"), "the mod list names the active mods: {mods}");
	// a folder kept for the stock's own load of it (queue SAVE-STOCK-LOAD): `PZR_KEEP_SAVE_DIR=DIR` copies it there
	if let Some(keep) = std::env::var_os("PZR_KEEP_SAVE_DIR") {
		let _ = std::fs::remove_dir_all(&keep);
		copy_folder(&session.world_folder(), Path::new(&keep));
	}
	// Continue: a click on the main menu's own Continue button
	session.click_at_element("MainScreen.instance.latestSaveOption");
	for _ in 0..120 {
		if session.host().screen() != Screen::MainMenu {
			break;
		}
		session.frames(1);
	}
	assert!(
		matches!(session.host().screen(), Screen::GameLoading | Screen::LoadingQueue),
		"Continue goes to the loading screen: {:?}",
		session.host().screen()
	);
	session.frames(LOADING_FRAMES);
	session.click();
	assert_eq!(session.host().screen(), Screen::InGame);
	session.frames(5);
	let after = session.text(FACTS);
	assert_eq!(still_facts(&before), still_facts(&after), "the same character in the same world");
	let (hour_before, hour_after): (f64, f64) = (fact(&before, "hour").parse().unwrap(), fact(&after, "hour").parse().unwrap());
	assert!((hour_after - hour_before).abs() < 0.1, "the clock shows the saved time: {hour_before} then {hour_after}");
	assert_eq!(fact(&after, "floor"), "Base.Apple", "the dropped item lies where it was dropped");
	assert!(fact(&after, "inv").contains("Base.Axe"), "what the character carried is carried again");
	assert_eq!(fact(&after, "daylength"), "7", "the sandbox options are the saved ones");
	let errors: Vec<String> = session.host().log_lines().into_iter().filter(|line| line.starts_with("ERROR")).collect();
	assert!(errors.is_empty(), "no Lua error: {errors:?}");
}

#[test]
fn the_character_is_written_again_every_ten_seconds_of_wall_time() {
	let Some(mut session) = Session::start() else {
		return;
	};
	session.new_game();
	let folder = session.world_folder();
	let first = pz_save::database::read_local_players(&folder.join("players.db")).expect("the first save wrote the row");
	session.walk();
	session.frames(5);
	let now: f64 = fact(&session.text(FACTS), "x").parse().unwrap();
	let saved = |folder: &Path| f64::from(pz_save::database::read_local_players(&folder.join("players.db")).unwrap()[0].x);
	assert!((saved(&folder) - f64::from(first[0].x)).abs() < 0.01, "nothing wrote the row since the first save");
	std::thread::sleep(Duration::from_millis(10_500));
	session.frames(3);
	assert!((saved(&folder) - now).abs() < 0.05, "the row follows the character after ten seconds: row {} character {now}", saved(&folder));
}
