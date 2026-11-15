//! Loot in a live game (spec: sim/loot-spawning.md LT1 to LT8, sim/loot-decay.md L1 to L13): a container is filled when its object is first seen and the
//! rest when it is first opened; the first fills of the stock's own (room kind, container kind) pairs follow the stock's distributions by the model
//! of `tests/oracle/sim/model_loot.py`; the shipped loot page lists the items.
//!
//! The games are the menu, the creation screens and a started new game of the real map and the shipped Lua, as in `loot_window.rs`.

use std::collections::BTreeMap;
use std::process::Command;
use std::time::Duration;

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
/// The first fills of each pair in the statistical test; the stock's own sampler made 1,000.
const FILLS_PER_PAIR: usize = 300;
/// The bags of each kind made in the bag test (the stock's probe made 150).
const BAGS_PER_KIND: usize = 150;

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

/// Lua helpers: a stand-in container of a kind on a square, one fill of it with the items counted and removed, and a census of the containers of the
/// objects round the player.
const HELPERS: &str = r#"
function PZR_STAND_IN(kind, x, y, z)
	local square = getCell():getGridSquare(x, y, z)
	if not square then return "no square" end
	PZR_BOX = ItemContainer.new(kind, square, nil)
	PZR_BOX:setSourceGrid(square)
	return "ok"
end
function PZR_FILL_ONCE()
	ItemPicker.fillContainer(PZR_BOX, getSpecificPlayer(0))
	local items, names = PZR_BOX:getItems(), {}
	for i = 0, items:size() - 1 do names[#names + 1] = items:get(i):getFullType() end
	PZR_BOX:removeAllItems()
	return table.concat(names, ",")
end
-- one bag of a list's own kind in a stand-in container: its items by full type, "-" when the kind is no bag
function PZR_BAG_KIND(name)
	Distributions[1].all.zzbox = { rolls = 1, items = { name, 100000 } }
	ItemPicker.Parse()
end
function PZR_BAG_ONCE()
	ItemPicker.fillContainer(PZR_BOX, getSpecificPlayer(0))
	local bag = PZR_BOX:getItems():size() > 0 and PZR_BOX:getItems():get(0) or nil
	local out = "-"
	if bag and bag:IsInventoryContainer() then
		local inner, names = bag:getInventory(), {}
		for i = 0, inner:getItems():size() - 1 do names[#names + 1] = inner:getItems():get(i):getFullType() end
		out = inner:getCapacity() .. ":" .. table.concat(names, ",")
	end
	PZR_BOX:removeAllItems()
	return out
end
function PZR_CENSUS(cx, cy, radius)
	local out = {}
	for x = cx - radius, cx + radius do
		for y = cy - radius, cy + radius do
			local square = getCell():getGridSquare(x, y, 0)
			if square then
				local objects = square:getObjects()
				for i = 0, objects:size() - 1 do
					local object = objects:get(i)
					for n = 0, object:getContainerCount() - 1 do
						local box = object:getContainerByIndex(n)
						out[#out + 1] = x .. "," .. y .. "," .. n .. "," .. box:getType() .. "," .. box:getItems():size() .. "," .. tostring(box:isExplored())
					end
				end
			end
		end
	end
	return table.concat(out, ";")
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
		self.menu.host().lua().exec(chunk, "=loot-fill").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=loot-fill")
			.expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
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
		self.menu.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(2);
		assert_eq!(self.menu.host().screen(), Screen::InGame);
	}

	/// Puts the played character at the square and lets the map make the chunks round it.
	fn stand_at(
		&mut self,
		x: f64,
		y: f64,
	) {
		self.lua(&format!("local p = getSpecificPlayer(0) p:setX({x}) p:setY({y})"));
		self.frames(60);
	}

	/// The simulation host the Lua classes run against.
	fn sim(&self) -> std::rc::Rc<pz_lua_api::sim_api::Host> {
		self.menu.host().client().sim_host.borrow().upgrade().expect("the simulation host")
	}

	/// Forgets what every room has used (the stock's sampler cleared the room's counters before each fill).
	fn clear_room_counters(&self) {
		self.sim()
			.world_mut()
			.expect("the world")
			.items_mut()
			.loot_book_mut()
			.counters_mut()
			.clear();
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
	let cache = std::env::temp_dir().join(format!("pz-loot-fill-{}", std::process::id()));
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
	game.lua(HELPERS);
	Some(game)
}

/// The pairs the stock's sampler filled (room kind, container kind, where, what the square holds), read from the stock's runs `loot_s1` and `loot_s2`.
fn stock_pairs() -> Vec<serde_json::Value> {
	let root = repo_root().join(".local/golden/sim");
	let mut pairs = Vec::new();
	for run_kind in ["loot_s1", "loot_s2"] {
		let Some(run) = std::fs::read_dir(root.join(run_kind)).ok().and_then(|runs| {
			runs.filter_map(Result::ok).map(|entry| entry.path()).find(|path| {
				path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("2026"))
			})
		}) else {
			continue;
		};
		let text = std::fs::read_to_string(run.join("out.jsonl")).unwrap_or_default();
		pairs.extend(
			text.lines()
				.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
				.filter(|row| row["kind"] == "pair"),
		);
	}
	pairs
}

#[test]
fn first_fills_of_the_stocks_room_and_container_pairs_follow_the_stocks_distributions() {
	let pairs = stock_pairs();
	if pairs.is_empty() {
		eprintln!("skipped: no stock sampler runs loot_s1 and loot_s2 under .local/golden/sim");
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	// The stock's tables as the engine reads them from the Lua of the install: 423 rooms, 1,940 container lists, 1,420 named lists, 264 bag lists.
	let tables = pz_lua_api::read_loot_tables(game.menu.host().lua()).expect("the tables are read");
	let container_lists: usize = tables.rooms.values().map(|room| room.containers.len()).sum();
	assert_eq!(
		(tables.rooms.len(), container_lists, tables.named.len(), tables.tops.len()),
		(423, 1940, 1420, 264)
	);
	let mut places: Vec<(i64, i64)> = pairs
		.iter()
		.map(|pair| (pair["x"].as_i64().unwrap_or(0), pair["y"].as_i64().unwrap_or(0)))
		.collect();
	places.sort_unstable();
	places.dedup();
	for (x, y) in &places {
		game.stand_at(*x as f64 + 0.5, *y as f64 + 0.5);
	}
	// The stock's world had no zombies (`Zombies` 6): the items that carry "more when no zombies" are doubled.
	game.lua(
		"getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()",
	);
	let fills = std::env::var("PZR_LOOT_FILLS")
		.ok()
		.and_then(|text| text.parse().ok())
		.unwrap_or(FILLS_PER_PAIR);
	let mut written = String::new();
	let mut skipped = 0;
	for pair in &pairs {
		let (room, kind) =
			(pair["room"].as_str().unwrap_or(""), pair["cont"].as_str().unwrap_or(""));
		let (x, y, z) = (
			pair["x"].as_i64().unwrap_or(0),
			pair["y"].as_i64().unwrap_or(0),
			pair["z"].as_i64().unwrap_or(0),
		);
		if game.text(&format!("PZR_STAND_IN('{kind}', {x}, {y}, {z})")) != "ok" {
			skipped += 1;
			continue;
		}
		let mut tally: BTreeMap<String, u64> = BTreeMap::new();
		for _ in 0..fills {
			game.clear_room_counters();
			let names = game.text("PZR_FILL_ONCE()");
			for name in names.split(',').filter(|name| !name.is_empty()) {
				*tally.entry(name.to_owned()).or_default() += 1;
			}
		}
		let record = serde_json::json!({
			"kind": "pair", "room": room, "cont": kind, "n": fills, "tally": tally, "hist": {},
			"cap": pair["cap"], "sprites": pair["sprites"], "zones": pair["zones"], "brooms": pair["brooms"],
			"x": x, "y": y, "z": z,
		});
		written.push_str(&record.to_string());
		written.push('\n');
	}
	assert_eq!(skipped, 0, "pairs whose square the map does not have");
	let out = std::env::temp_dir().join(format!("pz-loot-pairs-{}.jsonl", std::process::id()));
	std::fs::write(&out, written).expect("the pair records are written");
	let checker = repo_root().join("tests/oracle/loot/check_ours.py");
	let report = Command::new("python3").arg("-I").arg(&checker).arg(&out).output();
	let _ = std::fs::remove_file(&out);
	let report = match report {
		Ok(report) => report,
		Err(error) => {
			eprintln!("skipped the model check: python3 does not run ({error})");
			return;
		}
	};
	let text = String::from_utf8_lossy(&report.stdout).into_owned();
	eprintln!("{text}{}", String::from_utf8_lossy(&report.stderr));
	assert!(report.status.success(), "the first fills differ from the model:\n{text}");
}

/// What `PZR_CENSUS` lists: (x, y, index of the container in its object, kind, items, explored).
fn census(
	game: &Game,
	x: i64,
	y: i64,
	radius: i64,
) -> Vec<(i64, i64, i64, String, usize, bool)> {
	game.text(&format!("PZR_CENSUS({x}, {y}, {radius})"))
		.split(';')
		.filter(|row| !row.is_empty())
		.map(|row| {
			let cells: Vec<&str> = row.split(',').collect();
			(
				cells[0].parse().unwrap_or(0),
				cells[1].parse().unwrap_or(0),
				cells[2].parse().unwrap_or(0),
				cells[3].to_owned(),
				cells[4].parse().unwrap_or(0),
				cells[5] == "true",
			)
		})
		.collect()
}

#[test]
fn a_container_is_filled_when_its_object_is_first_seen_and_a_second_container_waits_for_the_first_open()
 {
	let Some(mut game) = started() else {
		return;
	};
	game.stand_at(10606.5, 10244.5);
	let first = census(&game, 10606, 10244, 40);
	assert!(first.len() > 100, "the town holds containers: {}", first.len());
	let explored_firsts = first.iter().filter(|row| row.2 == 0 && row.5).count();
	let firsts = first.iter().filter(|row| row.2 == 0).count();
	assert_eq!(
		explored_firsts, firsts,
		"every first container is explored when its object is first seen"
	);
	assert!(
		first.iter().filter(|row| row.2 > 0).all(|row| !row.5 && row.4 == 0),
		"a second container is not explored and holds nothing"
	);
	let with_items = first.iter().filter(|row| row.2 == 0 && row.4 > 0).count();
	assert!(with_items * 2 > firsts, "most first containers hold items: {with_items} of {firsts}");
	let explored_share = first.iter().filter(|row| row.5).count() as f64 / first.len() as f64;
	eprintln!(
		"containers {}, explored at first sight {explored_share:.3} (stock 312 of 328 = 0.951)",
		first.len()
	);
	// A container saved explored is not filled again by looking at it once more.
	let again = census(&game, 10606, 10244, 40);
	assert_eq!(first, again, "a second look changes nothing");
	// The first open fills a second container, by the same rules, and marks it explored.
	if let Some(second) = first.iter().find(|row| row.2 > 0) {
		let (x, y, n) = (second.0, second.1, second.2);
		let opened = game.text(&format!(
			"(function() local box = getCell():getGridSquare({x}, {y}, 0):getObjects():get(0) for i = 0, getCell():getGridSquare({x}, {y}, 0):getObjects():size() - 1 do \
			 local o = getCell():getGridSquare({x}, {y}, 0):getObjects():get(i) if o:getContainerCount() > {n} then box = o:getContainerByIndex({n}) break end end \
			 ItemPicker.fillContainer(box, getSpecificPlayer(0)) return box:isExplored() end)()"
		));
		assert_eq!(opened, "true", "the first open marks the second container explored");
	}
}

#[test]
fn a_script_that_clears_the_explored_flag_gets_a_fill_at_the_next_open_and_the_shipped_page_lists_real_items()
 {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("createPlayerData(0)");
	game.stand_at(10606.5, 10244.5);
	let loot = game.text(
		"(function() getPlayerLoot(0):refreshBackpacks() local n, boxes = 0, 0 for _, b in ipairs(getPlayerLoot(0).backpacks) do boxes = boxes + 1 \
		 n = n + b.inventory:getItems():size() end return boxes .. ' ' .. n end)()",
	);
	let mut counts = loot.split(' ').map(|n| n.parse::<usize>().unwrap_or(0));
	let (boxes, items) = (counts.next().unwrap_or(0), counts.next().unwrap_or(0));
	assert!(boxes > 1, "the page lists containers: {loot}");
	assert!(items > 0, "the shipped page lists real items: {loot}");
	let before = census(&game, 10606, 10244, 3);
	let Some(target) = before.iter().find(|row| row.2 == 0 && row.5) else {
		panic!("an explored container near the start: {before:?}");
	};
	let (x, y) = (target.0, target.1);
	game.lua(&format!(
		"PZR_EMPTY = getCell():getGridSquare({x}, {y}, 0):getObjects()
		 for i = 0, PZR_EMPTY:size() - 1 do local o = PZR_EMPTY:get(i) if o:getContainerCount() > 0 then PZR_CLEARED = o:getContainer() end end
		 PZR_CLEARED:removeAllItems() PZR_CLEARED:setExplored(false)"
	));
	assert_eq!(game.text("PZR_CLEARED:isExplored()"), "false");
	game.lua("ItemPicker.fillContainer(PZR_CLEARED, getSpecificPlayer(0))");
	assert_eq!(game.text("PZR_CLEARED:isExplored()"), "true");
}

/// The bags of the stock's tables: a bag a fill spawns is filled from the list of its own kind, the list rolled twice (loot-decay.md L18).
#[test]
fn a_bag_a_fill_spawns_holds_what_its_own_list_gives_rolled_twice() {
	let Some(mut game) = started() else {
		return;
	};
	let tables = pz_lua_api::read_loot_tables(game.menu.host().lua()).expect("the tables are read");
	game.stand_at(10597.5, 10240.5);
	game.lua(
		"getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()",
	);
	assert_eq!(game.text("PZR_STAND_IN('zzbox', 10597, 10240, 0)"), "ok");
	let mut kinds: Vec<&String> = tables.tops.keys().collect();
	kinds.sort();
	let mut written = String::new();
	let mut bags_checked = 0;
	for kind in kinds {
		game.lua(&format!("PZR_BAG_KIND('{kind}')"));
		let mut tally: BTreeMap<String, u64> = BTreeMap::new();
		let mut capacity = 0;
		let mut made = 0;
		for _ in 0..BAGS_PER_KIND {
			let one = game.text("PZR_BAG_ONCE()");
			let Some((cap, names)) = one.split_once(':') else {
				break;
			};
			capacity = cap.parse().unwrap_or(0);
			made += 1;
			for name in names.split(',').filter(|name| !name.is_empty()) {
				*tally.entry(name.to_owned()).or_default() += 1;
			}
		}
		if made == 0 {
			continue;
		}
		bags_checked += 1;
		let record = serde_json::json!({"kind": "bag", "bag": kind, "bags": made, "tally": tally, "cap": capacity});
		written.push_str(&record.to_string());
		written.push('\n');
	}
	assert!(bags_checked > 100, "the tables name more than 100 kinds of bag: {bags_checked}");
	let out = std::env::temp_dir().join(format!("pz-loot-bags-{}.jsonl", std::process::id()));
	std::fs::write(&out, written).expect("the bag records are written");
	let checker = repo_root().join("tests/oracle/loot/check_ours.py");
	let report = Command::new("python3").arg("-I").arg(&checker).arg("--bags").arg(&out).output();
	let _ = std::fs::remove_file(&out);
	let Ok(report) = report else {
		eprintln!("skipped the model check: python3 does not run");
		return;
	};
	let text = String::from_utf8_lossy(&report.stdout).into_owned();
	eprintln!("{text}{}", String::from_utf8_lossy(&report.stderr));
	assert!(report.status.success(), "the bag contents differ from the model:\n{text}");
}

/// The newest run of a stock probe under `.local/golden/sim`: the folder of its `out.jsonl`.
fn stock_run(kind: &str) -> Option<std::path::PathBuf> {
	let mut runs: Vec<std::path::PathBuf> =
		std::fs::read_dir(repo_root().join(".local/golden/sim").join(kind))
			.ok()?
			.filter_map(Result::ok)
			.map(|entry| entry.path())
			.filter(|path| {
				path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("2026"))
			})
			.collect();
	runs.sort();
	runs.pop()
}

fn stock_rows(run: &std::path::Path) -> Vec<serde_json::Value> {
	std::fs::read_to_string(run.join("out.jsonl"))
		.unwrap_or_default()
		.lines()
		.filter_map(|line| serde_json::from_str(line).ok())
		.collect()
}

const TYPE_OPTIONS: &str = r#"
PZR_TYPE_OPTIONS = {"OtherLootNew","FoodLootNew","WeaponLootNew","RangedWeaponLootNew","AmmoLootNew","CannedFoodLootNew","LiteratureLootNew","SurvivalGearsLootNew","MedicalLootNew","MechanicsLootNew","ClothingLootNew","ContainerLootNew","KeyLootNew","MediaLootNew","MementoLootNew","CookwareLootNew","MaterialLootNew","FarmingLootNew","ToolLootNew","SkillBookLoot","RecipeResourceLoot"}
function PZR_OPTION_SAVE()
	PZR_SAVED = {}
	for _, n in ipairs(PZR_TYPE_OPTIONS) do PZR_SAVED[n] = getSandboxOptions():getOptionByName(n):getValue() end
	for _, n in ipairs({"RollsMultiplier", "LootItemRemovalList", "MaximumDiminishedLoot", "DaysUntilMaximumDiminishedLoot", "ZombiePopLootEffect", "ZombieConfig.PopulationMultiplier", "Zombies", "RuralLooted"}) do
		PZR_SAVED[n] = getSandboxOptions():getOptionByName(n):getValue()
	end
	PZR_NIGHTS, PZR_TIME = getGameTime():getNightsSurvived(), getGameTime():getTimeOfDay()
end
function PZR_OPTION_RESTORE()
	for n, v in pairs(PZR_SAVED) do getSandboxOptions():getOptionByName(n):setValue(v) end
	getGameTime():setNightsSurvived(PZR_NIGHTS) getGameTime():setTimeOfDay(PZR_TIME)
	ItemPicker.InitSandboxLootSettings()
end
function PZR_OPT(name, value) getSandboxOptions():getOptionByName(name):setValue(value) end
"#;

/// Every item of the stock's tables has the multiplier the stock gives it when each loot option has its own value: the kind of an item (loot-decay.md L9).
#[test]
fn every_item_of_the_tables_has_the_loot_kind_multiplier_the_stock_gives_it() {
	let Some(run) = stock_run("loot_opt") else {
		eprintln!("skipped: no stock run loot_opt");
		return;
	};
	let rows = stock_rows(&run);
	let options: Vec<String> = rows
		.iter()
		.find(|row| row["kind"] == "typeopts")
		.and_then(|row| row["opts"].as_array().cloned())
		.unwrap_or_default()
		.iter()
		.filter_map(|name| name.as_str().map(str::to_owned))
		.collect();
	assert_eq!(options.len(), 21);
	let Some(game) = started() else {
		return;
	};
	game.lua(TYPE_OPTIONS);
	game.lua("PZR_OPTION_SAVE()");
	for (k, option) in options.iter().enumerate() {
		game.lua(&format!("PZR_OPT('{option}', {})", 0.05 + 0.1 * k as f64));
	}
	game.lua("ItemPicker.InitSandboxLootSettings()");
	let (mut compared, mut differing, mut unknown) = (0, Vec::new(), 0);
	for row in rows.iter().filter(|row| row["kind"] == "typemap") {
		for entry in row["rows"].as_array().cloned().unwrap_or_default() {
			let (name, stock) =
				(entry[0].as_str().unwrap_or(""), entry[1].as_f64().unwrap_or(-1.0));
			let ours: f64 =
				game.text(&format!("ItemPicker.getLootModifier('{name}')")).parse().unwrap_or(-2.0);
			if game.text(&format!("tostring(getScriptManager():FindItem('{name}') ~= nil)"))
				!= "true"
			{
				unknown += 1;
				continue;
			}
			compared += 1;
			if (ours - stock).abs() > 1e-4 {
				differing.push(format!("{name}: ours {ours} stock {stock}"));
			}
		}
	}
	game.lua("PZR_OPTION_RESTORE()");
	eprintln!(
		"loot kind multipliers: {compared} items compared, {} differing, {unknown} names that are no item",
		differing.len()
	);
	assert!(
		differing.is_empty(),
		"{} items differ:\n{}",
		differing.len(),
		differing.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
	);
	assert!(compared > 3200, "{compared}");
}

/// The option variants of the stock's probe `lo10_options.lua` that need no zombie density: the seven containers of each variant filled from the stock's
/// squares, checked by the model.
const VARIANTS: [(&str, &str); 14] = [
	("default", ""),
	("food2_other02", "PZR_OPT('FoodLootNew', 2.0) PZR_OPT('OtherLootNew', 0.2)"),
	("clothing0_tool3", "PZR_OPT('ClothingLootNew', 0) PZR_OPT('ToolLootNew', 3.0)"),
	("rolls2", "PZR_OPT('RollsMultiplier', 2.0)"),
	("rolls0p5", "PZR_OPT('RollsMultiplier', 0.5)"),
	("rolls1p5", "PZR_OPT('RollsMultiplier', 1.5)"),
	("removal", "PZR_OPT('LootItemRemovalList', 'Base.Socks_Ankle_White;Pillow;Base.Newspaper')"),
	("zombies_normal", "PZR_OPT('ZombieConfig.PopulationMultiplier', 1.0) PZR_OPT('Zombies', 4)"),
	(
		"zombies_none_enum",
		"PZR_OPT('Zombies', 6) PZR_OPT('ZombieConfig.PopulationMultiplier', 1.0)",
	),
	(
		"zombies_enum4_mult1",
		"PZR_OPT('Zombies', 4) PZR_OPT('ZombieConfig.PopulationMultiplier', 1.0)",
	),
	("age1000", "getGameTime():setNightsSurvived(1000)"),
	("age1000_rural2", "getGameTime():setNightsSurvived(1000) PZR_OPT('RuralLooted', 2.0)"),
	(
		"age3650_max100",
		"getGameTime():setNightsSurvived(3650) PZR_OPT('MaximumDiminishedLoot', 100) PZR_OPT('RuralLooted', 2.0)",
	),
	(
		"age1000_max100_days1000",
		"getGameTime():setNightsSurvived(1000) PZR_OPT('MaximumDiminishedLoot', 100) PZR_OPT('DaysUntilMaximumDiminishedLoot', 2000) PZR_OPT('RuralLooted', 2.0)",
	),
];
/// The fills of each (variant, container) pair.
const VARIANT_FILLS: usize = 600;

#[test]
fn first_fills_under_the_sandbox_options_follow_the_model() {
	let (Some(options_run), Some(sampler_run)) = (stock_run("loot_opt"), stock_run("loot_s1"))
	else {
		eprintln!("skipped: no stock runs loot_opt and loot_s1");
		return;
	};
	// The squares and what they hold are the sampler's: the two probes chose different squares for a room kind.
	let places: Vec<serde_json::Value> =
		stock_rows(&sampler_run).into_iter().filter(|row| row["kind"] == "pair").collect();
	let stock_pairs: Vec<serde_json::Value> = stock_rows(&options_run)
		.into_iter()
		.filter(|row| row["kind"] == "pair" && row["variant"] == "default")
		.collect();
	assert_eq!(stock_pairs.len(), 7);
	let Some(mut game) = started() else {
		return;
	};
	game.lua(TYPE_OPTIONS);
	// Frames run the game's own clock, so the player goes to the town once, before any variant sets the clock.
	game.stand_at(10606.5, 10244.5);
	game.lua("PZR_OPTION_SAVE() getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()");
	game.lua("PZR_OPTION_SAVE()");
	let mut written = String::new();
	for (name, setting) in VARIANTS {
		game.lua("PZR_OPTION_RESTORE()");
		game.lua(&format!("{setting} ItemPicker.InitSandboxLootSettings()"));
		for pair in &stock_pairs {
			let (room, kind) =
				(pair["room"].as_str().unwrap_or(""), pair["cont"].as_str().unwrap_or(""));
			let Some(place) =
				places.iter().find(|place| place["room"] == room && place["cont"] == kind)
			else {
				continue;
			};
			let (x, y, z) = (
				place["x"].as_i64().unwrap_or(0),
				place["y"].as_i64().unwrap_or(0),
				place["z"].as_i64().unwrap_or(0),
			);
			assert_eq!(game.text(&format!("PZR_STAND_IN('{kind}', {x}, {y}, {z})")), "ok");
			let mut tally: BTreeMap<String, u64> = BTreeMap::new();
			for _ in 0..VARIANT_FILLS {
				game.clear_room_counters();
				for item in game.text("PZR_FILL_ONCE()").split(',').filter(|item| !item.is_empty())
				{
					*tally.entry(item.to_owned()).or_default() += 1;
				}
			}
			let record = serde_json::json!({
				"kind": "pair", "variant": name, "room": room, "cont": kind, "n": VARIANT_FILLS, "tally": tally,
				"hist": {}, "cap": pair["cap"], "sprites": place["sprites"], "zones": place["zones"], "brooms": place["brooms"],
			});
			written.push_str(&record.to_string());
			written.push('\n');
		}
	}
	game.lua("PZR_OPTION_RESTORE()");
	let folder = std::env::temp_dir().join(format!("pz-loot-variants-{}", std::process::id()));
	std::fs::create_dir_all(&folder).expect("the folder");
	std::fs::write(folder.join("out.jsonl"), written).expect("the records are written");
	let report = Command::new("python3")
		.arg("-I")
		.arg(repo_root().join("tests/oracle/loot/check_ours.py"))
		.arg("--variants")
		.arg(&folder)
		.output();
	let _ = std::fs::remove_dir_all(&folder);
	let Ok(report) = report else {
		eprintln!("skipped the model check: python3 does not run");
		return;
	};
	let text = String::from_utf8_lossy(&report.stdout).into_owned();
	eprintln!("{text}{}", String::from_utf8_lossy(&report.stderr));
	assert!(report.status.success(), "the variants differ from the model:\n{text}");
}

#[test]
fn a_food_a_fill_makes_has_the_age_of_the_world_and_a_body_is_filled_at_the_first_open() {
	let Some(mut game) = started() else {
		return;
	};
	game.stand_at(10597.5, 10240.5);
	game.lua(
		"getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()",
	);
	game.lua("getGameTime():setNightsSurvived(10)");
	assert_eq!(game.text("PZR_STAND_IN('zzbox', 10597, 10240, 0)"), "ok");
	game.lua("Distributions[1].all.zzbox = { rolls = 1, items = { 'Apple', 100000, 'Steak', 100000 } } ItemPicker.Parse()");
	game.lua("ItemPicker.fillContainer(PZR_BOX, getSpecificPlayer(0))");
	let ages = game.text(
		"(function() local items, out = PZR_BOX:getItems(), {} for i = 0, items:size() - 1 do \
		 out[#out + 1] = items:get(i):getType() .. ':' .. string.format('%.2f', items:get(i):getAge()) .. ':' .. tostring(items:get(i):isRotten()) end \
		 return table.concat(out, ' ') .. ' ' .. string.format('%.2f', getGameTime():getWorldAgeHours() / 24) end)()",
	);
	let world_age_days: f64 =
		ages.rsplit(' ').next().and_then(|age| age.parse().ok()).expect("the age");
	assert!(world_age_days > 9.9, "{ages}");
	for item in ages.split(' ').filter(|part| part.contains(':')) {
		let fields: Vec<&str> = item.split(':').collect();
		let age: f64 = fields[1].parse().expect("an age");
		assert!(
			(age - world_age_days).abs() < 0.02,
			"a food made by a fill has the age of the world: {ages}"
		);
	}
	assert!(ages.contains("Apple:") && ages.contains("Steak:"), "{ages}");
	// A body's container is filled by the same rules when it is first opened.
	game.lua("PZR_BODIES = {} for i = 1, 30 do PZR_BODIES[i] = createRandomDeadBody(getSpecificPlayer(0):getCurrentSquare(), 0) PZR_BODIES[i]:getContainer():setExplored(false) end");
	let before = game.text("(function() local n = 0 for _, b in ipairs(PZR_BODIES) do if b:getContainer():isExplored() then n = n + 1 end end return n end)()");
	assert_eq!(before, "0", "a body made from a zombie starts unexplored");
	let filled = game.text(
		"(function() local explored, items = 0, 0 for _, b in ipairs(PZR_BODIES) do ItemPicker.fillContainer(b:getContainer(), getSpecificPlayer(0)) \
		 if b:getContainer():isExplored() then explored = explored + 1 end items = items + b:getContainer():getItems():size() end return explored .. ' ' .. items end)()",
	);
	let mut counts = filled.split(' ').map(|n| n.parse::<usize>().unwrap_or(0));
	assert_eq!(counts.next(), Some(30));
	assert!(counts.next().unwrap_or(0) > 0, "some bodies carry something: {filled}");
}

/// The probe of the stock's state run `loot_r3` (`tests/oracle/loot/probes/lt5_state.lua`) in our engine: the same lists with the same switches, the same
/// items, 300 fills each; one text of rows per list.
const STATE_PROBE: &str = r#"
local ITEMS = {"Base.Hammer", "Base.Axe", "Base.Pistol", "Base.Lighter", "Base.Battery", "Base.Apple", "Base.Steak", "Base.TinnedBeans", "Base.Bread", "Base.Tshirt_DefaultTEXTURE", "Base.Jacket_Padded", "Base.WaterBottleEmpty", "Base.Bag_Schoolbag", "Base.Screwdriver", "Base.Candle"}
local FLAGSETS = {
  {key="plain", flags={}}, {key="trash", flags={isTrash=true}}, {key="worn", flags={isWorn=true}}, {key="rotten", flags={isRotten=true}},
  {key="cookfood", flags={cookFood=true}}, {key="canburn", flags={canBurn=true}}, {key="noautoage", flags={noAutoAge=true}}, {key="shop", flags={isShop=true}},
  {key="onlyone", flags={onlyOne=true}}, {key="noammo", flags={dontSpawnAmmo=true}}, {key="gunstore", flags={gunStorage=true}},
}
local function rd(f) local ok, v = pcall(f) if ok then return v end return nil end
function PZR_STATE_ROW(it)
  local function num(v) if v == nil then return "" end return string.format("%.6g", v) end
  local function flag(v) if v == nil then return "" end return v and "1" or "0" end
  return table.concat({it:getFullType(), num(rd(function() return it:getCondition() end)), num(rd(function() return it:getConditionMax() end)),
    num(rd(function() return it:getCurrentUsesFloat() end)), num(rd(function() return it:getAge() end)), num(rd(function() return it:getOffAge() end)),
    flag(rd(function() return it:isRotten() end)), flag(rd(function() return it:isCooked() end)), flag(rd(function() return it:isBurnt() end)),
    num(rd(function() return it:getHungChange() end)), num(rd(function() return it:getBaseHunger() end)), num(rd(function() return it:getWetness() end)),
    num(rd(function() return it:getCurrentAmmoCount() end))}, ",")
end
function PZR_STATE_LISTS()
  local D = Distributions[1]
  for _, fs in ipairs(FLAGSETS) do
    local flat = {}
    for _, n in ipairs(ITEMS) do flat[#flat + 1] = n flat[#flat + 1] = 100000 end
    local dist = {rolls = 1, items = flat, junk = {rolls = 1, items = {}}}
    for k, v in pairs(fs.flags) do dist[k] = v end
    D.all["pzrs_" .. fs.key] = dist
  end
  ItemPicker.Parse()
end
function PZR_STATE_SET(index, fills)
  local fs = FLAGSETS[index]
  local square = getCell():getGridSquare(10597, 10240, 0)
  local c = ItemContainer.new("pzrs_" .. fs.key, square, nil)
  c:setSourceGrid(square) c:setCapacity(200)
  local rows = {}
  for k = 1, fills do
    c:removeAllItems()
    ItemPicker.fillContainer(c, getSpecificPlayer(0))
    local items = c:getItems()
    for i = 0, items:size() - 1 do rows[#rows + 1] = PZR_STATE_ROW(items:get(i)) end
  end
  return fs.key .. ";" .. table.concat(rows, ";")
end
"#;
const STATE_SETS: usize = 11;
/// The fills of each list in the item state test; the stock's probe made 300.
const STATE_FILLS: usize = 300;

/// One record of the stock's shape from the rows of a list: the fields the checker reads (`tests/oracle/loot/check_state_ours.py`).
fn state_record(
	text: &str,
	fills: usize,
) -> serde_json::Value {
	let mut parts = text.split(';');
	let flagset = parts.next().unwrap_or("").to_owned();
	let number = |field: &str| field.parse::<f64>().ok();
	let rows: Vec<serde_json::Value> = parts
		.filter(|row| !row.is_empty())
		.map(|row| {
			let f: Vec<&str> = row.split(',').collect();
			let mut object = serde_json::Map::new();
			object.insert("t".into(), f[0].into());
			for (index, name) in [
				(1, "cond"),
				(2, "condmax"),
				(3, "used"),
				(4, "age"),
				(5, "offage"),
				(9, "hunger"),
				(10, "basehunger"),
				(11, "wet"),
				(12, "ammo"),
			] {
				if let Some(value) = f.get(index).and_then(|field| number(field)) {
					object.insert(name.into(), value.into());
				}
			}
			for (index, name) in [(6, "rotten"), (7, "cooked"), (8, "burnt")] {
				if let Some(value) = f.get(index).filter(|field| !field.is_empty()) {
					object.insert(name.into(), (*value == "1").into());
				}
			}
			serde_json::Value::Object(object)
		})
		.collect();
	serde_json::json!({ "kind": "lt5_rows", "flagset": flagset, "n": fills, "rows": rows })
}

/// Loot spawning LT10 to LT19: the state of the items a fill makes (worn tools, part-used drainables, rotten, cooked and burnt foods, torn and wet clothing,
/// the rounds of a gun and the spares it brings) follows the stock's shares for every list switch, at 5 sigma over 300 fills of each of the stock's 11 lists.
#[test]
fn the_state_of_the_items_a_fill_makes_follows_the_stocks_shares_for_every_list_switch() {
	let Some(stock) = stock_run("loot_r3") else {
		eprintln!("skipped: no stock run loot_r3 under .local/golden/sim");
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.stand_at(10597.5, 10240.5);
	game.lua(
		"getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()",
	);
	game.lua("getGameTime():setNightsSurvived(0) getGameTime():setTimeOfDay(10)");
	game.lua(STATE_PROBE);
	game.lua("PZR_STATE_LISTS()");
	let fills = std::env::var("PZR_LOOT_FILLS")
		.ok()
		.and_then(|text| text.parse().ok())
		.unwrap_or(STATE_FILLS);
	let mut written = String::new();
	for index in 1..=STATE_SETS {
		let text = game.text(&format!("PZR_STATE_SET({index}, {fills})"));
		written.push_str(&state_record(&text, fills).to_string());
		written.push('\n');
	}
	let out = std::env::temp_dir().join(format!("pz-loot-state-{}.jsonl", std::process::id()));
	std::fs::write(&out, written).expect("the state records are written");
	let checker = repo_root().join("tests/oracle/loot/check_state_ours.py");
	let report = Command::new("python3")
		.arg("-I")
		.arg(&checker)
		.arg(&out)
		.arg(stock.join("out.jsonl"))
		.output();
	let _ = std::fs::remove_file(&out);
	let report = match report {
		Ok(report) => report,
		Err(error) => {
			eprintln!("skipped the state check: python3 does not run ({error})");
			return;
		}
	};
	let text = String::from_utf8_lossy(&report.stdout).into_owned();
	eprintln!("{text}{}", String::from_utf8_lossy(&report.stderr));
	assert!(report.status.success(), "the item state differs from the stock's:\n{text}");
}

/// The survey of the stock's run `loot_r6` and `loot_r7` (probe `tests/oracle/loot/probes/lt7_survey.lua`) in our engine: one list of one certain item for
/// every `stride`-th item type, `fills` fills each; one line of totals per (list, type) for `tests/oracle/loot/check_state_survey.py`.
const SURVEY_PROBE: &str = r#"
local SETS = {
  {key="plain", flags={}, all=true}, {key="worn", flags={isWorn=true}, all=true}, {key="trash", flags={isTrash=true}, all=true},
  {key="shop", flags={isShop=true}, all=true}, {key="rotten", flags={isRotten=true}}, {key="cookfood", flags={cookFood=true}},
  {key="canburn", flags={canBurn=true}},
}
function PZR_SURVEY(from, stride, to, fills)
  local D = Distributions[1]
  local all = getScriptManager():getAllItems()
  local lines, made = {}, {}
  for i = from, math.min(all:size(), to) - 1, stride do
    local name = all:get(i):getFullName()
    local ok, probe = pcall(instanceItem, name)
    local category = ok and probe and probe:getCategory() or "?"
    for _, set in ipairs(SETS) do
      if set.all or category == "Food" or category == "Clothing" then
        local dist = {rolls = 1, items = {name, 100000}, junk = {rolls = 1, items = {}}}
        for k, v in pairs(set.flags) do dist[k] = v end
        D.all["pzrx_" .. set.key .. "_" .. i] = dist
        made[#made + 1] = {set = set.key, name = name, key = "pzrx_" .. set.key .. "_" .. i, category = category}
      end
    end
  end
  ItemPicker.Parse()
  local square = getCell():getGridSquare(10597, 10240, 0)
  for _, entry in ipairs(made) do
    local c = ItemContainer.new(entry.key, square, nil)
    c:setSourceGrid(square) c:setCapacity(200)
    local n, cmax, condlt, condsum, usesn, usedlt, usedsum, rotten, cooked, burnt, wetsum = 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    for k = 1, fills do
      c:removeAllItems()
      ItemPicker.fillContainer(c, getSpecificPlayer(0))
      local items = c:getItems()
      for j = 0, items:size() - 1 do
        local it = items:get(j)
        if it:getFullType() == entry.name then
          n = n + 1
          cmax = it:getConditionMax()
          if it:getCondition() < cmax then condlt = condlt + 1 end
          condsum = condsum + it:getCondition()
          if entry.category == "Item" then
            local ok, used = pcall(function() return it:getCurrentUsesFloat() end)
            if ok and used then
              usesn = usesn + 1
              usedsum = usedsum + used
              if used < 0.999 then usedlt = usedlt + 1 end
            end
          end
          if entry.category == "Food" then
            if it:isRotten() then rotten = rotten + 1 end
            if it:isCooked() then cooked = cooked + 1 end
            if it:isBurnt() then burnt = burnt + 1 end
          end
          if entry.category == "Clothing" then wetsum = wetsum + it:getWetness() end
        end
      end
    end
    if n > 0 then
      lines[#lines + 1] = string.format("%s,%s,%d,%d,%d,%d,%d,%d,%.6f,%d,%d,%d,%.4f", entry.set, entry.name, n, cmax, condlt, condsum, usesn, usedlt, usedsum, rotten, cooked, burnt, wetsum)
    end
  end
  return table.concat(lines, "\n")
end
"#;
/// Every this many item types is surveyed (the stock's survey took all 5,092).
const SURVEY_STRIDE: usize = 12;
/// The fills of each list in the survey; the stock's survey made 100.
const SURVEY_FILLS: usize = 100;

/// Loot spawning LT10 to LT19 over every kind of item: for one item type in twelve of the install, in the lists of the stock's survey, the shares of
/// fills that leave it worn, part used, rotten, cooked or burnt agree with the stock's per type at 5 sigma and the class means agree within 3 percent.
#[test]
fn the_state_of_one_item_of_each_kind_follows_the_stocks_survey_in_every_list() {
	// The runs whose rows are compared, the later ones replacing the earlier for the same list and type (`PZR_LOOT_SURVEY_RUNS` names others).
	let kinds =
		std::env::var("PZR_LOOT_SURVEY_RUNS").unwrap_or_else(|_| "loot_r6,loot_r7".to_owned());
	let runs: Vec<std::path::PathBuf> = kinds.split(',').filter_map(stock_run).collect();
	if runs.len() != kinds.split(',').count() {
		eprintln!("skipped: no stock survey runs {kinds} under .local/golden/sim");
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	game.stand_at(10597.5, 10240.5);
	game.lua(
		"getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()",
	);
	game.lua("getGameTime():setNightsSurvived(0) getGameTime():setTimeOfDay(10)");
	game.lua(SURVEY_PROBE);
	let fills = std::env::var("PZR_LOOT_FILLS")
		.ok()
		.and_then(|text| text.parse().ok())
		.unwrap_or(SURVEY_FILLS);
	let mut lines = Vec::new();
	let total: usize = 5100;
	for start in (0..total).step_by(1000) {
		let from = start.div_ceil(SURVEY_STRIDE) * SURVEY_STRIDE;
		lines.push(
			game.text(&format!("PZR_SURVEY({from}, {SURVEY_STRIDE}, {}, {fills})", start + 1000)),
		);
	}
	let out = std::env::temp_dir().join(format!("pz-loot-survey-{}.txt", std::process::id()));
	std::fs::write(&out, lines.join("\n")).expect("the survey lines are written");
	let checker = repo_root().join("tests/oracle/loot/check_state_survey.py");
	let mut command = Command::new("python3");
	command.arg("-I").arg(&checker).arg(&out);
	for run in &runs {
		command.arg(run.parent().expect("a run folder"));
	}
	let report = command.arg("--verbose").output();
	let _ = std::fs::remove_file(&out);
	let report = match report {
		Ok(report) => report,
		Err(error) => {
			eprintln!("skipped the survey check: python3 does not run ({error})");
			return;
		}
	};
	let text = String::from_utf8_lossy(&report.stdout).into_owned();
	let differing: Vec<&str> = text.lines().filter(|line| !line.starts_with("ok ")).collect();
	eprintln!("{}", differing.join("\n"));
	assert!(
		report.status.success(),
		"the item state differs from the stock's survey:\n{}",
		differing.join("\n")
	);
}
