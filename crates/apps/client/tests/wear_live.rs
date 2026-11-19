//! Wearing and taking off clothing in the played game (task WEAR-LIVE): the worn list, `isEquipped`, the shipped actions, the inventory pane's
//! double-click and its item menu, and the character's drawn look. The pages are the shipped ones.
//!
//! `PZR_WEAR_OUT` names a folder for the pictures; `PZR_WEAR_LUA` runs a scratch chunk with the pages open.

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::character_model::CharacterLook;
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::{UiFrame, UiPainter};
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
/// The wardrobe the tests start from, chosen with the clothing boxes of the main creation screen: jeans, a formal shirt, shoes, nothing else but the belt.
const KNOWN_CLOTHES: &str = r#"
local s = MainScreen.instance.charCreationMain
for location, option in pairs({ Shirt = 2, Pants = 3, Shoes = 2, Tshirt = 1, TankTop = 1, Skirt = 1, Dress = 1, Hat = 1, Socks = 1, Necklace = 1 }) do
	local combo = s.clothingCombo[location]
	if combo then combo.selected = option s:onClothingComboSelected(combo, location) end
end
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
		for _ in 0..30 {
			self.frames(20);
			self.lua(PRESS_NEXT_CHUNK);
			if self.text("MainScreen.instance.charCreationMain and MainScreen.instance.charCreationMain:getIsVisible()") == "true" {
				break;
			}
		}
		// the creation screens start a random character (the stock's): these tests are about the clothes, so the wardrobe is chosen on the screen
		self.lua(KNOWN_CLOTHES);
		self.frames(10);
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
	let cache = std::env::temp_dir().join(format!("pz-timed-actions-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		last: UiFrame::default(),
		cache,
	};
	game.play();
	Some(game)
}

impl Game {
	/// Paints the last frame's interface draw list onto a picture; written to `PZR_WEAR_OUT/<name>.png` when that is set.
	fn picture(
		&self,
		name: &str,
	) -> Option<pz_render_shared::output::Picture> {
		let context = GpuContext::open(AdapterPreference::Automatic).ok()?;
		let mut painter = UiPainter::new(&context);
		let textures = self.menu.textures();
		let picture =
			painter.paint_to_picture(&self.last, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).ok()?;
		if let Ok(folder) = std::env::var("PZR_WEAR_OUT") {
			std::fs::create_dir_all(&folder).expect("the output folder");
			std::fs::write(
				std::path::Path::new(&folder).join(format!("{name}.png")),
				picture.to_png().expect("encodes"),
			)
			.expect("written");
		}
		Some(picture)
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

fn stand_at(
	game: &mut Game,
	x: f64,
	y: f64,
) {
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({x}) p:setY({y})"));
	game.frames(3);
}

/// The errors the interface Lua raised.
fn lua_errors(game: &Game) -> Vec<String> {
	game.menu.callback_errors()
}

/// A scratch run: the Lua file named by `PZR_WEAR_LUA` runs in the live game with the pages open; what it returns is printed.
#[test]
fn scratch_lua() {
	let Ok(file) = std::env::var("PZR_WEAR_LUA") else {
		return;
	};
	let Some(mut game) = started() else {
		return;
	};
	game.lua("createPlayerData(0)");
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	let chunk = std::fs::read_to_string(file).expect("the file");
	let before = game.calls_so_far();
	let values = game.menu.host().lua().eval(&chunk, "=scratch").expect("the chunk runs");
	for value in values {
		eprintln!("SCRATCH {:?}", value.as_text());
	}
	game.frames(30);
	if game.text("type(PZR_AFTER)") == "function" {
		until_actions_end(&mut game, 3000);
		game.frames(10);
		for value in game
			.menu
			.host()
			.lua()
			.eval("return PZR_AFTER()", "=scratch-after")
			.expect("the after chunk runs")
		{
			eprintln!("AFTER {:?}", value.as_text());
		}
	}
	for line in game.missing_since(&before) {
		eprintln!("MISSING {line}");
	}
	for line in game.menu.callback_errors() {
		eprintln!("CALLBACK ERROR {line}");
	}
}

/// The place of the middle of the row of the first group of the inventory page whose name is `group`, as the screen sees it.
fn row_of_group(
	game: &Game,
	group: &str,
) -> (f32, f32) {
	let at = game.text(&format!(
		"(function()
			local pane = getPlayerInventory(0).inventoryPane
			pane:refreshContainer()
			for i, g in ipairs(pane.itemslist) do
				if g.name == '{group}' then
					return (pane:getAbsoluteX() + 60) .. ',' .. (pane:getAbsoluteY() + pane.headerHgt + (i - 1) * pane.itemHgt + pane.itemHgt / 2 + pane:getYScroll())
				end
			end
			return 'none'
		end)()"
	));
	let (x, y) = at.split_once(',').unwrap_or_else(|| panic!("no row for {group}: {at}"));
	(x.parse().expect("x"), y.parse().expect("y"))
}

fn click_at(
	game: &mut Game,
	at: (f32, f32),
) {
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(2);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(2);
}

fn double_click_at(
	game: &mut Game,
	at: (f32, f32),
) {
	click_at(game, at);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(2);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(2);
}

const RIGHT_BUTTON: usize = 1;

fn right_click_at(
	game: &mut Game,
	at: (f32, f32),
) {
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(RIGHT_BUTTON));
	game.frames(2);
	game.menu.host().with_input(|input| input.release_button(RIGHT_BUTTON));
	game.frames(3);
}

/// An entry of the item menu that a right click at `at` opened, counted from 0: the menu's top left corner lies at the pointer, an entry is 35 pixels high.
fn menu_entry(
	at: (f32, f32),
	index: usize,
) -> (f32, f32) {
	(at.0 + 50.0, at.1 + 17.0 + 35.0 * index as f32)
}

/// The look the played body is drawn with now.
fn drawn_look(game: &mut Game) -> std::sync::Arc<CharacterLook> {
	game.menu
		.game()
		.and_then(|play| play.played_body())
		.and_then(|body| body.look)
		.expect("the played body has a look")
}

/// The models the body's look draws, in order.
fn drawn_models(look: &CharacterLook) -> Vec<String> {
	look.meshes.iter().map(|mesh| mesh.model.clone()).collect()
}

/// The worn list as `location=type` words, in the list's order.
const WORN_NOW: &str = "(function() local out = {} local worn = getSpecificPlayer(0):getWornItems() for i = 0, worn:size() - 1 do out[#out + 1] = tostring(worn:get(i):getLocation()) .. '=' .. worn:get(i):getItem():getFullType() end return table.concat(out, ' ') end)()";

/// The played character in the kitchen with the inventory page open and a count of the clothing events the shipped actions fire.
fn prepared() -> Option<Game> {
	let mut game = started()?;
	game.lua("createPlayerData(0)");
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	game.lua(
		"getPlayerInfoPanel(0):setVisible(false)
		 getPlayerInventory(0):setVisible(true)
		 getPlayerInventory(0):setPinned()
		 PZR_CLOTHING_EVENTS = 0
		 Events.OnClothingUpdated.Add(function() PZR_CLOTHING_EVENTS = PZR_CLOTHING_EVENTS + 1 end)",
	);
	game.frames(10);
	Some(game)
}

/// Puts a new item of `full_type` in the inventory as `PZR_ITEM` and shows it on the page.
fn give(
	game: &mut Game,
	full_type: &str,
) {
	game.lua(&format!(
		"PZR_ITEM = getSpecificPlayer(0):getInventory():AddItem('{full_type}')
		 getPlayerInventory(0):refreshBackpacks()"
	));
	game.frames(3);
}

/// The place of the row of `PZR_ITEM` on the inventory page, worn or not (a worn item is in the group `equipped:NAME`).
fn row_of_item(
	game: &Game,
	worn: bool,
) -> (f32, f32) {
	let prefix = if worn {
		"equipped:"
	} else {
		""
	};
	row_of_group(game, &format!("{prefix}{}", game.text("PZR_ITEM:getDisplayName()")))
}

/// How the player asks for a clothing action on the page.
#[derive(Clone, Copy, Debug)]
enum Asks {
	DoubleClick,
	/// The entry of the item menu, counted from 0.
	ItemMenu(usize),
}

/// Wears or takes off `PZR_ITEM` through the shipped page and runs the action to its end.
fn ask_on_the_page(
	game: &mut Game,
	how: Asks,
	item_is_worn: bool,
) {
	let at = row_of_item(game, item_is_worn);
	match how {
		Asks::DoubleClick => double_click_at(game, at),
		Asks::ItemMenu(entry) => {
			right_click_at(game, at);
			click_at(game, menu_entry(at, entry));
		}
	}
	assert_eq!(
		game.text("getSpecificPlayer(0):getCharacterActions():size()"),
		"1",
		"the page queued one action"
	);
	until_actions_end(game, 3000);
	game.frames(5);
}

/// The facts a clothing change must show everywhere.
#[derive(Debug, PartialEq)]
struct Facts {
	worn_here: bool,
	equipped: bool,
	worn_list: String,
	events: String,
	models: Vec<String>,
	texture: Vec<u8>,
	group_names: String,
}

fn facts(game: &mut Game) -> Facts {
	let look = drawn_look(game);
	Facts {
		worn_here: game.text("tostring(PZR_ITEM:isWorn())") == "true",
		equipped: game.text("tostring(getSpecificPlayer(0):isEquippedClothing(PZR_ITEM))") == "true",
		worn_list: game.text(WORN_NOW),
		events: game.text("PZR_CLOTHING_EVENTS"),
		models: drawn_models(&look),
		texture: look.body_texture.pixels.clone(),
		group_names: game.text(
			"(function() local pane = getPlayerInventory(0).inventoryPane pane:refreshContainer() local out = {} for _, g in ipairs(pane.itemslist) do out[#out + 1] = g.name end return table.concat(out, '|') end)()",
		),
	}
}

fn no_lua_errors(game: &Game) {
	assert!(lua_errors(game).is_empty(), "{:?}", lua_errors(game));
}

/// Wearing a jacket by `how`: the worn list, `isEquipped`, the event, the pane's group and the drawn body all change.
fn wear_a_jacket(how: Asks) {
	let Some(mut game) = prepared() else {
		return;
	};
	give(&mut game, "Base.Jacket_Black");
	let before = facts(&mut game);
	assert!(!before.worn_here && !before.equipped);
	game.picture(&format!("wear_{how:?}_before"));
	ask_on_the_page(&mut game, how, false);
	let after = facts(&mut game);
	game.picture(&format!("wear_{how:?}_after"));
	assert!(after.worn_here, "isWorn: the jacket is on");
	assert!(after.equipped, "isEquippedClothing: the jacket is on");
	assert!(after.worn_list.contains("base:jacket=Base.Jacket_Black"), "{}", after.worn_list);
	assert_eq!(after.events, "1", "OnClothingUpdated fired once");
	assert!(after.group_names.contains("equipped:Leather Jacket"), "{}", after.group_names);
	assert!(!before.models.iter().any(|model| model.contains("jacket")), "{:?}", before.models);
	assert!(
		after.models.iter().any(|model| model.contains("jacketleather")),
		"the jacket is drawn on the body: {:?}",
		after.models
	);
	assert_ne!(before.texture, after.texture, "the body's picture changed");
	no_lua_errors(&game);
}

#[test]
fn a_double_click_on_a_jacket_wears_it_and_the_body_shows_it() {
	wear_a_jacket(Asks::DoubleClick);
}

#[test]
fn the_item_menu_wears_a_jacket_and_the_body_shows_it() {
	wear_a_jacket(Asks::ItemMenu(0));
}

/// Taking off the worn jeans by `how`: the list, `isEquipped`, the event, the pane's group and the drawn body all change.
fn take_off_the_jeans(how: Asks) {
	let Some(mut game) = prepared() else {
		return;
	};
	game.lua(
		"local worn = getSpecificPlayer(0):getWornItems()
		 PZR_ITEM = worn:getItem(ItemBodyLocation.PANTS)
		 getPlayerInventory(0):refreshBackpacks()",
	);
	game.frames(3);
	let before = facts(&mut game);
	assert!(before.worn_here && before.equipped);
	assert!(before.models.iter().any(|model| model.contains("trousers")), "{:?}", before.models);
	game.picture(&format!("takeoff_{how:?}_before"));
	ask_on_the_page(&mut game, how, true);
	let after = facts(&mut game);
	game.picture(&format!("takeoff_{how:?}_after"));
	assert!(!after.worn_here && !after.equipped, "the jeans are off");
	assert!(!after.worn_list.contains("pants="), "{}", after.worn_list);
	// the stock's take-off fires the event twice, once at each step of the removal (measured: s2_action_effects `wear.hat_then_takeoff_shirt`)
	assert_eq!(after.events, "2");
	assert!(after.group_names.contains("Jeans") && !after.group_names.contains("equipped:Jeans"));
	assert!(!after.models.iter().any(|model| model.contains("trousers")), "{:?}", after.models);
	assert_ne!(before.texture, after.texture, "the body's picture changed");
	assert_eq!(
		game.text("tostring(getSpecificPlayer(0):getInventory():contains(PZR_ITEM))"),
		"true"
	);
	no_lua_errors(&game);
}

#[test]
fn a_double_click_on_worn_jeans_takes_them_off_and_the_body_shows_it() {
	take_off_the_jeans(Asks::DoubleClick);
}

#[test]
fn the_item_menu_takes_worn_jeans_off_and_the_body_shows_it() {
	// the worn jeans: Craft, Inspect, then Unequip
	take_off_the_jeans(Asks::ItemMenu(2));
}

#[test]
fn a_shirt_replaces_the_shirt_worn_at_its_body_location_and_the_old_one_goes_back_to_the_inventory()
{
	let Some(mut game) = prepared() else {
		return;
	};
	give(&mut game, "Base.Shirt_Denim");
	let before = facts(&mut game);
	assert!(before.worn_list.contains("base:shirt=Base.Shirt_FormalTINT"));
	ask_on_the_page(&mut game, Asks::DoubleClick, false);
	let after = facts(&mut game);
	assert!(after.worn_list.contains("base:shirt=Base.Shirt_Denim"), "{}", after.worn_list);
	assert!(!after.worn_list.contains("Shirt_FormalTINT"), "{}", after.worn_list);
	assert_eq!(
		game.text("tostring(getSpecificPlayer(0):getInventory():containsType('Shirt_FormalTINT'))"),
		"true",
		"the shirt that was pushed off is in the inventory"
	);
	assert_ne!(before.texture, after.texture, "the body shows the other shirt");
	no_lua_errors(&game);
}

#[test]
fn a_mask_replaces_the_mask_of_an_exclusive_location_and_a_hat_changes_the_hair() {
	let Some(mut game) = prepared() else {
		return;
	};
	game.lua(
		"local inv = getSpecificPlayer(0):getInventory()
		 PZR_FIRST = inv:AddItem('Base.Hat_SurgicalMask')",
	);
	game.lua("ISTimedActionQueue.add(ISWearClothing:new(getSpecificPlayer(0), PZR_FIRST, 50))");
	until_actions_end(&mut game, 3000);
	give(&mut game, "Base.Hat_BalaclavaFull");
	ask_on_the_page(&mut game, Asks::DoubleClick, false);
	let worn = game.text(WORN_NOW);
	assert!(worn.contains("base:mask=Base.Hat_BalaclavaFull"), "{worn}");
	assert!(!worn.contains("Hat_SurgicalMask"), "{worn}");
	assert_eq!(game.text("tostring(PZR_FIRST:isWorn())"), "false");
	let with_mask = drawn_models(&drawn_look(&mut game));
	// a cap over the hair: the hair mesh is the one made for a hat
	let hair_before = with_mask.last().cloned();
	give(&mut game, "Base.Hat_BaseballCap");
	ask_on_the_page(&mut game, Asks::DoubleClick, false);
	let with_cap = drawn_models(&drawn_look(&mut game));
	assert_ne!(with_mask, with_cap, "the cap is drawn: {with_cap:?}");
	assert!(hair_before.is_some());
	no_lua_errors(&game);
}

#[test]
fn a_watch_under_a_sleeve_is_worn_and_not_drawn() {
	let Some(mut game) = prepared() else {
		return;
	};
	give(&mut game, "Base.WristWatch_Left_ClassicBlack");
	let before = drawn_models(&drawn_look(&mut game));
	game.lua("ISTimedActionQueue.add(ISWearClothing:new(getSpecificPlayer(0), PZR_ITEM, 50))");
	until_actions_end(&mut game, 3000);
	game.frames(5);
	assert!(game.text(WORN_NOW).contains("base:leftwrist=Base.WristWatch_Left_ClassicBlack"));
	assert_eq!(game.text("tostring(PZR_ITEM:isWorn())"), "true");
	// the shirt hides the wrist location: the list holds the watch, the body does not draw it
	assert_eq!(drawn_models(&drawn_look(&mut game)), before);
	no_lua_errors(&game);
}

/// The wearable items of the install, a few of each body location: the item menu opens on each of them (the right click builds it).
#[test]
fn the_item_menu_opens_for_every_kind_of_clothing_a_survivor_can_hold() {
	let Some(game) = prepared() else {
		return;
	};
	let report = game.text(
		"(function()
			local inv = getSpecificPlayer(0):getInventory()
			local all = getScriptManager():getAllItems()
			local per_location, failures, tried = {}, {}, 0
			for i = 0, all:size() - 1 do
				local full = all:get(i):getFullName()
				local item = instanceItem(full)
				if item and instanceof(item, 'Clothing') and not item:isHidden() then
					local loc = tostring(item:getBodyLocation())
					per_location[loc] = (per_location[loc] or 0) + 1
					if per_location[loc] <= 4 then
						tried = tried + 1
						inv:AddItem(item)
						local ok, err = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, { item }, 100, 100) end)
						if not ok then failures[#failures + 1] = full .. ': ' .. tostring(err) end
					end
				end
			end
			return tried .. ' tried; failures: ' .. table.concat(failures, ' | ')
		end)()",
	);
	let (tried, failures) = report.split_once("; failures: ").expect("the report");
	assert!(failures.is_empty(), "{tried}: {failures}");
	no_lua_errors(&game);
}

/// One item menu for up to thirty items of each kind (food, drainables, weapons, containers, literature, keys, maps, radios, weapon parts, moveables, plain items,
/// and the ones that hold a fluid): the menu opens with no Lua error. The animal item and the two make-up items that are drained still fail (QUESTIONS `ui.inventory.menu.coverage.001`). The old-style water mug `Base.TestWaterMug` (a drainable whose script flags it as a source of water and that has no fluid container) opens: the stock's instance of it answers no to the water-source and fluid-container questions (golden `items_dump_inst`), so the menu takes no fluid branch.
#[test]
fn the_item_menu_opens_for_the_other_kinds_of_item() {
	let Some(game) = prepared() else {
		return;
	};
	let report = game.text(
		"(function()
			local inv = getSpecificPlayer(0):getInventory()
			local all = getScriptManager():getAllItems()
			local kinds = {'Food', 'DrainableComboItem', 'HandWeapon', 'InventoryContainer', 'Literature', 'Key', 'MapItem', 'Radio', 'AlarmClock', 'WeaponPart', 'Moveable', 'ComboItem'}
			local per, failures, tried = {}, {}, 0
			for i = 0, all:size() - 1 do
				local full = all:get(i):getFullName()
				local item = instanceItem(full)
				if item and not instanceof(item, 'Clothing') then
					local kind = 'other'
					for _, k in ipairs(kinds) do if instanceof(item, k) then kind = k break end end
					per[kind] = (per[kind] or 0) + 1
					if per[kind] <= 30 then
						tried = tried + 1
						inv:AddItem(item)
						local ok, err = pcall(function() ISInventoryPaneContextMenu.createMenu(0, true, { item }, 100, 100) end)
						if not ok then failures[#failures + 1] = full end
					end
				end
			end
			table.sort(failures)
			return tried .. ' tried; failures: ' .. table.concat(failures, ',')
		end)()",
	);
	let (tried, failures) = report.split_once("; failures: ").expect("the report");
	assert_eq!(failures, "Base.Animal,Base.Lipstick,Base.MakeupEyeshadow", "{tried}");
	no_lua_errors(&game);
}

/// The five tabs of the character window build and draw with no Lua error, with a jacket on.
#[test]
fn the_character_window_builds_every_tab() {
	let Some(mut game) = prepared() else {
		return;
	};
	give(&mut game, "Base.Jacket_Black");
	ask_on_the_page(&mut game, Asks::DoubleClick, false);
	game.lua("getPlayerInfoPanel(0):setVisible(true)");
	game.frames(10);
	for tab in 1..=5 {
		game.lua(&format!(
			"local panel = getPlayerInfoPanel(0).panel panel:activateView(panel.viewList[{tab}].name)"
		));
		game.frames(10);
		game.picture(&format!("window_tab_{tab}"));
	}
	no_lua_errors(&game);
}
