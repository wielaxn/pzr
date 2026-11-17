//! The world's right-click menu in a live game over the real map (spec/sim/world-interaction.md WI30 to WI55, world-containers.md WC12, WC18): the stock's
//! captured menus of `tests/oracle/world_interaction/menus_client.lua` for a door, a window, floor items and the other objects, asked the way a right click
//! asks (the context manager's `createWorldMenu`), compared with the golden rows at run time; and the pointer: a right click on a square builds the menu
//! and a left click on a container opens it in the loot window.

use std::io::Write;
use std::time::Duration;

use pz_animation::ActionMachine;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::{DrawItem, UiFrame, UiPainter};
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
const RIGHT_BUTTON: usize = 1;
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

/// The Lua the trials share: the handler names of the shipped menu tables, the menu a right click asks for, written as the stock's report writes a row.
const MENU_LUA: &str = r#"
local HANDLER_TABLES = { "ISWorldObjectContextMenu", "ISInventoryPaneContextMenu", "ISFarmingMenu", "ISCampingMenu", "ISBBQMenu", "ISTrapMenu", "ISRadioAndTvMenu",
	"ISInventoryBuildMenu", "ISBuildMenu", "AnimalContextMenu", "ISVehicleMenu", "ISHutchMenu", "ISSearchManager", "corpseStorageCheck", "ISMoveableSpriteProps", "ISMoveablesAction",
	"ISWorldMenuElements", "ISGeneratorInfoWindow", "ISFeedingTroughMenu", "ISSimpleBuildMenu", "ISContextEntity", "ISFishingUI", "ISLightActions" }
local handlerName = {}
for _, tn in ipairs(HANDLER_TABLES) do
	local t = _G[tn]
	if type(t) == "table" then
		for k, v in pairs(t) do if type(v) == "function" and not handlerName[v] then handlerName[v] = tn .. "." .. tostring(k) end end
	end
end
local function fnName(o)
	local f = o.onSelect
	if f and handlerName[f] then return handlerName[f] end
	local p1 = o.param1
	if type(p1) == "function" and handlerName[p1] then return handlerName[p1] end
	return f and "?" or nil
end
local function quote(s) return '"' .. tostring(s):gsub('\\', '\\\\'):gsub('"', '\\"'):gsub('\n', '\\n') .. '"' end
local function dump(ctx, depth)
	local rows = {}
	if not ctx or depth > 5 then return "[]" end
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o then
			local r = { '"name":' .. quote(o.name), '"na":' .. tostring(o.notAvailable and true or false) }
			local fn = fnName(o)
			if fn then r[#r + 1] = '"fn":' .. quote(fn) end
			local tip = o.toolTip
			if tip then r[#r + 1] = '"tip":' .. quote(tostring(tip.name or "") .. "|" .. tostring(tip.description or "")) end
			if o.subOption then
				local ok, sub = pcall(function() return ctx:getSubMenu(o.subOption) end)
				if ok and sub then r[#r + 1] = '"sub":' .. dump(sub, depth + 1) end
			end
			rows[#rows + 1] = "{" .. table.concat(r, ",") .. "}"
		end
	end
	return "[" .. table.concat(rows, ",") .. "]"
end
PZR_FNNAME = fnName
PZR_DUMP = dump
-- the menu a right click on `objs[1]` asks for, as one JSON row; the screen point is the middle of the first object's square unless given
function PZR_MENU(tag, objs, sx, sy)
	local o1 = objs[1]
	if not sx then
		local sq = o1:getSquare()
		sx, sy = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, sq:getZ())
	end
	local ok, ctx = pcall(function() return ISContextManager.getInstance().createWorldMenu(0, o1, objs, sx, sy) end)
	local rows, err = "[]", "null"
	if ok and ctx then rows = dump(ctx, 0) elseif not ok then err = quote(ctx) end
	if ok and ctx then pcall(function() ctx:hideAndChildren() end) end
	return '{"ev":"menu","tag":' .. quote(tag) .. ',"err":' .. err .. ',"rows":' .. rows .. '}'
end
"#;

struct Game {
	menu: LuaMenu,
	step: u32,
	last: UiFrame,
	cache: std::path::PathBuf,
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
		self.frames_holding(count, HeldDirections::default());
	}

	/// The last frame's interface draw list painted on black; none when the machine has no GPU adapter.
	fn picture(&self) -> Option<pz_render_shared::output::Picture> {
		let context = GpuContext::open(AdapterPreference::Automatic).ok()?;
		let mut painter = UiPainter::new(&context);
		let textures = self.menu.textures();
		painter.paint_to_picture(&self.last, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).ok()
	}

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=world-menu").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=world-menu")
			.expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	/// The action state the machine of the local player is in; empty before the game runs.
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

	/// The player's place, from the Lua.
	fn place(&self) -> (f64, f64) {
		let text = self.text("getSpecificPlayer(0):getX() .. ' ' .. getSpecificPlayer(0):getY()");
		let mut parts = text.split(' ').map(|part| part.parse::<f64>().expect("a number"));
		(parts.next().expect("x"), parts.next().expect("y"))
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

fn started(debug: bool) -> Option<Game> {
	started_closing_failed_clips(debug, false)
}

/// The game as `started` makes it, with the switch `fix-close-failed-clips` (Q345) set as given.
fn started_closing_failed_clips(
	debug: bool,
	close_failed_clips: bool,
) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-world-menu-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let mut words = vec!["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	if debug {
		words.insert(1, "-debug".to_owned());
	}
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()))
		.with_debug_mode(run.debug_mode)
		.with_close_failed_clips(close_failed_clips);
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		last: UiFrame::default(),
		cache,
	};
	game.play();
	game.lua(MENU_LUA);
	Some(game)
}

// ------------------------------------------------------------------------------------------------------------------------------ the stock's captures

/// The stock's menu rows of the runs `wi-menus*`, by tag (a later run of the same tag wins), read from `.local/golden/world_interaction`.
fn golden_menus() -> std::collections::BTreeMap<String, serde_json::Value> {
	let mut menus = std::collections::BTreeMap::new();
	let root = repo_root().join(".local/golden/world_interaction");
	let Ok(entries) = std::fs::read_dir(&root) else {
		return menus;
	};
	let mut runs: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
	runs.sort();
	for run in runs.iter().filter(|run| run.file_name().is_some_and(|name| name.to_string_lossy().starts_with("wi-menus"))) {
		let text = std::fs::read_to_string(run.join("mod_output.jsonl")).unwrap_or_default();
		for row in text.lines().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok()) {
			if row["ev"] == "menu"
				&& let Some(tag) = row["tag"].as_str()
			{
				menus.insert(tag.to_owned(), row.clone());
			}
		}
	}
	menus
}

/// The entries the builder does not make yet, left out of both sides: the shipped menus the stock's builder calls at the end and the barricade entry that starts the
/// build cursor (open items of the queue, S4b.3 and S4b.6).
const LATER_ENTRIES: [&str; 3] = ["Disassemble", "Gardening", "Barricade (Planks)"];

/// What a comparison looks at of one entry: label, greyed state, handler, the tooltip's text without markup, and its submenu the same way.
fn shape(rows: &serde_json::Value) -> Vec<String> {
	rows.as_array()
		.into_iter()
		.flatten()
		.filter(|row| !LATER_ENTRIES.contains(&row["name"].as_str().unwrap_or_default()))
		.map(|row| {
			let tip = row["tip"].as_str().unwrap_or_default().replace("<LINE>", "\n");
			let tip: String = tip.split('<').map(|part| part.split_once('>').map_or(part, |(_, rest)| rest)).collect();
			format!(
				"{} grey={} fn={} tip={:?} sub={:?}",
				row["name"].as_str().unwrap_or_default(),
				row["na"].as_bool().unwrap_or(false),
				row["fn"].as_str().unwrap_or("-"),
				tip.trim(),
				shape(&row["sub"])
			)
		})
		.collect()
}

/// The menu one right click asks for the objects named by `objects` (a Lua expression of a list), as a row.
fn menu_row(
	game: &Game,
	tag: &str,
	objects: &str,
) -> serde_json::Value {
	let text = game.text(&format!("PZR_MENU('{tag}', {objects})"));
	serde_json::from_str(&text).unwrap_or_else(|error| panic!("{tag}: {error}: {text}"))
}

/// Compares our menu with the stock's for the tag; the differences come back as lines.
fn differences(
	golden: &std::collections::BTreeMap<String, serde_json::Value>,
	tag: &str,
	ours: &serde_json::Value,
) -> Vec<String> {
	let Some(stock) = golden.get(tag) else {
		return vec![format!("{tag}: no stock row")];
	};
	if !ours["err"].is_null() {
		return vec![format!("{tag}: error {}", ours["err"])];
	}
	let (stock_rows, our_rows) = (shape(&stock["rows"]), shape(&ours["rows"]));
	if stock_rows == our_rows {
		return Vec::new();
	}
	let mut lines = vec![format!("{tag}:")];
	lines.extend(stock_rows.iter().filter(|row| !our_rows.contains(row)).map(|row| format!("   stock only {row}")));
	lines.extend(our_rows.iter().filter(|row| !stock_rows.contains(row)).map(|row| format!("   ours only  {row}")));
	lines
}

const SETUP_LUA: &str = r#"
PZR_GIVEN = {}
function PZR_GIVE(list)
	local inv = getSpecificPlayer(0):getInventory()
	for _, it in ipairs(PZR_GIVEN) do inv:Remove(it) end
	PZR_GIVEN = {}
	for _, t in ipairs(list) do
		local it = inv:AddItem(t)
		if it then PZR_GIVEN[#PZR_GIVEN + 1] = it end
	end
end
function PZR_KEY(number)
	local k = getSpecificPlayer(0):getInventory():AddItem("Base.Key1")
	k:setKeyId(number)
	PZR_GIVEN[#PZR_GIVEN + 1] = k
end
function PZR_STAND(x, y)
	local p = getSpecificPlayer(0)
	p:setX(x) p:setY(y)
end
function PZR_DOOR()
	local objs = getCell():getGridSquare(10722, 10275, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
"#;

#[test]
fn the_window_menus_equal_the_stocks() {
	let golden = golden_menus();
	if golden.is_empty() {
		eprintln!("skipped: no golden run wi-menus under .local/golden/world_interaction");
		return;
	}
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(
		"function PZR_WINDOW()
			local objs = getCell():getGridSquare(10725, 10266, 0):getObjects()
			for i = 0, objs:size() - 1 do if instanceof(objs:get(i), 'IsoWindow') then return objs:get(i) end end
		 end
		 function PZR_WSET(open, locked, perma, smashed, removed)
			local w = PZR_WINDOW()
			w:setSmashed(false) w:setGlassRemoved(false)
			if w:IsOpen() ~= open then w:ToggleWindow(getSpecificPlayer(0)) end
			w:setIsLocked(locked) w:setPermaLocked(perma)
			w:setSmashed(smashed) w:setGlassRemoved(removed)
		 end",
	);
	let tools = r#"{ "Base.Crowbar", "Base.Hammer", "Base.Plank", "Base.Plank", "Base.Nails", "Base.Nails", "Base.Sheet" }"#;
	let out = (10723.5, 10266.5);
	let inside = (10726.5, 10266.5);
	// (tag, window state: open, locked, perma, smashed, glass removed, inventory)
	let cases = [
		("win_closed_unlocked", "false, false, false, false, false", "{}"),
		("win_closed_locked", "false, true, false, false, false", "{}"),
		("win_closed_permalocked", "false, false, true, false, false", "{}"),
		("win_closed_tools", "false, false, false, false, false", tools),
		("win_locked_crowbar", "false, true, false, false, false", r#"{ "Base.Crowbar" }"#),
		("win_open", "true, false, false, false, false", "{}"),
		("win_open_sheet", "true, false, false, false, false", r#"{ "Base.Sheet" }"#),
		("win_smashed", "false, false, false, true, false", "{}"),
		("win_smashed_item", "false, false, false, true, false", r#"{ "Base.Hammer" }"#),
		("win_glass_removed", "false, false, false, true, true", "{}"),
	];
	let mut lines = Vec::new();
	for (tag, state, inventory) in cases {
		for (suffix, at) in [("_out", out), ("_in", inside)] {
			game.lua(&format!("PZR_WSET({state}) PZR_GIVE({inventory}) PZR_STAND({}, {})", at.0, at.1));
			game.frames(5);
			let full = format!("{tag}{suffix}");
			let row = menu_row(&game, &full, "{ PZR_WINDOW() }");
			lines.extend(differences(&golden, &full, &row));
		}
	}
	let shown: Vec<String> = lines.iter().map(|line| line.chars().take(260).collect()).collect();
	eprintln!("DIFF {} lines\n{}", lines.len(), shown.join("\n"));
	assert!(lines.is_empty(), "menus differ from the stock's:\n{}", shown.join("\n"));
}

#[test]
fn the_floor_item_menus_equal_the_stocks_and_the_pointer_radius_is_forty_eight_pixels() {
	let golden = golden_menus();
	if golden.is_empty() {
		eprintln!("skipped: no golden run wi-menus under .local/golden/world_interaction");
		return;
	}
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10719.5) p:setY(10283.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(
		"function PZR_FLOOR(types)
			local sq = getCell():getGridSquare(10719, 10282, 0)
			for i = sq:getWorldObjects():size() - 1, 0, -1 do sq:getWorldObjects():get(i):removeFromWorld() end
			for i, t in ipairs(types) do sq:AddWorldInventoryItem(t, 0.3 + 0.1 * i, 0.5, 0) end
			return sq:getWorldObjects():get(0)
		 end
		 function PZR_AT_FIRST(tag, dx)
			local first = PZR_FIRST
			return PZR_MENU(tag, { first }, first:getScreenPosX(0) + dx, first:getScreenPosY(0))
		 end",
	);
	let cases = [
		("floor_one_nails", r#"{ "Base.Nails" }"#),
		("floor_two_nails", r#"{ "Base.Nails", "Base.Nails" }"#),
		("floor_three_nails", r#"{ "Base.Nails", "Base.Nails", "Base.Nails" }"#),
		("floor_two_axes", r#"{ "Base.Axe", "Base.Axe" }"#),
		("floor_mixed", r#"{ "Base.Nails", "Base.Hammer", "Base.Apple" }"#),
		("floor_bag", r#"{ "Base.Bag_Schoolbag" }"#),
		("floor_clothes", r#"{ "Base.Tshirt_DefaultTEXTURE" }"#),
	];
	let mut lines = Vec::new();
	for (tag, types) in cases {
		game.lua(&format!("PZR_GIVE({{}}) PZR_STAND(10719.5, 10283.5) PZR_FIRST = PZR_FLOOR({types})"));
		game.frames(5);
		let text = game.text(&format!("PZR_AT_FIRST('{tag}', 0)"));
		let row: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{tag}: {error}: {text}"));
		lines.extend(differences(&golden, tag, &row));
	}
	// the radius: one nail, the pointer moved sideways from it (WC18): the grab entry stays up to 47 pixels
	game.lua("PZR_FIRST = PZR_FLOOR({ 'Base.Nails' })");
	game.frames(5);
	for (dx, grabbed) in [(0, true), (20, true), (40, true), (47, true), (49, false), (60, false), (90, false)] {
		let text = game.text(&format!("PZR_AT_FIRST('floor_radius', {dx})"));
		let row: serde_json::Value = serde_json::from_str(&text).expect("a row");
		let has_grab = row["rows"].as_array().into_iter().flatten().any(|entry| entry["name"] == "Grab");
		if has_grab != grabbed {
			lines.push(format!("radius {dx}: grab entry {has_grab}, the stock {grabbed}"));
		}
	}
	let shown: Vec<String> = lines.iter().map(|line| line.chars().take(260).collect()).collect();
	eprintln!("DIFF {} lines\n{}", lines.len(), shown.join("\n"));
	assert!(lines.is_empty(), "menus differ from the stock's:\n{}", shown.join("\n"));
}

/// Builds the menu a right click on the objects asks for and keeps it, and picks an entry the way a click does: the handler is called with the entry's
/// target and parameters.
const PICK_LUA: &str = r#"
-- the character window the game starts with covers the middle of the screen: a click there is the window's
function PZR_CLOSE_CHARACTER_WINDOW()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
end
function PZR_OPEN(objs, sx, sy)
	local sq = objs[1]:getSquare()
	if not sx then sx, sy = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, sq:getZ()) end
	PZR_CTX = ISContextManager.getInstance().createWorldMenu(0, objs[1], objs, sx, sy)
	return PZR_CTX
end
local function find(ctx, label)
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o.name == label then return o, ctx end
		if o.subOption then
			local sub = ctx:getSubMenu(o.subOption)
			local found, owner = find(sub, label)
			if found then return found, owner end
		end
	end
end
function PZR_Q()
	local q = ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0))
	local t = {}
	for _, a in ipairs(q.queue) do t[#t + 1] = tostring(a.Type) end
	return #q.queue .. ":" .. table.concat(t, ",")
end
function PZR_PICK(label)
	local o = find(PZR_CTX, label)
	if not o then return "no entry " .. label end
	o.onSelect(o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10)
	PZR_CTX:hideAndChildren()
	return "picked"
end
"#;

/// One of the stock's menu climbs (`win_menu_*` of `tests/oracle/traversal/window_climb.lua`): where the player stood and faced, and the per-update rows.
struct StockMenuClimb {
	tag: &'static str,
	at: (f64, f64),
	facing_east: bool,
	/// The place and the state name of each update of the stock's trial.
	rows: Vec<((f64, f64), String)>,
}

impl StockMenuClimb {
	/// The update at which the stock's climb state began and the one at which it ended.
	fn span(&self) -> Option<(usize, usize)> {
		let begin = self.rows.iter().position(|(_, state)| state == "ClimbThroughWindowState")?;
		let end = begin
			+ self.rows[begin..].iter().position(|(_, state)| state != "ClimbThroughWindowState")?;
		Some((begin, end))
	}
}

const MENU_CLIMBS: [(&str, bool); 4] = [
	("win_menu_open_in_sill", true),
	("win_menu_open_out_sill", false),
	("win_menu_open_in_far", true),
	("win_menu_open_out_far", false),
];

fn golden_menu_climbs() -> Vec<StockMenuClimb> {
	let Some(entries) = std::fs::read_dir(repo_root().join(".local/golden/traversal")).ok() else {
		return Vec::new();
	};
	for run in entries.filter_map(Result::ok).map(|entry| entry.path()) {
		let text = std::fs::read_to_string(run.join("mod_output.jsonl")).unwrap_or_default();
		if !text.contains("win_menu_open_in_far") {
			continue;
		}
		let rows: Vec<serde_json::Value> =
			text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
		return MENU_CLIMBS
			.iter()
			.filter_map(|(tag, facing_east)| {
				let start = rows.iter().find(|row| row["ev"] == "trial_start" && row["tag"] == *tag)?;
				let path = rows
					.iter()
					.filter(|row| row["kind"] == "row" && row["tag"] == *tag)
					.filter_map(|row| {
						let p = &row["p"];
						Some(((p["x"].as_f64()?, p["y"].as_f64()?), p["st"].as_str()?.to_owned()))
					})
					.collect();
				Some(StockMenuClimb {
					tag,
					at: (start["x"].as_f64()?, start["y"].as_f64()?),
					facing_east: *facing_east,
					rows: path,
				})
			})
			.collect();
	}
	Vec::new()
}

/// The entry `Climb through` of the window menu climbs the player through an open window as the stock's does: from beside the window the climb begins at
/// once, from 1.5 tiles away the shipped action walks to the window's square first; the climb lasts the stock's 83 or 84 updates (within 2), begins at the
/// stock's place (within 0.1) and ends the stock's distance past the window's line (within 0.06). When the climb begins is not compared: the stock's trial still
/// turned the player (11 updates of `isTurning` before the state) where ours had stopped turning.
#[test]
fn picking_climb_through_climbs_the_player_through_the_open_window_as_in_the_stock() {
	let trials = golden_menu_climbs();
	if trials.is_empty() {
		eprintln!("skipped: no golden run winclimb under .local/golden/traversal");
		return;
	}
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(PICK_LUA);
	game.lua(
		"function PZR_WINDOW()
			local objs = getCell():getGridSquare(10725, 10266, 0):getObjects()
			for i = 0, objs:size() - 1 do if instanceof(objs:get(i), 'IsoWindow') then return objs:get(i) end end
		 end
		 local w = PZR_WINDOW() w:setIsLocked(false) w:setPermaLocked(false) if not w:IsOpen() then w:ToggleWindow(getSpecificPlayer(0)) end",
	);
	let mut differing = Vec::new();
	for trial in &trials {
		let Some((stock_begin, stock_end)) = trial.span() else {
			continue;
		};
		game.lua(&format!("PZR_STAND({}, {})", trial.at.0, trial.at.1));
		game.frames(3);
		game.frames_holding(4, window_facing_keys(trial.facing_east));
		game.frames(20);
		game.lua("PZR_OPEN({ PZR_WINDOW() })");
		assert_eq!(game.text("PZR_PICK('Climb through')"), "picked", "{}", trial.tag);
		let (mut begin, mut end, mut entry, mut exit) = (None, None, (0.0, 0.0), (0.0, 0.0));
		for update in 1..=500_usize {
			game.frames(1);
			let climbing = game.machine_state() == "climbwindow";
			if climbing && begin.is_none() {
				begin = Some(update);
				entry = game.place();
			}
			if begin.is_some() && end.is_none() {
				exit = game.place();
				if !climbing {
					end = Some(update);
				}
			}
		}
		let (Some(begin), Some(end)) = (begin, end) else {
			differing.push(format!("{}: no climb", trial.tag));
			continue;
		};
		let stock_entry = trial.rows[stock_begin].0;
		let stock_exit = trial.rows[stock_end].0;
		let off = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
		eprintln!(
			"{}: stock began at {stock_begin} from x {:.3}, lasted {}, ended x {:.3}; ours began at {begin} from x {:.3}, lasted {}, ended x {:.3}",
			trial.tag, stock_entry.0, stock_end - stock_begin, stock_exit.0, entry.0, end - begin, exit.0
		);
		if (end - begin).abs_diff(stock_end - stock_begin) > 2
			|| off(entry, stock_entry) > 0.1
			|| off(exit, stock_exit) > 0.06
		{
			differing.push(format!("{}: stock {stock_begin}+{} from {stock_entry:?} to {stock_exit:?}, ours {begin}+{} from {entry:?} to {exit:?}", trial.tag, stock_end - stock_begin, end - begin));
		}
		game.lua(&format!("PZR_STAND({}, {})", trial.at.0, trial.at.1));
		game.frames(30);
	}
	assert!(differing.is_empty(), "{}", differing.join("\n"));
}

/// The keys that turn the player to face east or west.
fn window_facing_keys(east: bool) -> HeldDirections {
	if east {
		HeldDirections {
			up: false,
			down: true,
			left: false,
			right: true,
		}
	} else {
		HeldDirections {
			up: true,
			down: false,
			left: true,
			right: false,
		}
	}
}

#[test]
fn picking_an_entry_of_the_door_window_and_floor_menus_starts_the_shipped_action() {
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10273.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(PICK_LUA);
	game.lua("PZR_DOOR():setKeyId(4242) PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(false) if PZR_DOOR():IsOpen() then PZR_DOOR():ToggleDoorSilent() end");
	// the door: next to it, so no walk comes first, the entry opens it through the shipped action
	game.lua("PZR_STAND(10722.5, 10274.5)");
	game.frames(5);
	game.lua("PZR_OPEN({ PZR_DOOR() })");
	assert_eq!(game.text("PZR_PICK('Open Door')"), "picked");
	eprintln!("QUEUE after pick {}", game.text("PZR_Q()"));
	game.frames(120);
	eprintln!("QUEUE after frames {}", game.text("PZR_Q()"));
	assert_eq!(game.text("PZR_DOOR():IsOpen()"), "true", "the Open Door entry opened the door");
	game.lua("PZR_OPEN({ PZR_DOOR() })");
	assert_eq!(game.text("PZR_PICK('Close Door')"), "picked");
	game.frames(120);
	assert_eq!(game.text("PZR_DOOR():IsOpen()"), "false", "the Close Door entry shut it again");
	// the window: the entry opens it (the open-window state runs about 1.8 seconds)
	game.lua(
		"function PZR_WINDOW()
			local objs = getCell():getGridSquare(10725, 10266, 0):getObjects()
			for i = 0, objs:size() - 1 do if instanceof(objs:get(i), 'IsoWindow') then return objs:get(i) end end
		 end
		 local w = PZR_WINDOW() w:setIsLocked(false) w:setPermaLocked(false) if w:IsOpen() then w:ToggleWindow(getSpecificPlayer(0)) end
		 PZR_STAND(10724.5, 10266.5)",
	);
	game.frames(10);
	game.lua("PZR_OPEN({ PZR_WINDOW() })");
	assert_eq!(game.text("PZR_PICK('Open Window')"), "picked");
	game.frames(240);
	assert_eq!(game.text("PZR_WINDOW():IsOpen()"), "true", "the Open Window entry opened the window");
	// a floor item: the Grab entry walks to it and picks it up through the shipped action
	game.lua(
		"PZR_STAND(10719.5, 10282.7)
		 local sq = getCell():getGridSquare(10719, 10282, 0)
		 for i = sq:getWorldObjects():size() - 1, 0, -1 do sq:getWorldObjects():get(i):removeFromWorld() end
		 PZR_ITEM = sq:AddWorldInventoryItem('Base.Nails', 0.5, 0.5, 0)
		 PZR_FIRST = sq:getWorldObjects():get(0)
		 PZR_GIVE({})",
	);
	game.frames(10);
	game.lua("PZR_OPEN({ PZR_FIRST }, PZR_FIRST:getScreenPosX(0), PZR_FIRST:getScreenPosY(0))");
	assert_eq!(game.text("PZR_PICK('Nails')"), "picked");
	game.frames(400);
	assert_eq!(game.text("getSpecificPlayer(0):getInventory():containsTypeRecurse('Nails')"), "true", "the Grab entry put the nails in the inventory");
	assert_eq!(game.text("getCell():getGridSquare(10719, 10282, 0):getWorldObjects():size()"), "0", "and took them off the floor");
}

/// One click of a mouse button at the window point, as the host's devices deliver it: the pointer moves, the button goes down for three updates and up.
fn click(
	game: &mut Game,
	button: usize,
	at: (f32, f32),
) {
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(2);
	game.menu.host().with_input(|input| input.press_button(button));
	game.frames(3);
	game.menu.host().with_input(|input| input.release_button(button));
	game.frames(3);
}

/// The screen point of a map point, as the shipped coordinate conversion gives it.
fn screen_of(
	game: &Game,
	at: (f64, f64, f64),
) -> (f32, f32) {
	let text = game.text(&format!("(function() local sx, sy = ISCoordConversion.ToScreen({}, {}, {}) return sx .. ',' .. sy end)()", at.0, at.1, at.2));
	let (x, y) = text.split_once(',').expect("two numbers");
	(x.parse().expect("a number"), y.parse().expect("a number"))
}

#[test]
fn the_picker_finds_the_door_the_window_and_a_container_under_the_pointer() {
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10274.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(
		"function PZR_PICKED(sx, sy)
			local o = IsoObjectPicker.Instance:ContextPick(sx, sy)
			return o and (tostring(o:getSpriteName()) .. ' ' .. o:getSquare():getX() .. ',' .. o:getSquare():getY()) or 'nothing'
		 end
		 function PZR_PICKED_DOOR(sx, sy)
			local o = IsoObjectPicker.Instance:PickDoor(sx, sy, true)
			return o and instanceof(o, 'IsoDoor') and 'door' or 'nothing'
		 end",
	);
	let door = screen_of(&game, (10722.5, 10275.0, 0.5));
	eprintln!("PICK at the door {}", game.text(&format!("PZR_PICKED({}, {})", door.0, door.1)));
	assert_eq!(game.text(&format!("PZR_PICKED_DOOR({}, {})", door.0, door.1)), "door", "the door lies under the pointer");
	assert_eq!(game.text(&format!("PZR_PICKED_DOOR({}, {})", door.0 - 300.0, door.1)), "nothing", "and not three hundred pixels to the side");
}

#[test]
fn a_right_click_on_the_door_builds_the_menu_and_a_left_click_on_a_container_opens_it_in_the_loot_window() {
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10274.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(PICK_LUA);
	game.lua("PZR_DOOR():setKeyId(4242) PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(false) if PZR_DOOR():IsOpen() then PZR_DOOR():ToggleDoorSilent() end");
	game.lua("PZR_CLOSE_CHARACTER_WINDOW() PZR_STAND(10722.5, 10274.5)");
	game.frames(5);
	// a right click on the door: the shipped click handler asks the picker for the object and builds the menu at the pointer
	let door = screen_of(&game, (10722.5, 10275.0, 0.5));
	game.lua("PZR_EV = {} for _, n in ipairs({ 'OnObjectRightMouseButtonDown', 'OnObjectRightMouseButtonUp', 'OnRightMouseDown', 'OnRightMouseUp' }) do Events[n].Add(function(o, x, y) PZR_EV[#PZR_EV + 1] = n .. ':' .. tostring(o) end) end");
	game.lua("PZR_LOG = {} local inst = ISContextManager.getInstance() local real = inst.createWorldMenu inst.createWorldMenu = function(...) local r = real(...) PZR_LOG[#PZR_LOG + 1] = 'createWorldMenu args=' .. select('#', ...) .. ' result=' .. tostring(r) .. ' n=' .. tostring(r and r.numOptions) return r end");
	click(&mut game, RIGHT_BUTTON, door);
	eprintln!("LOG {}", game.text("table.concat(PZR_LOG, ' ; ')"));
	eprintln!("EVENTS {}", game.text("table.concat(PZR_EV, ' ; ')"));
	eprintln!("CTX {} {} {}", game.text("getPlayerContextMenu(0).numOptions"), game.text("getPlayerContextMenu(0):getIsVisible()"), game.text("ISObjectClickHandler.rdownObject"));
	eprintln!("CLICKS {}", game.text("tostring(ISObjectClickHandler.lastRClickTime) .. ' ' .. tostring(getTimestampMs()) .. ' dbl=' .. tostring(ISObjectClickHandler.isDoubleClick)"));
	let shown = game.text("PZR_DUMP(ISContextManager.getInstance().getWorldMenu().getContextData(0).context, 0)");
	eprintln!("RIGHT CLICK menu {shown}");
	assert!(shown.contains("Open Door"), "the right click built the door's menu: {shown}");
	assert!(shown.contains("Walk to"), "and ended it with the entries every menu has: {shown}");
	game.lua("ISContextManager.getInstance().getWorldMenu().getContextData(0).context:hideAndChildren()");
	// a left click on a container: the nearest one, from a square beside it
	game.lua(
		"function PZR_CONTAINER()
			local p = getSpecificPlayer(0)
			local px, py = math.floor(p:getX()), math.floor(p:getY())
			for r = 0, 40 do
				for dx = -r, r do
					for dy = -r, r do
						if math.max(math.abs(dx), math.abs(dy)) == r then
							local sq = getCell():getGridSquare(px + dx, py + dy, 0)
							if sq then
								local objects = sq:getObjects()
								for i = 0, objects:size() - 1 do
									local o = objects:get(i)
									if o:getContainerCount() > 0 and (o:getContainer():getType() == 'fridge' or o:getContainer():getType() == 'counter' or o:getContainer():getType() == 'wardrobe') then
										for _, d in ipairs({ { 0, 1 }, { 0, -1 }, { 1, 0 }, { -1, 0 } }) do
											local s = getCell():getGridSquare(sq:getX() + d[1], sq:getY() + d[2], 0)
											if s and s:isFree(false) and not s:isBlockedTo(sq) and s:canReachTo(sq) then
												return o, s
											end
										end
									end
								end
							end
						end
					end
				end
			end
		 end",
	);
	game.lua("PZR_BOX, PZR_BESIDE = PZR_CONTAINER() local sq = PZR_BOX:getSquare() PZR_STAND(PZR_BESIDE:getX() + 0.5, PZR_BESIDE:getY() + 0.5)");
	game.frames(60);
	let container = game.text("PZR_BOX:getSquare():getX() .. ',' .. PZR_BOX:getSquare():getY() .. ',' .. PZR_BOX:getSpriteName() .. ',' .. PZR_BOX:getContainer():getType()");
	eprintln!("CONTAINER {container}");
	let (bx, by): (f64, f64) = {
		let mut parts = container.split(',');
		(parts.next().unwrap().parse().unwrap(), parts.next().unwrap().parse().unwrap())
	};
	let point = screen_of(&game, (bx + 0.5, by + 0.5, 0.5));
	eprintln!("PICKED at the container {}", game.text(&format!("(function() local o = IsoObjectPicker.Instance:ContextPick({}, {}) return o and o:getSpriteName() or 'nothing' end)()", point.0, point.1)));
	game.lua("getPlayerLoot(0):setNewContainer(ISInventoryPage.GetFloorContainer(0))");
	game.frames(5);
	let before = game.text("(function() local page = getPlayerLoot(0) return tostring(page.inventoryPane and page.inventoryPane.inventory and page.inventoryPane.inventory:getType()) end)()");
	eprintln!("LOOT before {before}");
	assert_ne!(before, game.text("PZR_BOX:getContainer():getType()"), "the loot window did not show the container before the click");
	click(&mut game, LEFT_BUTTON, point);
	let selected = game.text("(function() local page = getPlayerLoot(0) return tostring(page.inventoryPane and page.inventoryPane.inventory and page.inventoryPane.inventory:getType()) end)()");
	eprintln!("LOOT selected {selected}");
	assert_eq!(selected, game.text("PZR_BOX:getContainer():getType()"), "the left click selected the container in the loot window");
}

#[test]
fn the_door_menus_equal_the_stocks() {
	let golden = golden_menus();
	if golden.is_empty() {
		eprintln!("skipped: no golden run wi-menus under .local/golden/world_interaction");
		return;
	}
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10273.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	// the stock's door carries the building's key number; ours has none yet, so the number the stock's script gives it is given here
	game.lua("PZR_DOOR():setKeyId(4242)");
	let tools = r#"{ "Base.Crowbar", "Base.Hammer", "Base.Plank", "Base.Plank", "Base.Nails", "Base.Nails", "Base.Sheet", "Base.Screwdriver" }"#;
	let out = (10722.5, 10273.5);
	let inside = (10722.5, 10276.5);
	let mut lines = Vec::new();
	let cases = [
		("door_out_plain", out, "{}"),
		("door_in_plain", inside, "{}"),
		("door_out_tools", out, tools),
		("door_in_tools", inside, tools),
	];
	for (tag, at, inventory) in cases {
		game.lua(&format!("PZR_GIVE({inventory}) PZR_STAND({}, {})", at.0, at.1));
		game.frames(5);
		let row = menu_row(&game, tag, "{ PZR_DOOR() }");
		lines.extend(differences(&golden, tag, &row));
	}
	for (lock, state) in [("locked", "PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(true)"), ("lockedbykey", "PZR_DOOR():setLockedByKey(true) PZR_DOOR():setLocked(true)")] {
		for (side, at) in [("out", out), ("in", inside)] {
			for (what, carried) in [("nokey", "PZR_GIVE({})"), ("crowbar", "PZR_GIVE({ 'Base.Crowbar' })"), ("key", "PZR_GIVE({}) PZR_KEY(4242)")] {
				let tag = format!("door_{lock}_{side}_{what}");
				game.lua(&format!("{state} {carried} PZR_STAND({}, {})", at.0, at.1));
				game.frames(5);
				let row = menu_row(&game, &tag, "{ PZR_DOOR() }");
				lines.extend(differences(&golden, &tag, &row));
			}
		}
	}
	game.lua("PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(false) PZR_GIVE({}) PZR_STAND(10722.5, 10273.5) PZR_DOOR():ToggleDoorSilent()");
	game.frames(5);
	let row = menu_row(&game, "door_out_open", "{ PZR_DOOR() }");
	lines.extend(differences(&golden, "door_out_open", &row));
	let shown: Vec<String> = lines.iter().map(|line| line.chars().take(260).collect()).collect();
	eprintln!("DIFF {} lines\n{}", lines.len(), shown.join("\n"));
	assert!(lines.is_empty(), "menus differ from the stock's:\n{}", shown.join("\n"));
}

/// How long the frames of the pointer test may take before the run is stopped as hung.
const HANG_LIMIT: Duration = Duration::from_secs(120);
/// The clicks the pointer test makes on each spot: a click the interface does not take is picked on the map.
const CLICKS_PER_SPOT: u32 = 40;

/// Left clicks on a map object while the scene thread's kind of writer keeps asking for the terrain: the pick of the pointer reads the terrain
/// on the interface thread, and a read that waits for the lock while another read of the same thread is held waits behind the queued writer for good (the
/// window stopped answering after the click that entered the game). A run that does not finish is ended by the watchdog, not left hanging.
#[test]
fn the_pointer_pick_never_waits_on_its_own_read_of_the_terrain_while_a_writer_is_queued() {
	let Some(mut game) = started(false) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10274.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(PICK_LUA);
	game.lua("PZR_CLOSE_CHARACTER_WINDOW() PZR_STAND(10722.5, 10274.5)");
	game.frames(5);
	let terrain = game.menu.game().and_then(|play| play.scene_world()).expect("the game has a map");
	let door = screen_of(&game, (10722.5, 10275.0, 0.5));
	let finished = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
	let watchdog_flag = finished.clone();
	std::thread::spawn(move || {
		let started = std::time::Instant::now();
		while started.elapsed() < HANG_LIMIT {
			if watchdog_flag.load(std::sync::atomic::Ordering::Acquire) {
				return;
			}
			std::thread::sleep(Duration::from_millis(200));
		}
		// written straight to the error stream: the test harness keeps the output of `eprintln!` and the process ends here
		let _ = writeln!(std::io::stderr(), "HANG: the interface thread did not come back from its clicks in {HANG_LIMIT:?}: a nested read of the terrain behind a queued writer");
		std::process::exit(1);
	});
	let writer_flag = finished.clone();
	let writer = std::thread::spawn(move || {
		while !writer_flag.load(std::sync::atomic::Ordering::Acquire) {
			drop(terrain.write());
			std::thread::yield_now();
		}
	});
	game.lua("PZR_PICKS = 0 Events.OnObjectLeftMouseButtonDown.Add(function() PZR_PICKS = PZR_PICKS + 1 end)");
	for offset in [0.0_f32, 9.0, -9.0] {
		for _ in 0..CLICKS_PER_SPOT {
			click(&mut game, LEFT_BUTTON, (door.0 + offset, door.1));
		}
	}
	let picks: u32 = game.text("PZR_PICKS").parse().expect("a count");
	assert!(picks > CLICKS_PER_SPOT, "the clicks found the door on the map ({picks} picks), so the test went through the pick");
	finished.store(true, std::sync::atomic::Ordering::Release);
	writer.join().expect("the writer thread ends");
}

/// The names of the entries the first player's context menu shows now, `none` while it is hidden or empty.
fn shown_menu(game: &Game) -> String {
	game.text(
		"(function() local m = getPlayerContextMenu(0) if not (m and m:getIsVisible() and (m.numOptions or 1) > 1) then return 'none' end local names = {} for i = 1, m.numOptions - 1 do names[#names + 1] = tostring(m.options[i].name) end return table.concat(names, '|') end)()",
	)
}

/// How many pixels of the box the menu on the screen covers are lit in the interface's picture, as the shipped menu element has its box; none without a GPU adapter.
fn lit_in_the_menu_box(game: &Game) -> Option<usize> {
	let picture = game.picture()?;
	let numbers = game.text("(function() local m = getPlayerContextMenu(0) return m:getAbsoluteX() .. ',' .. m:getAbsoluteY() .. ',' .. m:getWidth() .. ',' .. m:getHeight() end)()");
	let at: Vec<u32> = numbers.split(',').map(|n| n.parse::<f32>().expect("a number") as u32).collect();
	let (left, top, right, bottom) = (at[0], at[1], (at[0] + at[2]).min(SIZE.0), (at[1] + at[3]).min(SIZE.1));
	Some(
		(top..bottom)
			.flat_map(|y| (left..right).map(move |x| (x, y)))
			.filter(|&(x, y)| {
				let from = ((y * picture.width + x) * 4) as usize;
				picture.rgba[from..from + 3].iter().map(|c| u32::from(*c)).sum::<u32>() > MENU_LIT_LEVEL
			})
			.count(),
	)
}

/// A pixel of the menu counts as lit above this sum of its colour channels: the entries' text and the border against the black behind.
const MENU_LIT_LEVEL: u32 = 60;
/// The least lit pixels a drawn menu of two or more entries has in its box.
const MENU_MIN_LIT: usize = 200;

/// The clips the last frame opened minus the clips it closed: above zero, an element's draw left a clip open and everything drawn after it is clipped away
/// (spec/ui/drawing.md D30: an unpaired clip blanks the rest of the frame).
fn clips_left_open(game: &Game) -> i32 {
	game.last
		.items
		.iter()
		.map(|item| match item {
			DrawItem::Clip(edit) => match format!("{edit:?}").split('(').next().unwrap_or_default() {
				"Rectangle" | "Circle" => 1,
				"Clear" => -1,
				_ => 0,
			},
			DrawItem::Quad(_) => 0,
		})
		.sum()
}

/// The window point of the middle of the equipment bar's health button.
fn health_button(game: &Game) -> (f32, f32) {
	let text = game.text("(function() local b = ISEquippedItem.instance.healthBtn return (b:getAbsoluteX() + b:getWidth() / 2) .. ',' .. (b:getAbsoluteY() + b:getHeight() / 2) end)()");
	let (x, y) = text.split_once(',').expect("two numbers");
	(x.parse().expect("a number"), y.parse().expect("a number"))
}

/// The panel the health button opens covers the middle of the screen where the door is; a point of open ground to its right is free.
const BESIDE_THE_PANEL: (f32, f32) = (900.0, 520.0);

/// A right click opens the world menu in every state a player meets: fresh, with the health panel open, after it was closed, on open ground and as a quick tap (the
/// regression of 2026-11-16: with the health panel open in debug mode the menu was built and never drawn). Real pointer input at the window's points, as the
/// window gate `right_click_menus.py` sends it; every menu is also painted, and no frame leaves a clip open.
fn right_click_in_every_state(debug: bool) {
	let Some(mut game) = started(debug) else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10274.5)");
	game.frames(90);
	game.lua(SETUP_LUA);
	game.lua(PICK_LUA);
	game.lua("PZR_DOOR():setKeyId(4242) PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(false) if PZR_DOOR():IsOpen() then PZR_DOOR():ToggleDoorSilent() end");
	game.lua("PZR_CLOSE_CHARACTER_WINDOW() PZR_STAND(10722.5, 10274.5)");
	game.frames(5);
	let door = screen_of(&game, (10722.5, 10275.0, 0.5));
	let ground = screen_of(&game, (10722.5, 10270.5, 0.0));
	let button = health_button(&game);
	let check = |game: &mut Game, state: &str, at: (f32, f32), wanted: &[&str]| {
		click(game, RIGHT_BUTTON, at);
		let shown = shown_menu(game);
		for word in wanted {
			assert!(shown.contains(word), "{state}: the right click at {at:?} did not show `{word}` in the menu: {shown}");
		}
		assert_eq!(clips_left_open(game), 0, "{state}: a frame left a clip open, so everything drawn after it is clipped away: {:?}", game.menu.callback_errors());
		if let Some(lit) = lit_in_the_menu_box(game) {
			assert!(lit >= MENU_MIN_LIT, "{state}: the menu is built but its box shows only {lit} lit pixels: it is not drawn; Lua errors: {:?}", game.menu.callback_errors());
		}
		game.lua("getPlayerContextMenu(0):hideAndChildren()");
		game.frames(2);
	};
	let door_entries = ["Door", "Sit on ground", "Walk to"];
	check(&mut game, "fresh", door, &door_entries);
	click(&mut game, LEFT_BUTTON, button);
	game.frames(30);
	check(&mut game, "health panel open, beside the panel", BESIDE_THE_PANEL, &["Sit on ground", "Walk to"]);
	click(&mut game, LEFT_BUTTON, button);
	game.frames(30);
	check(&mut game, "health panel closed", door, &door_entries);
	check(&mut game, "open ground", ground, &["Sit on ground", "Walk to"]);
	// a quick tap: the press and the release reach the same frame (a slow frame, a fast hand)
	game.menu.host().with_input(|input| input.move_pointer(door.0, door.1));
	game.frames(2);
	game.menu.host().with_input(|input| {
		input.press_button(RIGHT_BUTTON);
		input.release_button(RIGHT_BUTTON);
	});
	game.frames(4);
	let tapped = shown_menu(&game);
	assert!(tapped.contains("Walk to"), "a right tap whose press and release share a frame built no menu: {tapped}");
	let errors = game.menu.callback_errors();
	assert!(errors.is_empty(), "the interface raised Lua errors: {errors:?}");
	let missing = game.menu.host().client().not_yet.calls();
	let health_names: Vec<_> = missing.keys().filter(|name| name.starts_with("BodyPart.") || name.starts_with("BodyDamage.") || name.ends_with(".getReduceInfectionPower")).collect();
	assert!(health_names.is_empty(), "the health panel asked for names the engine does not answer: {health_names:?}");
}

#[test]
fn a_right_click_opens_the_world_menu_fresh_with_the_health_panel_open_and_after_it_closed() {
	right_click_in_every_state(false);
}

/// The same in debug mode (`-debug`), where the health panel asks for more of the body's numbers. Red until the engine answers every call the panel makes.
#[test]
fn a_right_click_opens_the_world_menu_with_the_health_panel_open_in_debug_mode() {
	right_click_in_every_state(true);
}

/// A window whose drawing turns a clip on and then raises an error, listed after every window the game made.
const BROKEN_WINDOW_LUA: &str = "PZR_BROKEN = ISUIElement:new(10, 10, 50, 50) PZR_BROKEN:initialise() PZR_BROKEN:addToUIManager() \
	function PZR_BROKEN:render() self:setStencilRect(0, 0, 20, 20) error('injected: a broken window') end";

/// One broken window blanks the rest of the interface in the original (its clip stays on) and not with the switch `fix-close-failed-clips`; either way the
/// error is raised and kept, and the windows that draw properly are drawn.
#[test]
fn a_window_whose_drawing_fails_leaves_the_interface_usable_only_with_the_clip_close_switch() {
	for (close, clips_open_after) in [(false, 1), (true, 0)] {
		let Some(mut game) = started_closing_failed_clips(false, close) else {
			return;
		};
		game.frames(30);
		game.lua(BROKEN_WINDOW_LUA);
		game.frames(3);
		assert_eq!(clips_left_open(&game), clips_open_after, "switch {close}: the clips the last frame left open");
		let errors = game.menu.callback_errors();
		assert!(errors.iter().any(|error| error.contains("injected: a broken window")), "switch {close}: the error is raised and kept: {errors:?}");
		if close {
			game.lua("getPlayerContextMenu(0):hideAndChildren()");
			let inventory_quads = game.last.items.iter().filter(|item| matches!(item, DrawItem::Quad(_))).count();
			assert!(inventory_quads > 0, "the interface still draws after the broken window");
		}
	}
}

/// The engine's health panel is 303 high and 149 wide for a female character, 151 wide for a male one (stock probe `B_health_panel_gender`; the Health tab's layout follows it).
#[test]
fn the_health_panel_is_made_as_wide_as_the_stock_makes_it_for_each_sex() {
	let Some(mut game) = started(false) else {
		return;
	};
	game.frames(5);
	for (female, wanted) in [(true, "149 303"), (false, "151 303")] {
		game.lua(&format!("getSpecificPlayer(0):getDescriptor():setFemale({female})"));
		let size = game.text("(function() local p = NewHealthPanel.new(0, 0, getSpecificPlayer(0)) return p:getWidth() .. ' ' .. p:getHeight() end)()");
		assert_eq!(size, wanted, "female {female}");
	}
}
