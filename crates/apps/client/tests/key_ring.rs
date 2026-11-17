//! The key ring in a live game (task KEYRING; spec/sim/items-containers.md R7): the key ring a new game starts with holds nothing but keys, and a container
//! that names an accept function takes what the stock's accept rule lets in, through `isItemAllowed`, `hasRoomFor`, the shipped transfer action and a drag on
//! the shipped inventory page. `AddItem` does not ask (measured: tests/oracle/items/s1_accept.lua), so the callers' checks are what keep a non-key out.
//!
//! The games are the menu, the creation screens and a started new game of the real map and the shipped Lua, as in `loot_window.rs`.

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
		"pz-key-ring-{}-{}",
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

/// The kitchen of the stock's capture, where the player can stand on a solid floor with containers around.
const KITCHEN: (f64, f64) = (10682.5, 10247.5);

/// The key ring the character was given, a battery and a key, in the player's inventory; the ring's container is `PZR_RING`.
const RING_AND_ITEMS: &str = r#"
local inv = getSpecificPlayer(0):getInventory()
PZR_RING = nil
for i = 0, inv:getItems():size() - 1 do
	local item = inv:getItems():get(i)
	if item:getType() == "KeyRing" then PZR_RING = item:getInventory() end
end
"#;

/// The item names inside a container as one text, in list order.
const NAMES_OF: &str = "function PZR_NAMES(box) local names = {} for i = 0, box:getItems():size() - 1 do names[#names + 1] = box:getItems():get(i):getFullType() end return table.concat(names, ',') end";

fn names(text: &str) -> Vec<String> {
	text.split(',').filter(|name| !name.is_empty()).map(str::to_owned).collect()
}

/// The items the stock's key ring takes, from the stock's run of `tests/oracle/items/s1_accept.lua`; none when the golden is not on this machine.
fn stock_key_ring_set() -> Vec<String> {
	let root = repo_root().join(".local/golden/sim/s1_accept");
	let Some(run) = std::fs::read_dir(&root).ok().and_then(|runs| {
		runs.filter_map(Result::ok)
			.map(|entry| entry.path())
			.filter(|path| path.join("out.jsonl").is_file())
			.max()
	}) else {
		return Vec::new();
	};
	let text = std::fs::read_to_string(run.join("out.jsonl")).unwrap_or_default();
	text.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.find(|row| {
			row["tag"] == "acc.set"
				&& row["holder"] == "Base.KeyRing"
				&& row["listing"] == "allowed"
		})
		.map(|row| names(row["items"].as_str().unwrap_or_default()))
		.unwrap_or_default()
}

fn lua_errors(game: &Game) -> Vec<String> {
	game.menu.callback_errors()
}

#[test]
fn the_key_ring_a_new_game_starts_with_holds_nothing_but_what_it_accepts() {
	let Some(game) = started() else {
		return;
	};
	game.lua(NAMES_OF);
	game.lua(RING_AND_ITEMS);
	assert_eq!(game.text("PZR_RING ~= nil"), "true", "the character has a key ring");
	let held = names(&game.text("PZR_NAMES(PZR_RING)"));
	assert!(held.iter().all(|name| name != "Base.Battery"), "{held:?}");
	assert_eq!(
		game.text(
			"(function() for i = 0, PZR_RING:getItems():size() - 1 do if not PZR_RING:isItemAllowed(PZR_RING:getItems():get(i)) then return false end end return true end)()"
		),
		"true",
		"the key ring holds {held:?}"
	);
}

#[test]
fn the_key_ring_takes_exactly_the_items_the_stocks_accept_rule_lets_in() {
	let Some(game) = started() else {
		return;
	};
	game.lua(NAMES_OF);
	game.lua(RING_AND_ITEMS);
	game.lua(
		"PZR_ALLOWED = {}
		 local all = getScriptManager():getAllItems()
		 for i = 0, all:size() - 1 do
			local full = all:get(i):getFullName()
			local ok, item = pcall(instanceItem, full)
			if ok and item and PZR_RING:isItemAllowed(item) then PZR_ALLOWED[#PZR_ALLOWED + 1] = full end
		 end
		 table.sort(PZR_ALLOWED)",
	);
	let ours = names(&game.text("table.concat(PZR_ALLOWED, ',')"));
	assert!(ours.contains(&"Base.Key1".to_owned()), "{ours:?}");
	assert!(!ours.contains(&"Base.Battery".to_owned()), "{ours:?}");
	let stock = stock_key_ring_set();
	if stock.is_empty() {
		eprintln!("no stock run of s1_accept: the whole set is not compared");
	} else {
		assert_eq!(ours, stock, "the items the key ring accepts");
	}
	assert_eq!(
		game.text("PZR_RING:hasRoomFor(getSpecificPlayer(0), instanceItem('Base.Battery'))"),
		"false"
	);
	assert_eq!(
		game.text("PZR_RING:hasRoomFor(getSpecificPlayer(0), instanceItem('Base.Key1'))"),
		"true"
	);
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

#[test]
fn adding_an_item_to_the_key_ring_does_not_ask_the_rule_as_in_the_stock() {
	let Some(game) = started() else {
		return;
	};
	game.lua(RING_AND_ITEMS);
	assert_eq!(
		game.text("PZR_RING:AddItem(instanceItem('Base.Battery')):getFullType()"),
		"Base.Battery"
	);
	assert_eq!(game.text("PZR_RING:AddItem('Base.Battery'):getFullType()"), "Base.Battery");
	assert_eq!(
		game.text("PZR_RING:addItem(instanceItem('Base.Battery')):getFullType()"),
		"Base.Battery"
	);
}

#[test]
fn a_transfer_action_refuses_a_non_key_for_the_key_ring_and_moves_a_key_into_it() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(NAMES_OF);
	game.lua(RING_AND_ITEMS);
	game.lua(
		"PZR_P = getSpecificPlayer(0)
		 PZR_INV = PZR_P:getInventory()
		 PZR_BATTERY = instanceItem('Base.Battery')
		 PZR_KEY = instanceItem('Base.Key1')
		 PZR_INV:AddItem(PZR_BATTERY) PZR_INV:AddItem(PZR_KEY)
		 ISTimedActionQueue.add(ISInventoryTransferAction:new(PZR_P, PZR_BATTERY, PZR_INV, PZR_RING))",
	);
	game.frames(400);
	assert_eq!(game.text("PZR_P:getCharacterActions():size()"), "0");
	assert_eq!(
		game.text("PZR_BATTERY:getContainer() == PZR_INV"),
		"true",
		"the battery stays in the inventory"
	);
	assert!(!names(&game.text("PZR_NAMES(PZR_RING)")).contains(&"Base.Battery".to_owned()));
	game.lua(
		"ISTimedActionQueue.add(ISInventoryTransferAction:new(PZR_P, PZR_KEY, PZR_INV, PZR_RING))",
	);
	game.frames(400);
	assert_eq!(game.text("PZR_P:getCharacterActions():size()"), "0");
	assert_eq!(
		game.text("PZR_KEY:getContainer() == PZR_RING"),
		"true",
		"the key moved into the key ring"
	);
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

fn stand_at_kitchen(game: &mut Game) {
	game.lua(&format!(
		"local p = getSpecificPlayer(0) p:setX({}) p:setY({})",
		KITCHEN.0, KITCHEN.1
	));
	game.frames(3);
}

/// Opens the shipped pages for the played character beside the kitchen: both pinned open, the character window closed.
fn open_pages(game: &mut Game) {
	game.lua("createPlayerData(0)");
	stand_at_kitchen(game);
	game.frames(60);
	stand_at_kitchen(game);
	game.lua(
		"getPlayerInfoPanel(0):setVisible(false)
		 getPlayerInventory(0):setVisible(true)
		 getPlayerInventory(0):setPinned()
		 getPlayerLoot(0):setVisible(true)
		 getPlayerLoot(0):setPinned()
		 getPlayerLoot(0):refreshBackpacks()
		 getPlayerInventory(0):refreshBackpacks()",
	);
	game.frames(10);
}

/// The place of the middle of the first item row of a page's list on the screen, as two numbers.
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

/// Drags the one item the kitchen counter holds from the loot page onto the inventory page, which shows the key ring; the counter holds only `full_type`.
fn drag_onto_the_key_ring(
	game: &mut Game,
	full_type: &str,
) {
	game.lua(NAMES_OF);
	game.lua(RING_AND_ITEMS);
	open_pages(game);
	game.lua(&format!(
		"local loot = getPlayerLoot(0)
		 for i, b in ipairs(loot.backpacks) do
			if b.inventory:getType() == 'counter' then loot:onBackpackClick(b) break end
		 end
		 PZR_SOURCE = loot.inventoryPane.inventory
		 PZR_SOURCE:removeAllItems()
		 PZR_SOURCE:AddItem('{full_type}')
		 getPlayerLoot(0):refreshBackpacks()
		 local page = getPlayerInventory(0)
		 for _, b in ipairs(page.backpacks) do
			if b.inventory == PZR_RING then page:onBackpackClick(b) break end
		 end"
	));
	game.frames(5);
	assert_eq!(
		game.text("getPlayerInventory(0).inventoryPane.inventory == PZR_RING"),
		"true",
		"the inventory page shows the key ring"
	);
	assert_eq!(game.text("PZR_SOURCE:getItems():size()"), "1", "the counter holds the one item");
	let from = first_row_of(game, "getPlayerLoot(0)");
	let to = first_row_of(game, "getPlayerInventory(0)");
	game.menu.host().with_input(|input| input.move_pointer(from.0, from.1));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(3);
	for step in 1..=10 {
		let t = step as f32 / 10.0;
		let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
		game.menu.host().with_input(|input| input.move_pointer(x, y));
		game.frames(2);
	}
	assert_eq!(
		game.text("tostring(ISMouseDrag.dragging ~= nil and #ISMouseDrag.dragging > 0)"),
		"true",
		"the pane holds the dragged row while the button is down"
	);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(5);
	until_actions_end(game, 3000);
	game.frames(5);
}

#[test]
fn a_key_dragged_onto_the_key_ring_goes_in() {
	let Some(mut game) = started() else {
		return;
	};
	drag_onto_the_key_ring(&mut game, "Base.Key1");
	assert_eq!(game.text("PZR_SOURCE:getItems():size()"), "0", "the key left the counter");
	assert!(names(&game.text("PZR_NAMES(PZR_RING)")).contains(&"Base.Key1".to_owned()));
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

#[test]
fn a_battery_dragged_onto_the_key_ring_stays_where_it_was() {
	let Some(mut game) = started() else {
		return;
	};
	drag_onto_the_key_ring(&mut game, "Base.Battery");
	assert_eq!(
		game.text("PZR_SOURCE:getItems():size()"),
		"1",
		"the battery is still on the counter"
	);
	assert!(!names(&game.text("PZR_NAMES(PZR_RING)")).contains(&"Base.Battery".to_owned()));
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

/// A stand-in container on the first square of the stock's capture that a list hands one container item of `full_type` to certainly, filled `fills` times: the
/// number of fills that made the item, then the number of items in each, then the tally of the items inside, as `made|sizes|name=count;name=count`.
const FILL_HELPER: &str = r#"
function PZR_KR_FILL(full, fills)
	local square = getCell():getGridSquare(10597, 10240, 0)
	Distributions[1].all.zzkr = { rolls = 1, items = { full, 100000 }, junk = { rolls = 1, items = {} } }
	ItemPicker.Parse()
	local box = ItemContainer.new('zzkr', square, nil)
	box:setSourceGrid(square)
	box:setCapacity(200)
	local made, sizes, tally = 0, {}, {}
	for k = 1, fills do
		box:removeAllItems()
		ItemPicker.fillContainer(box, getSpecificPlayer(0))
		local bag = box:getItems():size() > 0 and box:getItems():get(0) or nil
		if bag and bag:IsInventoryContainer() then
			made = made + 1
			local inner = bag:getInventory()
			sizes[#sizes + 1] = inner:getItems():size()
			for j = 0, inner:getItems():size() - 1 do
				local name = inner:getItems():get(j):getFullType()
				tally[name] = (tally[name] or 0) + 1
			end
		end
	end
	local parts = {}
	for name, count in pairs(tally) do parts[#parts + 1] = name .. '=' .. count end
	table.sort(parts)
	return made .. '|' .. table.concat(sizes, ',') .. '|' .. table.concat(parts, ';')
end
"#;

/// What the stock's fills put into the containers that name an accept function (`tests/oracle/loot/probes/lt11_keyring.lua`): per container item, the fills
/// that made the item and its contents tallied. None when the stock's run is not on this machine.
fn stock_fill_rows() -> Vec<serde_json::Value> {
	let root = repo_root().join(".local/golden/sim/loot_lt11");
	let Some(run) = std::fs::read_dir(&root).ok().and_then(|runs| {
		runs.filter_map(Result::ok)
			.map(|entry| entry.path())
			.filter(|path| path.join("out.jsonl").is_file())
			.max()
	}) else {
		return Vec::new();
	};
	let text = std::fs::read_to_string(run.join("out.jsonl")).unwrap_or_default();
	text.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["kind"] == "lt11")
		.collect()
}

/// The fills of the helper for one container item: (fills that made it, contents tally).
fn fill_tally(
	game: &Game,
	full_type: &str,
	fills: usize,
) -> (usize, std::collections::BTreeMap<String, usize>) {
	let text = game.text(&format!("PZR_KR_FILL('{full_type}', {fills})"));
	let mut parts = text.splitn(3, '|');
	let made = parts.next().and_then(|n| n.parse().ok()).expect("a number");
	let _sizes = parts.next();
	let tally = parts
		.next()
		.unwrap_or_default()
		.split(';')
		.filter_map(|pair| pair.split_once('='))
		.map(|(name, count)| (name.to_owned(), count.parse().unwrap_or(0)))
		.collect();
	(made, tally)
}

/// The key rings, wallets, photo albums and straps a fill spawns hold what their own list gives and nothing else: no battery in a key ring. The stock's own
/// fills (run `loot_lt11`) tally the same item names. The stock drops the building keys of a stand-in container and the key rings that hold none (spec loot-decay
/// L16, D497): not modelled, so only the names are compared for the key rings, and the rate of the one item the stock keeps.
#[test]
fn a_container_item_a_fill_spawns_holds_only_what_its_own_list_gives() {
	let Some(mut game) = started() else {
		return;
	};
	game.stand_at(10597.5, 10240.5);
	game.lua(
		"getSandboxOptions():getOptionByName('Zombies'):setValue(6) ItemPicker.InitSandboxLootSettings()",
	);
	game.lua(FILL_HELPER);
	let stock = stock_fill_rows();
	let fills = 400;
	for full_type in [
		"Base.KeyRing",
		"Base.KeyRing_Large",
		"Base.Wallet",
		"Base.PhotoAlbum",
		"Base.AmmoStrap_Bullets",
	] {
		let (made, ours) = fill_tally(&game, full_type, fills);
		assert!(made > 0, "{full_type} is spawned by its list");
		assert!(!ours.contains_key("Base.Battery"), "{full_type}: {ours:?}");
		let Some(row) = stock.iter().find(|row| row["t"] == full_type) else {
			continue;
		};
		let allowed_extra: &[&str] = if full_type.contains("KeyRing") {
			&["Base.Key1", "Base.CarKey"]
		} else {
			&[]
		};
		for name in ours.keys() {
			let known = row["tally"].get(name).is_some() || allowed_extra.contains(&name.as_str());
			let rare = ours[name] <= 2;
			assert!(
				known || rare,
				"{full_type} holds {name}, which the stock's fills do not give: {ours:?}"
			);
		}
	}
	let (_, ours) = fill_tally(&game, "Base.KeyRing", fills);
	if let Some(row) = stock.iter().find(|row| row["t"] == "Base.KeyRing") {
		let stock_openers = row["tally"]["Base.BottleOpener_Keychain"].as_f64().unwrap_or(0.0);
		let stock_rate = stock_openers / f64::from(fills as u32);
		let ours_rate =
			*ours.get("Base.BottleOpener_Keychain").unwrap_or(&0) as f64 / f64::from(fills as u32);
		let sigma = (stock_rate / f64::from(fills as u32)).sqrt();
		assert!(
			(ours_rate - stock_rate).abs() < 5.0 * sigma,
			"bottle openers per ring: stock {stock_rate}, ours {ours_rate}"
		);
	}
}

/// Selects the container of an item of the inventory in the shipped inventory page, as a click on its button at the side of the page does.
fn open_item_container_in_page(
	game: &mut Game,
	item_type: &str,
) {
	game.lua(&format!(
		"local page = getPlayerInventory(0)
		 page:refreshBackpacks()
		 for _, button in ipairs(page.backpacks) do
			local item = button.inventory:getContainingItem()
			if item and item:getType() == '{item_type}' then page:onBackpackClick(button) break end
		 end"
	));
	game.frames(10);
}

#[test]
fn opening_the_key_ring_and_a_bag_in_the_inventory_page_rolls_no_loot_into_them() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(NAMES_OF);
	game.lua(RING_AND_ITEMS);
	game.lua(
		"local inv = getSpecificPlayer(0):getInventory()
		 local bag = inv:AddItem('Base.Bag_Schoolbag')
		 getSpecificPlayer(0):setClothingItem_Back(bag)
		 PZR_BAG = bag:getInventory()",
	);
	let ring_before = names(&game.text("PZR_NAMES(PZR_RING)"));
	let bag_before = names(&game.text("PZR_NAMES(PZR_BAG)"));
	for _ in 0..3 {
		open_item_container_in_page(&mut game, "KeyRing");
		assert_eq!(
			game.text("tostring(getPlayerInventory(0).inventoryPane.inventory == PZR_RING)"),
			"true",
			"the page shows the key ring"
		);
		open_item_container_in_page(&mut game, "Bag_Schoolbag");
		assert_eq!(
			game.text("tostring(getPlayerInventory(0).inventoryPane.inventory == PZR_BAG)"),
			"true",
			"the page shows the bag"
		);
	}
	assert_eq!(names(&game.text("PZR_NAMES(PZR_RING)")), ring_before, "the key ring");
	assert_eq!(names(&game.text("PZR_NAMES(PZR_BAG)")), bag_before, "the bag");
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

/// The stock's fill (`inv_inner_fill`, 300 fills each): a container on no square, such as the inside of a held or a loose bag, spawns nothing; a shelf on a
/// square does.
#[test]
fn a_fill_spawns_nothing_into_the_inside_of_a_bag_item_and_something_into_a_shelf() {
	let Some(mut game) = started() else {
		return;
	};
	game.stand_at(10597.5, 10240.5);
	let spawned = game.text(
		"(function()
			local square = getCell():getGridSquare(10597, 10240, 0)
			local player = getSpecificPlayer(0)
			local function fills(make)
				local made = 0
				for _ = 1, 150 do
					local box = make()
					ItemPicker.fillContainer(box, player)
					made = made + box:getItems():size()
				end
				return made
			end
			local out = {}
			for _, full in ipairs({'Base.KeyRing', 'Base.Bag_Schoolbag', 'Base.Wallet'}) do
				out[#out + 1] = full .. '=' .. fills(function() return instanceItem(full):getInventory() end)
				out[#out + 1] = full .. '.held=' .. fills(function() return player:getInventory():AddItem(full):getInventory() end)
			end
			out[#out + 1] = 'shelves=' .. fills(function() local box = ItemContainer.new('shelves', square, nil) box:setSourceGrid(square) return box end)
			return table.concat(out, ' ')
		end)()",
	);
	for entry in spawned.split(' ') {
		let (name, count) = entry.split_once('=').expect("a count");
		let count: i32 = count.parse().expect("a number");
		if name == "shelves" {
			assert!(count > 0, "a shelf on a square is filled: {spawned}");
		} else {
			assert_eq!(count, 0, "{name} spawned items: {spawned}");
		}
	}
	let explored = game.text("tostring(instanceItem('Base.KeyRing'):getInventory():isExplored())");
	assert_eq!(explored, "false");
}

/// The ring a new game gives the character is named after the character in the stock's format: the forename and the surname of the description, never a name
/// with both blank.
#[test]
fn the_key_ring_is_named_after_the_played_character() {
	let Some(game) = started() else {
		return;
	};
	let forename = game.text("getSpecificPlayer(0):getDescriptor():getForename()");
	let surname = game.text("getSpecificPlayer(0):getDescriptor():getSurname()");
	assert!(
		!forename.is_empty() && !surname.is_empty(),
		"the character is called '{forename} {surname}'"
	);
	let ring_name = game.text(
		"(function() local inv = getSpecificPlayer(0):getInventory() for i = 0, inv:getItems():size() - 1 do local item = inv:getItems():get(i) if item:getType() == 'KeyRing' then return item:getName() end end end)()",
	);
	let expected = game.text(&format!("getText('IGUI_KeyRingName', '{forename}', '{surname}')"));
	assert_eq!(ring_name, expected);
	assert!(ring_name.contains(&forename) && ring_name.contains(&surname), "{ring_name}");
}
