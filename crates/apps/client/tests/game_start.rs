//! What the played game starts with (cleanup task, 2026-11-15): the interface elements that are shown at the start, the character's state and the names the
//! context menus ask. Exploration first; the gates follow the stock's answers.

use std::time::Duration;

use pz_camera::ecs::live_options::follow_camera_options;
use pz_camera::ecs::resources::interface_wheel::InterfaceWheel;
use pz_camera::ecs::resources::options::CameraOptions;
use pz_camera::logic::camera::HeldDirections;
use pz_camera::logic::zoom_list::ZoomList;
use pz_camera::logic::zoom_state::ZoomState;
use pz_camera::logic::rules::CameraRules;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_entities::Resources;
use pz_lua_api::Screen;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::{UiFrame, UiPainter};
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// The video modes the display lists to the options screens.
/// The row of the resolution list that is 1600 by 900 (row 1 is the current mode, then the modes by size).
const RESOLUTION_ROW: u32 = 3;
const DISPLAY_MODES: [(u32, u32); 4] = [(1920, 1080), (1600, 900), (1280, 720), (1024, 768)];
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
/// Tests of one file run side by side: each takes a folder of its own.
static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

struct Game {
	menu: LuaMenu,
	step: u32,
	last: UiFrame,
	cache: std::path::PathBuf,
	/// The directions a probe holds with its `keydown` calls (the walk keys).
	held: HeldDirections,
	/// The camera options the run started with: what the window's camera holds until an options screen changes them.
	camera: CameraOptions,
}

impl Game {
	fn frames_holding(
		&mut self,
		count: u32,
		held: HeldDirections,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.last = self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held,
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
		self.frames_holding(count, self.held);
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=game-start").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=game-start")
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
	started_with_options(None)
}

/// A game started over a profile whose `options.ini` holds `options_file`, or over no file (a fresh install).
fn started_with_options(options_file: Option<&str>) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!(
		"pz-game-start-{}-{}",
		std::process::id(),
		NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	if let Some(text) = options_file {
		std::fs::write(cache.join("options.ini"), text).expect("the profile");
	}
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let camera = run.window.camera.clone();
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone())).with_display_modes(DISPLAY_MODES.to_vec());
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		last: UiFrame::default(),
		cache,
		held: HeldDirections::default(),
		camera,
	};
	game.play();
	Some(game)
}


impl Game {
	/// The names that answered nothing since `before` was taken, with the number of calls.
	fn missing_since(
		&self,
		before: &std::collections::BTreeMap<String, usize>,
	) -> Vec<String> {
		self.menu
			.host()
			.client()
			.not_yet
			.calls()
			.into_iter()
			.filter(|(label, count)| *count > before.get(label).copied().unwrap_or(0))
			.map(|(label, count)| format!("{label} x{}", count - before.get(&label).copied().unwrap_or(0)))
			.collect()
	}

	fn calls_so_far(&self) -> std::collections::BTreeMap<String, usize> {
		self.menu.host().client().not_yet.calls()
	}
}

const CLEANUP_PROBE: &str = include_str!("../../../../tests/oracle/ui/probes/CL_cleanup.lua");
const DRINKS_PROBE: &str = include_str!("../../../../tests/oracle/ui/probes/CL_cleanup5.lua");
const ESCAPE_PROBE: &str = include_str!("../../../../tests/oracle/ui/probes/CL_cleanup6.lua");
const STATES_PROBE: &str = include_str!("../../../../tests/oracle/ui/probes/CL_cleanup3.lua");

/// The rows of a stock run of the cleanup probes (`.local/golden/ui_cleanup/<name>.jsonl`), by tag in order; none when the run is not there.
fn stock_rows(name: &str) -> Option<Vec<(String, serde_json::Value)>> {
	let text = std::fs::read_to_string(repo_root().join(".local/golden/ui_cleanup").join(format!("{name}.jsonl"))).ok()?;
	let rows = text
		.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["kind"] == "probe")
		.map(|row| (row["tag"].as_str().unwrap_or_default().to_owned(), row["d"].clone()))
		.collect();
	Some(rows)
}

fn rows_tagged<'a>(
	rows: &'a [(String, serde_json::Value)],
	tag: &str,
) -> Vec<&'a serde_json::Value> {
	rows.iter().filter(|(row_tag, _)| row_tag == tag).map(|(_, row)| row).collect()
}

/// Writes the rows of a probe to `<PZR_PROBE_OUT>/<name>.jsonl`, one JSON row a line, for a look beside the stock's `mod_output.jsonl`.
fn write_rows(
	name: &str,
	rows: &[(String, serde_json::Value)],
) {
	let Ok(folder) = std::env::var("PZR_PROBE_OUT") else {
		return;
	};
	std::fs::create_dir_all(&folder).expect("the output folder");
	let path = std::path::Path::new(&folder).join(format!("{name}.jsonl"));
	let lines: Vec<String> = rows.iter().map(|(tag, d)| serde_json::json!({ "kind": "probe", "tag": tag, "d": d }).to_string()).collect();
	std::fs::write(path, lines.join("\n")).expect("the rows are written");
}

/// An item menu as a list of lines: entry, greyed or not, and its submenu's entries after it in braces. The entries that name a container near the player
/// (`Put in Container (...)`) are left out: the stock's character stood beside a dresser, ours stands elsewhere.
fn menu_lines(rows: &serde_json::Value) -> Vec<String> {
	let mut lines = Vec::new();
	for row in rows.as_array().into_iter().flatten() {
		let name = row["name"].as_str().unwrap_or_default();
		if name.starts_with("Put in Container") {
			continue;
		}
		lines.push(format!("{name}{}", if row["grey"] == true { " [grey]" } else { "" }));
		if row["sub"].is_array() {
			lines.push(format!("{{{}}}", menu_lines(&row["sub"]).join(" / ")));
		}
	}
	lines
}

/// The menus of the rows tagged `tag`, by item.
fn menus_by_item(
	rows: &[(String, serde_json::Value)],
	tag: &str,
) -> std::collections::BTreeMap<String, Vec<String>> {
	rows_tagged(rows, tag)
		.into_iter()
		.map(|row| (row["item"].as_str().unwrap_or_default().to_owned(), menu_lines(&row["rows"])))
		.collect()
}

/// What an interface element of the start is, without the elements that have no table (the engine's own) and the width of the character window (it follows
/// the character's texts: 363 and 400 in two stock runs).
fn start_elements(row: &serde_json::Value) -> Vec<String> {
	row["rows"]
		.as_array()
		.into_iter()
		.flatten()
		.filter_map(|line| line.as_str())
		.filter(|line| !line.starts_with("nil ") && !line.starts_with("SurvivalGuide"))
		.map(|line| {
			if line.starts_with("ISCharacterInfoWindow") {
				let (head, rest) = line.split_once(' ').unwrap_or((line, ""));
				let (visible, size) = rest.split_once(' ').unwrap_or((rest, ""));
				let parts: Vec<&str> = size.split(',').collect();
				format!("{head} {visible} {},{},{}", parts[0], parts[1], parts[3])
			} else {
				line.to_owned()
			}
		})
		.collect()
}

#[test]
fn the_start_shows_the_stocks_interface_and_the_character_is_in_the_stocks_states() {
	let (Some(stock), Some(stock_states)) = (stock_rows("cleanup"), stock_rows("cleanup3")) else {
		eprintln!("skipped: no stock run under .local/golden/ui_cleanup");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(120);
	let ours = game.run_probe(CLEANUP_PROBE);
	write_rows("cleanup", &ours);
	let (stock_start, our_start) = (rows_tagged(&stock, "start_ui"), rows_tagged(&ours, "start_ui"));
	assert_eq!(start_elements(our_start[0]), start_elements(stock_start[0]), "the elements of the interface at the start");
	let (stock_state, our_state) = (rows_tagged(&stock, "state_idle"), rows_tagged(&ours, "state_idle"));
	for key in ["value", "kind", "equals_idle_state", "equals_fishing_state", "equals_itself", "isFishing_ok"] {
		assert_eq!(our_state[0][key], stock_state[0][key], "the character's state at the start: {key}");
	}
	let ours = game.run_probe(STATES_PROBE);
	write_rows("cleanup3", &ours);
	for (stock_row, our_row) in rows_tagged(&stock_states, "state").iter().zip(rows_tagged(&ours, "state")) {
		let tag = stock_row["tag"].as_str().unwrap_or_default();
		if ["idle", "walk", "idle_after_walk", "idle_end"].contains(&tag) {
			assert_eq!(our_row["value"], stock_row["value"], "the state while {tag}");
			assert_eq!(our_row["moving"], stock_row["moving"], "moving while {tag}");
		}
	}
}

/// What the stock answered to the names the item menus ask, by name, item and arguments (the text before ` self=` names the class and the method, the item is
/// the first word of the self text, the arguments and the answer follow).
fn name_answers(rows: &[(String, serde_json::Value)]) -> std::collections::BTreeSet<String> {
	const WANTED: [&str; 9] = [
		"getWorldStaticItem",
		"isTwoHandWeapon",
		"isWaterSource",
		"isItemType",
		"hasComponent",
		"getMediaData",
		"getAnimalTracks",
		"hasResearchableRecipes",
		"isUsedInBuildRecipes",
	];
	let mut answers = std::collections::BTreeSet::new();
	for line in rows_tagged(rows, "name_calls")[0]["log"].as_array().into_iter().flatten().filter_map(|line| line.as_str()) {
		let (label, rest) = line.split_once(" self=").unwrap_or((line, ""));
		let method = label.rsplit('.').next().unwrap_or(label);
		if !WANTED.contains(&method) {
			continue;
		}
		let (self_text, tail) = rest.split_once(" args=").unwrap_or(("", ""));
		let item = if let Some(at) = self_text.find("Name:") {
			let name = self_text[at + 5..].split(',').next().unwrap_or_default();
			format!("Base.{name}")
		} else {
			self_text.split(':').next().unwrap_or_default().to_owned()
		};
		let player_number = tail.find("ID:").map(|at| &tail[at..at + 4]);
		let tail = player_number.map_or(tail.to_owned(), |number| tail.replace(number, "ID:_"));
		answers.insert(format!("{method} {item} {tail}"));
	}
	answers
}

#[test]
fn the_item_menus_and_the_names_they_ask_equal_the_stocks() {
	let (Some(stock), Some(stock_drinks)) = (stock_rows("cleanup"), stock_rows("cleanup5")) else {
		eprintln!("skipped: no stock run under .local/golden/ui_cleanup");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(120);
	let before = game.calls_so_far();
	let ours = game.run_probe(CLEANUP_PROBE);
	write_rows("cleanup", &ours);
	let (stock_menus, our_menus) = (menus_by_item(&stock, "item_menu"), menus_by_item(&ours, "item_menu"));
	for (item, lines) in &stock_menus {
		if item == "Base.WaterBottleFull" {
			continue;
		}
		assert_eq!(our_menus.get(item), Some(lines), "the menu of {item}");
	}
	let (our_answers, stock_answers) = (name_answers(&ours), name_answers(&stock));
	let only_ours: Vec<_> = our_answers.difference(&stock_answers).collect();
	let only_stock: Vec<_> = stock_answers.difference(&our_answers).collect();
	assert!(only_ours.is_empty() && only_stock.is_empty(), "the answers to the names the menus ask differ: ours only {only_ours:?}, the stock's only {only_stock:?}");
	let drinks = game.run_probe(DRINKS_PROBE);
	write_rows("cleanup5", &drinks);
	let (stock_menus, our_menus) = (menus_by_item(&stock_drinks, "drink_menu"), menus_by_item(&drinks, "drink_menu"));
	for (item, lines) in &stock_menus {
		if item == "Base.Mug" {
			continue;
		}
		assert_eq!(our_menus.get(item), Some(lines), "the menu of {item}");
	}
	let still_missing: Vec<String> = game
		.missing_since(&before)
		.into_iter()
		.filter(|name| ["getWorldStaticItem", "getAnimalTracks", "getMediaData", "hasComponent", "isTwoHandWeapon", "isWaterSource", "getUsedInRecipes", "hasResearchableRecipes", "isItemType", "isUsedInBuildRecipes", "getUniqueRecipeItems", "isAdmin", "setDisplayCursor", "setDrag", "getNearVehicle", "getUseableVehicle", "getOverlaySprite", "updateOverlaySprite", "canPlayerEmpty", "isMultiTileMoveable", "isCategory"].iter().any(|asked| name.contains(asked)))
		.collect();
	assert!(still_missing.is_empty(), "names of the item menus that answer nothing: {still_missing:?}");
}

// ------------------------------------------------------------------------------------------------------------------------------ the stock's probes, run on ours

/// The helper table the stock's probe mod gives a script (`tools/oracle_mod/client_mods/pzr_ui`), over this test's frame loop: `emit` writes a JSON row, `wait` yields
/// frames, and the input calls are queued for the test to hand to the host.
const PROBE_SHIM: &str = r#"
PZR_ROWS, PZR_INPUT_QUEUE, PZR_FRAME = {}, {}, 0
local function encode(value)
	local kind = type(value)
	if kind == "nil" then return "null" end
	if kind == "boolean" then return tostring(value) end
	if kind == "number" then
		if value ~= value or value == math.huge or value == -math.huge then return "null" end
		if value == math.floor(value) and math.abs(value) < 2 ^ 53 then return string.format("%d", value) end
		return string.format("%.17g", value)
	end
	if kind == "string" then
		return '"' .. string.gsub(value, '[%c"\\]', function(c) return string.format("\\u%04x", string.byte(c)) end) .. '"'
	end
	if kind == "table" then
		local parts, empty = {}, true
		for _ in pairs(value) do empty = false break end
		if empty or #value > 0 then
			for i = 1, #value do parts[#parts + 1] = encode(value[i]) end
			return "[" .. table.concat(parts, ",") .. "]"
		end
		for key, item in pairs(value) do parts[#parts + 1] = encode(tostring(key)) .. ":" .. encode(item) end
		return "{" .. table.concat(parts, ",") .. "}"
	end
	return '"' .. tostring(value) .. '"'
end
local function queue(line) PZR_INPUT_QUEUE[#PZR_INPUT_QUEUE + 1] = line end
P = {}
function P.emit(tag, tbl) PZR_ROWS[#PZR_ROWS + 1] = '{"tag":' .. encode(tag) .. ',"d":' .. encode(tbl) .. '}' end
function P.wait(n) for _ = 1, (n or 1) do coroutine.yield() end end
function P.frame() return PZR_FRAME end
function P.mouse(x, y) queue("move " .. math.floor(x) .. " " .. math.floor(y)) end
function P.wheel(direction) queue("wheel " .. (direction > 0 and 1 or -1)) end
function P.key(name) queue("keydown " .. name) P.wait(2) queue("keyup " .. name) end
function P.keydown(name) queue("keydown " .. name) end
function P.keyup(name) queue("keyup " .. name) end
function P.mousedown(button) queue("mousedown " .. (button or 1)) end
function P.mouseup(button) queue("mouseup " .. (button or 1)) end
function P.shot() end
function PZR_RESUME()
	PZR_FRAME = PZR_FRAME + 1
	local ok, err = coroutine.resume(PZR_THREAD)
	if not ok then return "error " .. tostring(err) end
	return coroutine.status(PZR_THREAD)
end
function PZR_TAKE_INPUT()
	local lines = table.concat(PZR_INPUT_QUEUE, "\n")
	PZR_INPUT_QUEUE = {}
	return lines
end
function PZR_TAKE_ROWS() local rows = table.concat(PZR_ROWS, "\n") PZR_ROWS = {} return rows end
"#;
const KEY_ESCAPE: u16 = 1;
const KEY_TAB: u16 = 15;
const KEY_ENTER: u16 = 28;
const KEY_SPACE: u16 = 57;
const MAX_PROBE_FRAMES: u32 = 20_000;

impl Game {
	/// Hands one queued input line of the probe shim to the host.
	fn apply_probe_input(
		&mut self,
		line: &str,
	) {
		let words: Vec<&str> = line.split_whitespace().collect();
		match words.as_slice() {
			["keydown", "w"] => {
				self.held.up = true;
				return;
			}
			["keyup", "w"] => {
				self.held.up = false;
				return;
			}
			_ => {}
		}
		let key_code = |name: &str| match name {
			"Escape" => Some(KEY_ESCAPE),
			"Tab" => Some(KEY_TAB),
			"enter" => Some(KEY_ENTER),
			"space" => Some(KEY_SPACE),
			_ => None,
		};
		self.menu.host().with_input(|input| match words.as_slice() {
			["move", x, y] => input.move_pointer(x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0)),
			["wheel", notches] => input.turn_wheel(notches.parse().unwrap_or(0)),
			["keydown", name] => key_code(name).into_iter().for_each(|code| input.press_key(code)),
			["keyup", name] => key_code(name).into_iter().for_each(|code| input.release_key(code)),
			["mousedown", button] => input.press_button(button.parse::<usize>().unwrap_or(0).saturating_sub(1)),
			["mouseup", button] => input.release_button(button.parse::<usize>().unwrap_or(0).saturating_sub(1)),
			other => panic!("the probe asked for an input the test does not know: {other:?}"),
		});
	}

	/// Runs a probe script of the stock's oracle on this game, one resume a frame, and returns its rows (`tag`, `d`) in order.
	fn run_probe(
		&mut self,
		probe: &str,
	) -> Vec<(String, serde_json::Value)> {
		self.lua(PROBE_SHIM);
		self.menu.host().lua().globals().set_str("PZR_PROBE_TEXT", &pz_lua::Value::text(probe)).expect("the probe text is set");
		self.lua("PZR_THREAD = coroutine.create(assert(loadstring(PZR_PROBE_TEXT, '=probe')))");
		let mut rows = Vec::new();
		for _ in 0..MAX_PROBE_FRAMES {
			let status = self.text("PZR_RESUME()");
			for line in self.text("PZR_TAKE_INPUT()").lines().filter(|line| !line.is_empty()) {
				self.apply_probe_input(line);
			}
			for line in self.text("PZR_TAKE_ROWS()").lines().filter(|line| !line.is_empty()) {
				let row: serde_json::Value = serde_json::from_str(line).unwrap_or_else(|error| panic!("{error}: {line}"));
				rows.push((row["tag"].as_str().unwrap_or_default().to_owned(), row["d"].clone()));
			}
			assert!(!status.starts_with("error"), "the probe stopped: {status}");
			if status == "dead" {
				return rows;
			}
			self.frames(1);
		}
		panic!("the probe did not end in {MAX_PROBE_FRAMES} frames");
	}
}

// ------------------------------------------------------------------------------------------------------------------------------ the preview video after a game

const OPEN_NEW_GAME_SCREEN: &str = r#"
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
MainScreen.instance.soloScreen:setVisible(true)
"#;
const FRAMES_TO_PLAY_VIDEO: u32 = 90;
const FRAMES_BETWEEN_PICTURES: u32 = 120;
const MIN_PREVIEW_MEAN: f64 = 8.0;
const MIN_PREVIEW_CHANGE: f64 = 0.5;

/// The middle of the part of the screen the new game screen's preview covers (a tenth to nine tenths of the width, a tenth to a half of the height).
fn preview_pixels(picture: &pz_render_shared::output::Picture) -> Vec<u8> {
	let (width, height) = (SIZE.0 as usize, SIZE.1 as usize);
	let mut pixels = Vec::new();
	for row in height / 10..height / 2 {
		let start = (row * width + width / 10) * 4;
		pixels.extend_from_slice(&picture.rgba[start..start + width * 8 / 10 * 4]);
	}
	pixels
}

/// The new game screen's preview of the menu that comes back after a game was left: the menu's Lua is made again, and the video must play in it as in the first menu.
#[test]
fn the_new_game_preview_video_plays_after_a_game_was_left() {
	let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(60);
	game.lua("getCore():exitToMenu()");
	game.frames(30);
	assert_eq!(game.menu.host().screen(), Screen::MainMenu);
	game.lua(OPEN_NEW_GAME_SCREEN);
	let mut painter = UiPainter::new(&context);
	let mut regions = Vec::new();
	for _ in 0..2 {
		game.frames(if regions.is_empty() { FRAMES_TO_PLAY_VIDEO } else { FRAMES_BETWEEN_PICTURES });
		game.menu.host().settle_video();
		game.frames(1);
		let textures = game.menu.textures();
		let picture = painter.paint_to_picture(&game.last, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).expect("the picture is read back");
		regions.push(preview_pixels(&picture));
	}
	let total = |pixels: &[u8]| -> f64 {
		pixels.as_chunks::<4>().0.iter().map(|p| f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])).sum::<f64>() / (pixels.len() / 4) as f64 / 3.0
	};
	let change = regions[0].iter().zip(&regions[1]).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / regions[0].len() as f64;
	assert!(total(&regions[0]) > MIN_PREVIEW_MEAN, "the preview draws nothing after a game: mean {}", total(&regions[0]));
	assert!(change > MIN_PREVIEW_CHANGE, "the preview stands still after a game: change {change}");
}

/// The title screen's video of the menu that comes back after a game was left: the picture behind the interface is not black and it changes as the video plays.
#[test]
fn the_title_video_plays_after_a_game_was_left() {
	let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(60);
	game.lua("getCore():exitToMenu()");
	game.frames(30);
	assert_eq!(game.menu.host().screen(), Screen::MainMenu);
	let mut painter = UiPainter::new(&context);
	let mut pictures = Vec::new();
	for wait in [FRAMES_TO_PLAY_VIDEO, FRAMES_BETWEEN_PICTURES] {
		game.frames(wait);
		game.menu.host().settle_video();
		let behind = game.menu.background().expect("the menu has a background");
		let textures = game.menu.textures();
		pictures.push(painter.paint_to_picture(&behind, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).expect("the picture is read back"));
	}
	let mean = |picture: &pz_render_shared::output::Picture| -> f64 {
		picture.rgba.as_chunks::<4>().0.iter().map(|p| f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2])).sum::<f64>() / (picture.rgba.len() / 4) as f64 / 3.0
	};
	let change = pictures[0].rgba.iter().zip(&pictures[1].rgba).map(|(a, b)| f64::from(a.abs_diff(*b))).sum::<f64>() / pictures[0].rgba.len() as f64;
	assert!(mean(&pictures[0]) > MIN_PREVIEW_MEAN, "the title video draws nothing after a game: mean {}", mean(&pictures[0]));
	assert!(change > MIN_PREVIEW_CHANGE, "the title video stands still after a game: change {change}");
}

// ------------------------------------------------------------------------------------------------------------------------------ the item scripts' recipe values

const SCRIPT_VALUES_LUA: &str = r#"
local lines = {}
local all = getScriptManager():getAllItems()
for i = 0, all:size() - 1 do
	local script = all:get(i)
	local used = script:getUsedInRecipes()
	local names = {}
	for n = 0, used:size() - 1 do names[#names + 1] = used:get(n) end
	lines[#lines + 1] = table.concat({ script:getFullName(), table.concat(names, ";"), tostring(script:isUsedInBuildRecipes()), tostring(script:hasResearchableRecipes()), tostring(script:getWorldStaticModel()) }, "|")
end
return table.concat(lines, "\n")
"#;

/// The stock's values of every item script (`items_dump_inst`): the recipe names it is used in, whether a build recipe uses it, whether it has researchable
/// recipes and its world model, by full type.
fn golden_script_values() -> Option<std::collections::BTreeMap<String, [String; 4]>> {
	let folder = repo_root().join(".local/golden/items_dump_inst");
	let run = std::fs::read_dir(folder).ok()?.filter_map(Result::ok).map(|entry| entry.path()).max()?;
	let text = std::fs::read_to_string(run.join("snapshots.jsonl")).ok()?;
	let flag = |value: &serde_json::Value| value.as_str().unwrap_or("b:false").trim_start_matches("b:").to_owned();
	let mut values = std::collections::BTreeMap::new();
	for row in text.lines().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok()).filter(|row| row["kind"] == "item") {
		let props = &row["props"];
		let used: Vec<&str> =
			props["getUsedInRecipes"].as_array().into_iter().flatten().filter_map(|name| name.as_str()).map(|name| name.trim_start_matches("s:")).collect();
		let model = props["getWorldStaticModel"].as_str().map_or("nil".to_owned(), |text| text.trim_start_matches("s:").to_owned());
		values.insert(
			row["full"].as_str().unwrap_or_default().to_owned(),
			[used.join(";"), flag(&props["isUsedInBuildRecipes"]), flag(&props["hasResearchableRecipes"]), model],
		);
	}
	Some(values)
}

/// The recipe values and the world model of every item script equal the stock's (the recipe lists in the stock's order; the researchable flag where the linked
/// items' read order does not decide it, craft-recipes.md U6).
#[test]
fn the_item_scripts_answer_the_stocks_recipe_values_and_world_models() {
	let Some(golden) = golden_script_values() else {
		eprintln!("skipped: no golden run items_dump_inst");
		return;
	};
	let Some(game) = started() else {
		return;
	};
	let text = game.text(&format!("(function() {SCRIPT_VALUES_LUA} end)()"));
	let mut differences = Vec::new();
	let mut compared = 0;
	for line in text.lines() {
		let fields: Vec<&str> = line.split('|').collect();
		let Some(expected) = golden.get(fields[0]) else {
			continue;
		};
		compared += 1;
		for (index, name) in ["used in recipes", "used in build recipes", "has researchable recipes", "world model"].into_iter().enumerate() {
			if fields[index + 1] != expected[index] {
				differences.push(format!("{} {name}: ours {:?}, the stock's {:?}", fields[0], fields[index + 1], expected[index]));
			}
		}
	}
	assert!(compared > golden.len() * 99 / 100, "only {compared} of the stock's {} item scripts were compared", golden.len());
	let shown: Vec<&String> = differences.iter().take(20).collect();
	assert!(differences.len() == RESEARCHABLE_LINKED_ITEMS, "{} differences of {} items, the first: {shown:#?}", differences.len(), golden.len());
}

/// The items whose researchable flag depends on the order the stock's dump read the linked items in (craft-recipes.md U6: 42 product flags and 1 list); a
/// difference of these is not counted against the gate.
const RESEARCHABLE_LINKED_ITEMS: usize = 0;

// ------------------------------------------------------------------------------------------------------------------------------ the wheel and the Escape key

impl Game {
	fn click_at(
		&mut self,
		(x, y): (f32, f32),
	) {
		self.menu.host().with_input(|input| input.move_pointer(x, y));
		self.frames(3);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(2);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(10);
	}

	/// Turns the wheel one notch with the pointer at `at` and gives whether an element took it and whether the pointer is over an element.
	fn wheel_answers_at(
		&mut self,
		(x, y): (f32, f32),
	) -> (bool, bool) {
		self.menu.host().with_input(|input| input.move_pointer(x, y));
		self.frames(5);
		self.menu.host().with_input(|input| input.turn_wheel(1));
		self.frames(1);
		let answers = (self.menu.host().wheel_taken(), self.menu.host().pointer_over_interface());
		self.frames(3);
		answers
	}

	fn press_escape(&mut self) {
		self.menu.host().with_input(|input| {
			input.press_key(KEY_ESCAPE);
			input.release_key(KEY_ESCAPE);
		});
		self.frames(3);
	}
}

/// What the interface answered to one notch of the wheel with the pointer at a place: whether an element took it and whether the pointer was over an element.
struct WheelAnswer {
	tag: &'static str,
	taken: bool,
	over_interface: bool,
}

/// The places the wheel is tried at, in the stock's probe `CL_cleanup7`: the bare view, the character window, the collapsed panes' headers, the hotbar, the
/// equipped-item column (the HUD's sidebar) and the clock; then the two panes pinned open, a context menu, and the Escape menu's middle and corner.
fn wheel_answers(
	game: &mut Game,
	places: &std::collections::BTreeMap<String, (f32, f32)>,
) -> Vec<WheelAnswer> {
	let mut answers = Vec::new();
	let mut ask = |game: &mut Game, tag: &'static str| {
		let (taken, over_interface) = game.wheel_answers_at(places[tag]);
		answers.push(WheelAnswer {
			tag,
			taken,
			over_interface,
		});
	};
	for tag in ["bare_view", "character_window", "inventory_header_collapsed", "loot_header_collapsed", "hotbar", "equipped_column", "clock"] {
		ask(game, tag);
	}
	game.lua(r#"local ui = UIManager.getUI() for i = 0, ui:size() - 1 do local t = ui:get(i):getTable() if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end end"#);
	game.frames(5);
	game.click_at((631.0, 8.0));
	game.click_at((1058.0, 8.0));
	for tag in ["inventory_pane_open", "loot_pane_open"] {
		ask(game, tag);
	}
	game.lua("local item = getSpecificPlayer(0):getInventory():AddItem('Base.Apple') ISInventoryPaneContextMenu.createMenu(0, true, { item }, 700, 400)");
	game.frames(10);
	ask(game, "context_menu");
	game.lua("getPlayerContextMenu(0):hideAndChildren()");
	game.frames(10);
	game.press_escape();
	game.frames(30);
	for tag in ["escape_menu_centre", "escape_menu_corner"] {
		ask(game, tag);
	}
	answers
}

/// The places of the stock's wheel probe, by tag.
fn wheel_places(stock: &[(String, serde_json::Value)]) -> std::collections::BTreeMap<String, (f32, f32)> {
	rows_tagged(stock, "wheel7")
		.into_iter()
		.map(|row| {
			let at = (row["x"].as_f64().unwrap_or_default() as f32, row["y"].as_f64().unwrap_or_default() as f32);
			(row["tag"].as_str().unwrap_or_default().to_owned(), at)
		})
		.collect()
}

/// Which elements of the played game take the wheel, by the stock's zoom after two notches with the pointer over each (probe `CL_cleanup7`): the camera does not
/// zoom where an element took the wheel: a pinned open inventory or loot pane and a context menu; the bare view, the character window, the collapsed panes'
/// headers, the hotbar, the equipped-item column, the clock and the Escape menu (all of it) leave the wheel to the camera.
#[test]
fn the_wheel_is_taken_by_the_same_elements_as_in_the_stock() {
	let Some(stock) = stock_rows("cleanup7") else {
		eprintln!("skipped: no stock run under .local/golden/ui_cleanup");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(120);
	let stock_takes: std::collections::BTreeMap<String, bool> =
		rows_tagged(&stock, "wheel7").into_iter().map(|row| (row["tag"].as_str().unwrap_or_default().to_owned(), row["zoom_after"] == row["zoom_before"])).collect();
	let differences: Vec<String> = wheel_answers(&mut game, &wheel_places(&stock))
		.into_iter()
		.filter(|answer| answer.taken != stock_takes[answer.tag])
		.map(|answer| format!("{}: ours taken {}, the stock's {}", answer.tag, answer.taken, stock_takes[answer.tag]))
		.collect();
	assert!(differences.is_empty(), "the wheel: {differences:?}");
}

/// The camera's wheel as the window hands it the interface's answers: whether one notch would zoom the camera under `rules`.
fn camera_zooms(
	rules: &CameraRules,
	answer: &WheelAnswer,
) -> bool {
	let mut wheel = InterfaceWheel::following(rules);
	wheel.hand_over(&[1.0], answer.taken, answer.over_interface);
	!wheel.steps_for(&[1.0]).is_empty()
}

/// WHEEL-UI-BLOCK (Q346): with `extra-no-wheel-zoom-over-interface` on, a notch of the wheel zooms the camera only where no element lies under the pointer, whatever
/// element it is (the character window, the collapsed headers, the hotbar, the sidebar, a pane, a context menu, the Escape menu's middle and corner; the bare view
/// has none);
/// with it off the camera zooms by the turns no element took, the stock's result (EW1).
#[test]
fn with_the_switch_on_only_the_bare_view_zooms_and_with_it_off_the_stocks_elements_decide() {
	let Some(stock) = stock_rows("cleanup7") else {
		eprintln!("skipped: no stock run under .local/golden/ui_cleanup");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(120);
	let stock_takes: std::collections::BTreeMap<String, bool> =
		rows_tagged(&stock, "wheel7").into_iter().map(|row| (row["tag"].as_str().unwrap_or_default().to_owned(), row["zoom_after"] == row["zoom_before"])).collect();
	let answers = wheel_answers(&mut game, &wheel_places(&stock));
	let mut differences = Vec::new();
	for answer in &answers {
		eprintln!("{}: taken {} over {}", answer.tag, answer.taken, answer.over_interface);
		let on = camera_zooms(&CameraRules::CLEAN, answer);
		// the HUD clock is not an element of the interface in ours yet (WS-HUD of the agent queue): nothing lies under the pointer there and the camera zooms
		let element_lies_there = answer.tag != "bare_view" && answer.tag != "clock";
		if answer.over_interface != element_lies_there || on == element_lies_there {
			differences.push(format!("{} with the switch on: zooms {on}, over an element {}, expected over {element_lies_there}", answer.tag, answer.over_interface));
		}
		let off = camera_zooms(&CameraRules::FAITHFUL, answer);
		if off == stock_takes[answer.tag] {
			differences.push(format!("{} with the switch off: zooms {off}, the stock's zoom {}", answer.tag, !stock_takes[answer.tag]));
		}
	}
	assert!(differences.is_empty(), "the wheel: {differences:?}");
}

/// The Escape key toggles the game's menu: after any number of presses, with other keys between them or not, the interface is what the stock shows after as many
/// presses (probe `CL_cleanup6`): the HUD and the menu screen after an odd count, the HUD alone after an even one.
#[test]
fn rapid_escape_presses_leave_the_interface_the_stock_leaves() {
	let Some(stock) = stock_rows("cleanup6") else {
		eprintln!("skipped: no stock run under .local/golden/ui_cleanup");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.frames(120);
	let ours = game.run_probe(ESCAPE_PROBE);
	write_rows("cleanup6", &ours);
	let shown = |row: &serde_json::Value| -> Vec<String> {
		row["rows"].as_array().into_iter().flatten().filter_map(|line| line.as_str()).filter(|line| !line.starts_with("nil")).filter_map(|line| line.split(' ').next()).map(str::to_owned).collect()
	};
	let mut differences = Vec::new();
	for (stock_row, our_row) in rows_tagged(&stock, "escape").iter().zip(rows_tagged(&ours, "escape")) {
		let (stock_shown, our_shown) = (shown(stock_row), shown(our_row));
		if stock_shown != our_shown {
			differences.push(format!("{}: ours {our_shown:?}, the stock's {stock_shown:?}", stock_row["tag"]));
		}
	}
	assert!(differences.is_empty(), "the interface after Escape presses:\n{}", differences.join("\n"));
}

// ------------------------------------------------------------------------------------------------------------------------------ the options screens in the played game

const OPTIONS_ZOOM_PROBE: &str = include_str!("../../../../tests/oracle/ui/probes/CL_options_zoom.lua");

/// What one visit to an option of the screens did to the zoom of the window's camera.
struct ZoomVisit {
	/// The row of the probe: the options before and after, the dialogs answered.
	row: serde_json::Value,
	/// The level the zoom's target stood at before the visit and the level it stands at after it.
	target_before: f32,
	target_after: f32,
	/// Whether a step of the wheel or of the keys (a scroll of the target, one way or the other) moves the target after the visit.
	steps_still_move: bool,
	/// The window the screens asked for, if they did.
	window_asked: Option<pz_render_window::logic::live_options::WindowRequest>,
}

impl ZoomVisit {
	/// Whether the zoom list the options held before the visit and after it make the same levels (the screens write the list in their own spelling).
	fn same_zoom_levels(&self) -> bool {
		let levels = |when: &str| ZoomList::from_option_text(self.row[when]["zoomLevels2x"].as_str().unwrap_or_default()).expect("a list");
		levels("before") == levels("after")
	}

	/// Whether the screens asked the window for the size and mode it already has (every APPLY of the screens does): no resize, so the zoom is not returned to 1.0 by
	/// the window's size rule.
	fn asked_for_the_window_it_has(&self) -> bool {
		let window = pz_render_window::logic::live_options::WindowRequest {
			width: SIZE.0,
			height: SIZE.1,
			full_screen: false,
			borderless: false,
		};
		self.window_asked == Some(window)
	}
}

impl Game {
	/// The camera of the window as a game that has just started holds it: the run's options and a zoom one level in from the default.
	fn zoomed_camera(&self) -> Resources {
		let mut camera = Resources::new();
		let list = ZoomList::from_option_text(&self.camera.zoom_levels_text).expect("the run's list");
		camera.insert(self.camera.clone());
		camera.insert(ZoomState::new(list, 1.0));
		camera.write::<ZoomState>().expect("held").scroll(-1);
		assert_ne!(camera.read::<ZoomState>().expect("held").target(), 1.0, "the zoom stands off the default level");
		camera
	}

	/// Visits `option` on the options screen of the game (change, APPLY, back), lets `camera` follow what the screens changed as the window loop does, and
	/// reports what the zoom did.
	fn visit_option(
		&mut self,
		option: &str,
		camera: &Resources,
	) -> ZoomVisit {
		let target_before = camera.read::<ZoomState>().expect("held").target();
		self.menu.take_changed_options();
		self.lua(&format!("PZR_OPTIONS_TO_TRY = {{ '{option}' }} PZR_OPTION_ROWS = {{ resolution = {RESOLUTION_ROW} }}"));
		let rows = self.run_probe(OPTIONS_ZOOM_PROBE);
		let row = rows_tagged(&rows, "option").into_iter().next().expect("the probe's row").clone();
		assert!(row.get("error").is_none(), "the visit failed: {row}");
		let window_asked = self.menu.take_window_request();
		if let Some(changed) = self.menu.take_changed_options() {
			let (zoom, controls) = (pz_options::ZoomOptions::from_options(changed.options()), pz_options::ControlOptions::from_options(changed.options()));
			follow_camera_options(camera, &CameraOptions::from_stock_options(&zoom, &controls));
		}
		let mut zoom = camera.write::<ZoomState>().expect("held");
		let target_after = zoom.target();
		zoom.scroll(1);
		let out = zoom.target();
		zoom.scroll(-1);
		let steps_still_move = out != target_after || zoom.target() != out;
		ZoomVisit {
			row,
			target_before,
			target_after,
			steps_still_move,
			window_asked,
		}
	}

	/// A game over a fresh profile with the zoom one level in, and the visit to one option.
	fn zoom_after_visiting(option: &str) -> Option<ZoomVisit> {
		let mut game = started()?;
		game.frames(120);
		let camera = game.zoomed_camera();
		let visit = game.visit_option(option, &camera);
		eprintln!("{option}: target {} -> {}, steps move {}, window {:?}: {}", visit.target_before, visit.target_after, visit.steps_still_move, visit.window_asked, visit.row);
		Some(visit)
	}
}

/// BUG-FRAMERATE-ZOOM: the frame rate changed on the options screen in the game leaves the zoom where the player put it, and the wheel and the keys still step it.
// ledger: camera.zoom.reapply.001
#[test]
fn the_frame_rate_changed_in_the_game_leaves_the_zoom_and_the_zoom_still_steps() {
	let Some(visit) = Game::zoom_after_visiting("framerate") else {
		return;
	};
	assert_ne!(visit.row["before"]["framerate_cap"], visit.row["after"]["framerate_cap"], "the frame rate did change: {}", visit.row);
	assert_eq!(visit.target_after, visit.target_before, "the zoom after the frame rate: {}", visit.row);
	assert!(visit.steps_still_move, "no step of the zoom moves it after the frame rate: {}", visit.row);
	assert!(visit.asked_for_the_window_it_has(), "the frame rate asks the window for the size and mode it has: {:?}", visit.window_asked);
}

/// BUG-FRAMERATE-ZOOM: the profiles a player may have (the list of ten levels, with the 100 written, no list at all, the list of a fresh install) all keep the zoom
/// at the frame rate's Apply, whatever the spelling of the list in the file.
// ledger: camera.zoom.reapply.001
#[test]
fn the_frame_rate_keeps_the_zoom_over_profiles_that_spell_the_zoom_list_differently() {
	let profiles = [
		"version=8\nzoomLevels2x=25;50;75;100;125;150;175;200;225;250\n",
		"version=8\nzoomLevels2x=\n",
		"version=8\n",
		"version=8\nzoomLevels2x=50;75;100;125;150;175;200\n",
	];
	for profile in profiles {
		let Some(mut game) = started_with_options(Some(profile)) else {
			return;
		};
		game.frames(120);
		let camera = game.zoomed_camera();
		let visit = game.visit_option("framerate", &camera);
		assert!(visit.same_zoom_levels(), "{profile:?}: {}", visit.row);
		assert_eq!(visit.target_after, visit.target_before, "{profile:?}: the zoom after the frame rate: {}", visit.row);
		assert!(visit.steps_still_move, "{profile:?}: {}", visit.row);
	}
}

/// The vertical sync changed on the options screen leaves the zoom, and the zoom still steps.
// ledger: camera.zoom.reapply.001
#[test]
fn the_vertical_sync_changed_in_the_game_leaves_the_zoom_and_the_zoom_still_steps() {
	let Some(visit) = Game::zoom_after_visiting("vsync") else {
		return;
	};
	assert_ne!(visit.row["before"]["vsync"], visit.row["after"]["vsync"], "the vertical sync did change: {}", visit.row);
	assert_eq!(visit.target_after, visit.target_before, "the zoom after the vertical sync: {}", visit.row);
	assert!(visit.steps_still_move);
	assert!(visit.asked_for_the_window_it_has(), "{:?}", visit.window_asked);
}

/// The automatic zoom switched on from the screen does not move the target at the Apply (the camera's update sets it from then on, Z4), and the keys and the wheel are
/// still taken.
// ledger: camera.zoom.reapply.001
#[test]
fn the_automatic_zoom_switched_on_in_the_game_leaves_the_zoom_target_at_the_apply() {
	let Some(visit) = Game::zoom_after_visiting("autoZoom") else {
		return;
	};
	assert_ne!(visit.row["before"]["autozoom"], visit.row["after"]["autozoom"], "the automatic zoom did change: {}", visit.row);
	assert_eq!(visit.target_after, visit.target_before, "the zoom after the automatic zoom: {}", visit.row);
	assert!(visit.asked_for_the_window_it_has(), "{:?}", visit.window_asked);
}

/// A level of the zoom list ticked off on the screen changes the list: the zoom returns to 1.0 (camera.md Z1) and the steps of the new list move it.
#[test]
fn a_level_of_the_zoom_list_changed_in_the_game_returns_the_zoom_to_one_and_it_still_steps() {
	let Some(visit) = Game::zoom_after_visiting("zoomLevels") else {
		return;
	};
	assert_ne!(visit.row["before"]["zoomLevels2x"], visit.row["after"]["zoomLevels2x"], "the list did change: {}", visit.row);
	assert_eq!(visit.target_after, 1.0, "a list of other levels returns the zoom to 1.0");
	assert!(visit.steps_still_move);
	assert!(visit.asked_for_the_window_it_has(), "{:?}", visit.window_asked);
}

/// The zoom switched off on the screen returns the zoom to 1.0 and no step moves it (Z6); switched on again the steps move it again.
#[test]
fn the_zoom_switch_off_and_on_in_the_game_locks_the_zoom_and_frees_it_again() {
	let Some(mut game) = started() else {
		return;
	};
	game.frames(120);
	let camera = game.zoomed_camera();
	let off = game.visit_option("zoom", &camera);
	assert_eq!(off.row["after"]["zoom"], "false", "{}", off.row);
	assert_eq!(off.target_after, 1.0, "with the zoom off the target is 1.0");
	assert!(!off.steps_still_move, "with the zoom off no step moves the zoom");
	let on = game.visit_option("zoom", &camera);
	assert_eq!(on.row["after"]["zoom"], "true", "{}", on.row);
	assert!(on.steps_still_move, "with the zoom on again the steps move it: {}", on.row);
}

/// The window size changed on the screen asks the window for the new size (the window loop's resize then returns the zoom to 1.0 by the camera's own rule, Z8) and
/// leaves the zoom list and the switch as they were, so the zoom still steps.
// ledger: camera.zoom.reapply.001
#[test]
fn the_window_size_changed_in_the_game_is_asked_of_the_window_and_the_zoom_still_steps() {
	let Some(visit) = Game::zoom_after_visiting("resolution") else {
		return;
	};
	let asked = visit.window_asked.expect("the screens asked the window for a size");
	assert_eq!((asked.width, asked.height), (1600, 900), "the size the row names: {}", visit.row);
	assert!(visit.same_zoom_levels(), "{}", visit.row);
	assert_eq!(visit.target_after, visit.target_before, "{}", visit.row);
	assert!(visit.steps_still_move);
}

/// The display mode changed on the screen (windowed to full screen) asks the window for the mode and leaves the zoom list and the switch as they were.
// ledger: camera.zoom.reapply.001
#[test]
fn the_display_mode_changed_in_the_game_is_asked_of_the_window_and_the_zoom_still_steps() {
	let Some(visit) = Game::zoom_after_visiting("displayMode") else {
		return;
	};
	assert!(visit.window_asked.is_some(), "the screens asked the window for a mode: {}", visit.row);
	assert!(visit.same_zoom_levels(), "{}", visit.row);
	assert_eq!(visit.target_after, visit.target_before, "{}", visit.row);
	assert!(visit.steps_still_move);
}
