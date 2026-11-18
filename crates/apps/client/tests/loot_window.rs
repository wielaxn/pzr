//! The loot window over the real map in a live game (spec/sim/world-containers.md WC4 to WC9, WC24): the list of containers of the squares round the played
//! character, the floor entry last, a body listed as a corpse; and a drop of five items on one square and a pick-up of one through the shipped actions
//! (spec/sim/timed-actions.md TA36, TA45; inventory-engine.md TR5, TR6).

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::floor_items::floor_item_from_name;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::scene::Facing;
use pz_render_shared::view::{FrameMaker, Lighting, ViewDescription};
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
/// The list the loot window makes, written from the rules of the spec (WC4 to WC6): the nine squares round the player row by row, a square other than the
/// player's own only when it can be reached, its bodies and its objects' containers, the floor entry last with the world items of all of them. One text per
/// entry: title, container type, item count, explored flag.
const LOOT_LIST: &str = r#"
function PZR_LOOT()
	local p = getSpecificPlayer(0)
	local here = p:getCurrentSquare()
	local out, floorItems = {}, 0
	for dy = -1, 1 do
		for dx = -1, 1 do
			local sq = getCell():getGridSquare(here:getX() + dx, here:getY() + dy, here:getZ())
			if sq and (sq == here or here:canReachTo(sq)) then
				floorItems = floorItems + sq:getWorldObjects():size()
				local bodies = sq:getStaticMovingObjects()
				for i = 0, bodies:size() - 1 do
					local box = bodies:get(i):getContainer()
					out[#out + 1] = "Corpse|" .. box:getType() .. "|" .. box:getItems():size() .. "|" .. tostring(box:isExplored())
				end
				local objects = sq:getObjects()
				for i = 0, objects:size() - 1 do
					local o = objects:get(i)
					for n = 0, o:getContainerCount() - 1 do
						local box = o:getContainerByIndex(n)
						out[#out + 1] = o:getSpriteName() .. "|" .. box:getType() .. "|" .. box:getItems():size() .. "|" .. tostring(box:isExplored())
					end
				end
			end
		end
	end
	out[#out + 1] = "Ground|floor|" .. floorItems .. "|true"
	return table.concat(out, ";")
end
-- the first square with a container on it, looking outwards from the player
function PZR_FIND()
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
							if objects:get(i):getContainerCount() > 0 then return sq:getX() .. "," .. sq:getY() end
						end
					end
				end
			end
		end
	end
	return "none"
end
"#;

/// Tests of one file run side by side: each takes a folder of its own.
static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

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
		for _ in 0..count {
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
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		self.frames_holding(count, HeldDirections::default());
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
			.map(|(label, count)| {
				format!("{label} x{}", count - before.get(&label).copied().unwrap_or(0))
			})
			.collect()
	}

	fn calls_so_far(&self) -> std::collections::BTreeMap<String, usize> {
		self.menu.host().client().not_yet.calls()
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
	let cache = std::env::temp_dir().join(format!(
		"pz-timed-actions-{}-{}",
		std::process::id(),
		NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));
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

/// One golden loot list: the container type, where the player stood, and the (container type, parent sprite) rows listed.
type GoldenLootList = (String, (f64, f64), Vec<(String, String)>);

/// The loot lists of the stock's menu capture (`tests/oracle/world_interaction/menus_client.lua`, run `wi-menus3`): where the player stood and what the loot
/// window listed, as (container type, sprite of the parent object), the floor entry last. Empty when the golden is not on this machine.
fn golden_loot_lists() -> Vec<GoldenLootList> {
	let root = repo_root().join(".local/golden/world_interaction");
	let Some(run) = std::fs::read_dir(&root).ok().and_then(|runs| {
		runs.filter_map(Result::ok).map(|entry| entry.path()).find(|path| {
			path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("wi-menus3-"))
		})
	}) else {
		return Vec::new();
	};
	let text = std::fs::read_to_string(run.join("mod_output.jsonl")).unwrap_or_default();
	text.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["ev"] == "menu" && row["loot"].is_array() && row["player"]["x"].is_f64())
		.filter(|row| {
			row["tag"].as_str().is_some_and(|tag| tag.ends_with("_1") && !tag.starts_with("corpse"))
		})
		.map(|row| {
			let entries = row["loot"]
				.as_array()
				.expect("a list")
				.iter()
				.map(|entry| {
					let kind = entry["ctype"].as_str().unwrap_or_default().to_owned();
					let parent = entry["parent"].as_str().unwrap_or_default().to_owned();
					(kind, parent)
				})
				.collect();
			let at = (
				row["player"]["x"].as_f64().unwrap_or(0.0),
				row["player"]["y"].as_f64().unwrap_or(0.0),
			);
			(row["tag"].as_str().unwrap_or_default().to_owned(), at, entries)
		})
		.collect()
}

/// What our window lists at the player's place, as (container type, sprite of the parent object), from the text `PZR_LOOT` gives.
fn listed(text: &str) -> Vec<(String, String)> {
	text.split(';')
		.map(|entry| {
			let mut parts = entry.split('|');
			let (sprite, kind) =
				(parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
			(
				kind.to_owned(),
				if kind == "floor" {
					String::new()
				} else {
					sprite.to_owned()
				},
			)
		})
		.collect()
}

fn stand_at(
	game: &mut Game,
	x: f64,
	y: f64,
) {
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({x}) p:setY({y})"));
	game.frames(3);
}

#[test]
fn the_loot_window_beside_the_stocks_kitchen_bedroom_and_shelves_lists_the_stocks_containers_in_its_order()
 {
	let lists = golden_loot_lists();
	if lists.is_empty() {
		eprintln!("skipped: no golden run wi-menus3 under .local/golden/world_interaction");
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	game.lua(LOOT_LIST);
	make_the_loot_page(&game);
	// The player's first move puts the 13 by 13 chunk window round it; the golden places are far from the start, so let the map make their chunks.
	let (_, (x, y), _) = &lists[0];
	stand_at(&mut game, *x, *y);
	game.frames(60);
	let mut differing = Vec::new();
	for (tag, (x, y), expected) in &lists {
		stand_at(&mut game, *x, *y);
		let ours = listed(&game.text("PZR_LOOT()"));
		if &ours != expected {
			differing.push(format!("{tag} at {x},{y}\n  stock {expected:?}\n  ours  {ours:?}"));
		}
		let page = page_listing(&game);
		if &page != expected {
			differing
				.push(format!("{tag} at {x},{y}\n  stock {expected:?}\n  shipped page {page:?}"));
		}
	}
	eprintln!(
		"loot lists compared with the stock's: {}, differing: {}",
		lists.len(),
		differing.len()
	);
	assert!(
		differing.is_empty(),
		"{} of {} lists differ:\n{}",
		differing.len(),
		lists.len(),
		differing.join("\n")
	);
}

/// Makes the shipped HUD of the played character: `createPlayerData` builds the character info window, the inventory page, the loot page and the rest
/// without a Lua error, and the loot page refreshes.
fn make_the_loot_page(game: &Game) {
	game.menu
		.host()
		.lua()
		.exec("createPlayerData(0)", "=create-hud")
		.expect("the shipped createPlayerData runs without error");
	assert_eq!(
		game.text("getPlayerLoot(0) ~= nil and getPlayerInventory(0) ~= nil"),
		"true",
		"the pages exist"
	);
	refresh_the_loot_page(game);
}

fn refresh_the_loot_page(game: &Game) {
	game.menu
		.host()
		.lua()
		.exec("getPlayerLoot(0):refreshBackpacks()", "=refresh")
		.expect("the shipped loot page refreshes without error");
}

/// What the shipped loot page lists now, as (container type, sprite of the parent object), the floor entry with no sprite.
fn page_listing(game: &Game) -> Vec<(String, String)> {
	refresh_the_loot_page(game);
	let text = game.text(
		"(function() local out = {} for _, b in ipairs(getPlayerLoot(0).backpacks) do local box = b.inventory local parent = box:getParent() \
		 out[#out + 1] = box:getType() .. '|' .. (parent and parent:getSpriteName() or '') end return table.concat(out, ';') end)()",
	);
	text.split(';')
		.map(|entry| {
			let (kind, sprite) = entry.split_once('|').unwrap_or((entry, ""));
			(
				kind.to_owned(),
				if kind == "floor" {
					String::new()
				} else {
					sprite.to_owned()
				},
			)
		})
		.collect()
}

/// Runs the game until the played character has no action left (at most `limit` frames).
fn until_actions_end(
	game: &mut Game,
	limit: u32,
) {
	for _ in 0..limit {
		game.frames(10);
		if game.text("getSpecificPlayer(0):getCharacterActions():size()") == "0" {
			return;
		}
	}
	panic!("the queue is not empty after {limit} frames");
}

/// The kitchen of the stock's capture, where the player can stand on a solid floor with containers around.
const KITCHEN: (f64, f64) = (10682.5, 10247.5);

#[test]
fn five_items_dropped_on_one_square_lie_there_in_order_and_one_is_picked_up_through_the_shipped_actions()
 {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(LOOT_LIST);
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.lua(
		"local p = getSpecificPlayer(0)
		 local inv = p:getInventory()
		 PZR_SQUARE = p:getCurrentSquare()
		 PZR_FLOOR = ItemContainer.new('floor', nil, nil)
		 PZR_ITEMS = {}
		 for _, kind in ipairs({'Base.Hammer', 'Base.Nails', 'Base.Apple', 'Base.Axe', 'Base.Crowbar'}) do
			local item = instanceItem(kind)
			inv:AddItem(item)
			PZR_ITEMS[#PZR_ITEMS + 1] = item
			ISTimedActionQueue.add(ISInventoryTransferAction:new(p, item, inv, PZR_FLOOR))
		 end",
	);
	until_actions_end(&mut game, 3000);
	let lying = game.text(
		"(function()
			local w = PZR_SQUARE:getWorldObjects()
			local order, sum = {}, 0
			for i = 0, w:size() - 1 do
				order[#order + 1] = w:get(i):getItem() == PZR_ITEMS[i + 1] and 'same' or 'other'
				sum = sum + PZR_ITEMS[i + 1]:getUnequippedWeight()
			end
			local inv = getSpecificPlayer(0):getInventory()
			return w:size() .. ' ' .. table.concat(order, ',') .. ' ' .. tostring(math.abs(PZR_SQUARE:getTotalWeightOfItemsOnFloor() - sum) < 0.001)
				.. ' ' .. tostring(inv:contains(PZR_ITEMS[1])) .. ' ' .. tostring(PZR_ITEMS[1]:getWorldItem() == w:get(0))
		end)()",
	);
	assert_eq!(lying, "5 same,same,same,same,same true false true");
	assert!(game.text("PZR_LOOT()").ends_with("Ground|floor|5|true"));
	game.lua(
		"local p = getSpecificPlayer(0)
		 PZR_GRABBED = PZR_SQUARE:getWorldObjects():get(1)
		 PZR_WEIGHT_BEFORE = PZR_SQUARE:getTotalWeightOfItemsOnFloor()
		 ISTimedActionQueue.add(ISGrabItemAction:new(p, PZR_GRABBED, 30))",
	);
	until_actions_end(&mut game, 1000);
	let taken = game.text(
		"(function()
			local w = PZR_SQUARE:getWorldObjects()
			local rest = {}
			for i = 0, w:size() - 1 do rest[#rest + 1] = w:get(i):getItem():getType() end
			local item = PZR_ITEMS[2]
			return w:size() .. ' ' .. table.concat(rest, ',') .. ' ' .. tostring(getSpecificPlayer(0):getInventory():contains(item)) .. ' ' .. tostring(item:getWorldItem())
				.. ' ' .. tostring(math.abs(PZR_WEIGHT_BEFORE - PZR_SQUARE:getTotalWeightOfItemsOnFloor() - item:getUnequippedWeight()) < 0.001)
		end)()",
	);
	assert_eq!(taken, "4 Hammer,Apple,Axe,Crowbar true nil true");
	assert!(game.text("PZR_LOOT()").ends_with("Ground|floor|4|true"));
}

/// The names of the floor item pictures the scene of the played game holds around the player: what the window's scene thread would draw.
fn floor_item_pictures_in_the_scene(game: &mut Game) -> Vec<String> {
	let install = oracle_install().expect("the install");
	let (x, y) = (
		game.text("getSpecificPlayer(0):getX()").parse::<f64>().expect("a number"),
		game.text("getSpecificPlayer(0):getY()").parse::<f64>().expect("a number"),
	);
	let played = game.menu.game().expect("a game is played");
	let items = played.floor_items().expect("the game lists its floor items");
	let world = played.scene_world().expect("the game has a world").reader();
	let mut maker = FrameMaker::open(&install);
	maker.set_floor_items(std::sync::Arc::new(items));
	let view = ViewDescription {
		player: 0,
		camera: FollowedPosition {
			x,
			y,
			level: 0.0,
		},
		facing: Facing::South,
		zoom: 1.0,
		target_size: SIZE,
		lighting: Lighting::Off,
		character_place: None,
		pose_serial: 0,
		flagged: None,
	};
	let map = maker.map_of(&view, &world);
	map.placements
		.iter()
		.map(|placement| placement.image.name.clone())
		.filter(|name| floor_item_from_name(name, (0, 0, 0)).is_some())
		.collect()
}

#[test]
fn items_dropped_by_the_shipped_action_are_pictures_on_their_squares_of_the_scene() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(LOOT_LIST);
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	assert!(floor_item_pictures_in_the_scene(&mut game).is_empty(), "nothing lies there yet");
	game.lua(
		"local p = getSpecificPlayer(0)
		 local inv = p:getInventory()
		 PZR_FLOOR = ItemContainer.new('floor', nil, nil)
		 for _, kind in ipairs({'Base.Newspaper_New', 'Base.Paperwork', 'Base.Apple'}) do
			local item = instanceItem(kind)
			inv:AddItem(item)
			ISTimedActionQueue.add(ISInventoryTransferAction:new(p, item, inv, PZR_FLOOR))
		 end",
	);
	until_actions_end(&mut game, 3000);
	let pictures = floor_item_pictures_in_the_scene(&mut game);
	let types: Vec<String> = pictures
		.iter()
		.filter_map(|name| floor_item_from_name(name, (0, 0, 0)))
		.map(|item| item.full_type)
		.collect();
	eprintln!("pictures of the dropped items: {pictures:?}");
	assert_eq!(
		types,
		["Base.Newspaper_New", "Base.Paperwork", "Base.Apple"],
		"one picture each, in the order they were dropped"
	);
}

#[test]
fn a_dead_body_beside_the_player_is_listed_as_a_corpse_between_the_objects_before_it_and_the_ground()
 {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(LOOT_LIST);
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	let before = listed(&game.text("PZR_LOOT()"));
	game.lua("PZR_BODY = createRandomDeadBody(getSpecificPlayer(0):getCurrentSquare(), 0)");
	let with_body = listed(&game.text("PZR_LOOT()"));
	assert_eq!(with_body.len(), before.len() + 1);
	let corpse =
		with_body.iter().find(|(kind, _)| kind.starts_with("inventory")).expect("a corpse entry");
	assert!(corpse.0 == "inventoryfemale" || corpse.0 == "inventorymale", "{corpse:?}");
	assert_eq!(with_body.last(), before.last());
	let kinds =
		|list: &[(String, String)]| list.iter().map(|(kind, _)| kind.clone()).collect::<Vec<_>>();
	assert_eq!(
		kinds(&page_listing(&game)),
		kinds(&with_body),
		"the shipped page lists the corpse in the same place"
	);
	game.lua("PZR_BODY:removeFromSquare()");
	assert_eq!(listed(&game.text("PZR_LOOT()")), before);
	assert_eq!(kinds(&page_listing(&game)), kinds(&before));
}

#[test]
fn a_radio_a_generator_and_a_corpse_item_dropped_by_the_shipped_action_lie_on_the_square_and_the_generator_is_found()
 {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(LOOT_LIST);
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	for (kind, generator) in
		[("Base.RadioRed", false), ("Base.Generator", true), ("Base.CorpseMale", false)]
	{
		game.lua(&format!(
			"local p = getSpecificPlayer(0)
			 local inv = p:getInventory()
			 PZR_FLOOR = ItemContainer.new('floor', nil, nil)
			 PZR_ITEM = instanceItem('{kind}')
			 inv:AddItem(PZR_ITEM)
			 ISTimedActionQueue.add(ISInventoryTransferAction:new(p, PZR_ITEM, inv, PZR_FLOOR))"
		));
		until_actions_end(&mut game, 600);
		// A heavy item may go to a neighbour square when the player's own holds too much (TR5): it lies on that square, within one of the player's.
		let lying = game.text(
			"(function()
				local lying = PZR_ITEM:getWorldItem()
				local square, here = lying and lying:getSquare(), getSpecificPlayer(0):getCurrentSquare()
				return tostring(getSpecificPlayer(0):getInventory():contains(PZR_ITEM)) .. ' ' .. tostring(square ~= nil and (square == here or here:isAdjacentTo(square)))
					.. ' ' .. tostring(square ~= nil and square:getWorldObjects():contains(lying))
			end)()",
		);
		assert_eq!(lying, "false true true", "{kind} lies on a square next to the player");
		if generator {
			assert_eq!(
				game.text(
					"tostring(PZR_ITEM:getWorldItem():getSquare():getGenerator() == PZR_ITEM:getWorldItem())"
				),
				"true"
			);
		}
	}
	let failed: Vec<String> = game
		.menu
		.host()
		.client()
		.console
		.borrow()
		.iter()
		.filter(|line| line.contains("timed action failed"))
		.cloned()
		.collect();
	assert!(failed.is_empty(), "{failed:?}");
	let missing = game.menu.host().client().not_yet.calls();
	let called: Vec<&String> = missing
		.keys()
		.filter(|label| {
			["IsoRadio", "IsoGenerator", "IsoDeadBody", "DeviceData"]
				.iter()
				.any(|class| label.starts_with(class))
		})
		.collect();
	assert!(called.is_empty(), "missing names called by the drops: {called:?}");
}

/// A container of the real map to take an item out of: its type, the square of its object, and what stands on the neighbouring squares.
const OUTDOOR_TARGETS: [(&str, i32, i32); 6] = [
	("bin", 10680, 10248),
	("bin", 10654, 10273),
	("postbox", 10656, 10228),
	("postbox", 10657, 10223),
	("cardboardbox", 10646, 10259),
	("logs", 10644, 10197),
];

/// Puts the player on a free square beside the container and makes it the one the page shows later; the container is `PZR_BOX`, its object `PZR_OBJECT`.
fn stand_beside(
	game: &mut Game,
	(kind, x, y): (&str, i32, i32),
) -> String {
	let chunk = "(function()
		local sq = getCell():getGridSquare(@X, @Y, 0)
		if not sq then return 'no square' end
		PZR_BOX = nil
		for i = 0, sq:getObjects():size() - 1 do
			local o = sq:getObjects():get(i)
			for n = 0, o:getContainerCount() - 1 do
				if o:getContainerByIndex(n):getType() == '@KIND' then PZR_BOX = o:getContainerByIndex(n) PZR_OBJECT = o end
			end
		end
		if not PZR_BOX then return 'no container' end
		for _, d in ipairs({{1, 0}, {-1, 0}, {0, 1}, {0, -1}}) do
			local n = getCell():getGridSquare(@X + d[1], @Y + d[2], 0)
			if n and n:isFree(false) and n:canReachTo(sq) then
				local p = getSpecificPlayer(0)
				p:setX(@X + d[1] + 0.5) p:setY(@Y + d[2] + 0.5)
				return 'ok ' .. d[1] .. ',' .. d[2]
			end
		end
		return 'no free neighbour that reaches it'
	end)()"
		.replace("@X", &x.to_string())
		.replace("@Y", &y.to_string())
		.replace("@KIND", kind);
	let found = game.text(&chunk);
	game.frames(30);
	found
}

/// Clicks the left button once at a place of the screen; `times` clicks in a row make a double click.
fn click_at(
	game: &mut Game,
	(x, y): (f32, f32),
	times: u32,
) {
	game.menu.host().with_input(|input| input.move_pointer(x, y));
	game.frames(3);
	for _ in 0..times {
		game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		game.frames(2);
		game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		game.frames(2);
	}
	game.frames(5);
}

/// The place of the middle of the first item row of a page's list on the screen.
fn first_row_of(
	game: &Game,
	page: &str,
) -> (f32, f32) {
	let at = game.text(&format!(
		"(function() local pane = {page}.inventoryPane return (pane:getAbsoluteX() + 60) .. ',' .. (pane:getAbsoluteY() + pane.headerHgt + pane.itemHgt / 2) end)()"
	));
	let (x, y) = at.split_once(',').expect("two numbers");
	(x.parse().expect("x"), y.parse().expect("y"))
}

/// The place of the "Take All" button: at the left end of the row of buttons along the bottom of the loot page (as the picture of the page shows it).
fn take_all_button(game: &Game) -> (f32, f32) {
	let at = game.text(
		"(function() local page = getPlayerLoot(0) return (page:getAbsoluteX() + 25) .. ',' .. (page:getAbsoluteY() + page:getHeight() - 23) end)()",
	);
	let (x, y) = at.split_once(',').expect("two numbers");
	(x.parse().expect("x"), y.parse().expect("y"))
}

/// What the loot page shows is the container `PZR_BOX`: its button is clicked as the player does.
fn show_the_box(game: &mut Game) {
	refresh_the_loot_page(game);
	game.lua(
		"local page = getPlayerLoot(0)
		 for _, b in ipairs(page.backpacks) do if b.inventory == PZR_BOX then page:onBackpackClick(b) end end",
	);
	game.frames(10);
	assert_eq!(
		game.text("tostring(getPlayerLoot(0).inventoryPane.inventory == PZR_BOX)"),
		"true",
		"the page shows the container; it lists {}",
		game.text("(function() local out = {} for _, b in ipairs(getPlayerLoot(0).backpacks) do out[#out + 1] = b.inventory:getType() end
			local p = getSpecificPlayer(0) local here = p:getCurrentSquare() local there = PZR_OBJECT:getSquare()
			return table.concat(out, ',') .. ' at ' .. p:getX() .. ',' .. p:getY() .. ' reach=' .. tostring(here:canReachTo(there)) .. ' blocked=' .. tostring(here:isBlockedTo(there))
				.. ' here=' .. tostring(here:getX()) .. ',' .. tostring(here:getY()) .. ' there=' .. there:getX() .. ',' .. there:getY() end)()")
	);
}

/// How many items the container holds and how many of them the player's inventory holds, as two numbers.
fn counts(game: &Game) -> (usize, usize) {
	let text = game.text(
		"PZR_BOX:getItems():size() .. ',' .. getSpecificPlayer(0):getInventory():getItems():size()",
	);
	let (a, b) = text.split_once(',').expect("two numbers");
	(a.parse().expect("a"), b.parse().expect("b"))
}

/// Runs the game until the played character has no action left, and says how many frames that took; at most `limit` frames.
fn frames_until_idle(
	game: &mut Game,
	limit: u32,
) -> u32 {
	let mut waited = 0;
	while waited < limit && game.text("getSpecificPlayer(0):getCharacterActions():size()") != "0" {
		game.frames(10);
		waited += 10;
	}
	waited
}

/// The row of the loot page dragged onto the inventory page with the pointer.
fn drag_first_row_to_the_inventory(game: &mut Game) {
	let from = first_row_of(game, "getPlayerLoot(0)");
	let to = first_row_of(game, "getPlayerInventory(0)");
	game.menu.host().with_input(|input| input.move_pointer(from.0, from.1));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(3);
	for step in 1..=10 {
		let t = step as f32 / 10.0;
		game.menu.host().with_input(|input| {
			input.move_pointer(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
		});
		game.frames(2);
	}
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(5);
}

/// Items taken out of the containers that stand in the street and out of other outdoor containers (street bins, mailboxes, a cardboard box and a pile of logs
/// of the real map) by a drag, a double click and the "Take All" button of the shipped loot page: each moves items into the inventory, without a walk (the
/// container is next to the player) and without an error.
#[test]
fn items_come_out_of_street_bins_mailboxes_and_other_outdoor_containers_by_drag_double_click_and_take_all()
 {
	let Some(mut game) = started() else {
		return;
	};
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	game.lua("getPlayerInfoPanel(0):setVisible(false) getPlayerInventory(0):setVisible(true) getPlayerInventory(0):setPinned() getPlayerLoot(0):setVisible(true) getPlayerLoot(0):setPinned()");
	for target in OUTDOOR_TARGETS {
		let standing = stand_beside(&mut game, target);
		assert!(standing.starts_with("ok"), "{target:?}: {standing}");
		show_the_box(&mut game);
		let before = game.calls_so_far();
		let (kind, inventory_before) = (target.0, counts(&game).1);
		let box_before = counts(&game).0;
		drag_first_row_to_the_inventory(&mut game);
		frames_until_idle(&mut game, 3000);
		let (box_after, inventory_after) = counts(&game);
		let dragged = box_before - box_after;
		assert!(
			dragged >= 1 && inventory_after == inventory_before + dragged,
			"{kind}: a drag moved {dragged}"
		);
		let row = first_row_of(&game, "getPlayerLoot(0)");
		click_at(&mut game, row, 2);
		let waited = frames_until_idle(&mut game, 3000);
		let (box_now, inventory_now) = counts(&game);
		let moved = box_after - box_now;
		if box_after > 0 {
			assert!(
				moved >= 1 && inventory_now == inventory_after + moved,
				"{kind}: a double click moved {moved} ({waited} frames)"
			);
		}
		let button = take_all_button(&game);
		click_at(&mut game, button, 1);
		let waited = frames_until_idle(&mut game, 3000);
		let (box_last, inventory_last) = counts(&game);
		if box_now > 0 {
			assert!(
				box_last < box_now && inventory_last > inventory_now,
				"{kind}: Take All took nothing ({waited} frames)"
			);
		}
		assert!(
			game.missing_since(&before).iter().all(|name| !name.contains("getPathFindBehavior2")),
			"{kind}: the transfer waited for a walk"
		);
		assert!(
			game.menu.callback_errors().is_empty(),
			"{kind}: {:?}",
			game.menu.callback_errors()
		);
	}
}

/// The flags of the container `PZR_OBJECT` for player 0 and 1, as text: highlighted, colour, outline, attached, packed outline colour, then the first player's flags of another player.
const PANE_FLAGS: &str = "(function() local o = PZR_OBJECT return table.concat({ tostring(o:isHighlighted(0)), tostring(o:getHighlightColor(0)), tostring(o:isOutlineHighlight(0)), \
	tostring(o:isOutlineHlAttached(0)), tostring(o:getOutlineHighlightCol(0)), tostring(o:isHighlighted(1)), tostring(o:isOutlineHighlight(1)) }, ' ') end)()";

/// The place of the middle of the loot page's button for the container `PZR_BOX`.
fn button_of_the_box(game: &Game) -> (f32, f32) {
	let at = game.text(
		"(function() for _, b in ipairs(getPlayerLoot(0).backpacks) do if b.inventory == PZR_BOX then return (b:getAbsoluteX() + b:getWidth() / 2) .. ',' .. (b:getAbsoluteY() + b:getHeight() / 2) end end return '0,0' end)()",
	);
	let (x, y) = at.split_once(',').expect("two numbers");
	(x.parse().expect("x"), y.parse().expect("y"))
}

/// Selects the floor entry of the loot page, as the player does with the shipped click.
fn show_the_floor(game: &mut Game) {
	game.lua(
		"local page = getPlayerLoot(0)
		 for _, b in ipairs(page.backpacks) do if b.inventory:getType() == 'floor' then page:onBackpackClick(b) end end",
	);
	game.frames(10);
}

#[test]
fn the_shipped_loot_page_highlights_the_container_it_shows_and_outlines_the_one_its_button_the_pointer_is_on() {
	let Some(mut game) = started() else {
		return;
	};
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	let (kind, x, y) = OUTDOOR_TARGETS[1];
	let found = stand_beside(&mut game, (kind, x, y));
	assert!(found.starts_with("ok"), "{found}");
	game.lua("getPlayerLoot(0):setVisible(true) getPlayerLoot(0):setPinned()");
	show_the_floor(&mut game);
	game.menu.host().with_input(|input| input.move_pointer(5.0, 5.0));
	game.frames(5);
	assert_eq!(
		game.text(PANE_FLAGS),
		"false Color (0.9,1.0,0.0,1.0) false false -1 false false",
		"nothing is highlighted while the floor is shown and the pointer is elsewhere"
	);
	show_the_box(&mut game);
	game.frames(5);
	assert_eq!(
		game.text(PANE_FLAGS),
		"true Color (0.98,0.56,0.11,1.0) true true -14905607 false false",
		"the container the page shows: tint held, outline attached, in the object colour, for the page's player only (OC1)"
	);
	game.lua("getCore():setOptionDoContainerOutline(false)");
	show_the_floor(&mut game);
	show_the_box(&mut game);
	game.frames(5);
	let without_outline = game.text(PANE_FLAGS);
	assert!(
		without_outline.starts_with("true Color (0.98,0.56,0.11,1.0) false false"),
		"with the container-outline option off the tint stays and the outline does not: {without_outline}"
	);
	game.lua("getCore():setOptionDoContainerOutline(true)");
	show_the_floor(&mut game);
	game.frames(5);
	assert!(game.text(PANE_FLAGS).starts_with("false"), "another selection clears the container's tint");
	let at = button_of_the_box(&game);
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(20);
	let hovered = game.text(PANE_FLAGS);
	assert!(
		hovered.starts_with("false") && hovered.contains(" true true -129 false false"),
		"the pointer on the button of a container that is not shown: the outline only, in the floor-item colour (OC2): {hovered}"
	);
	game.menu.host().with_input(|input| input.move_pointer(5.0, 5.0));
	game.frames(20);
	let left = game.text(PANE_FLAGS);
	assert!(left.starts_with("false Color") && left.contains(" false false "), "the pointer left the button: {left}");
}

#[test]
fn a_loot_window_hidden_while_it_shows_a_container_leaves_the_container_highlighted_as_the_stocks_does() {
	let Some(mut game) = started() else {
		return;
	};
	make_the_loot_page(&game);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	let (kind, x, y) = OUTDOOR_TARGETS[1];
	let found = stand_beside(&mut game, (kind, x, y));
	assert!(found.starts_with("ok"), "{found}");
	game.lua("getPlayerLoot(0):setVisible(true) getPlayerLoot(0):setPinned()");
	show_the_box(&mut game);
	game.frames(5);
	assert!(game.text(PANE_FLAGS).starts_with("true"), "the container is highlighted while the page shows it");
	game.lua("getPlayerLoot(0):setVisible(false)");
	game.frames(30);
	assert_eq!(
		game.text(PANE_FLAGS),
		"true Color (0.98,0.56,0.11,1.0) true true -14905607 false false",
		"the stock's pictures show the tint and the outline still on after the window was hidden with setVisible(false)"
	);
}
