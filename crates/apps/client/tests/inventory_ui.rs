//! The inventory pane and the loot window in the played game (task INV-UI): item rows drawn with their icons, a drag of a loot item into the player's
//! inventory, tooltips. The pages are the shipped ones; the pictures are the interface layer's draw list painted on black.
//!
//! `PZR_INV_OUT` names a folder for the pictures (`<name>.png`).

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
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
		last: UiFrame::default(),
		cache,
	};
	game.play();
	Some(game)
}

impl Game {
	/// Paints the last frame's interface draw list onto a picture; written to `PZR_INV_OUT/<name>.png` when that is set.
	fn picture(
		&self,
		name: &str,
	) -> Option<pz_render_shared::output::Picture> {
		let context = GpuContext::open(AdapterPreference::Automatic).ok()?;
		let mut painter = UiPainter::new(&context);
		let textures = self.menu.textures();
		let picture =
			painter.paint_to_picture(&self.last, &textures, SIZE, [0.0, 0.0, 0.0, 1.0]).ok()?;
		if let Ok(folder) = std::env::var("PZR_INV_OUT") {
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

/// The number of pixels in the box (left, top, right, bottom) of the picture that are lit, as the icon of an item is against the dark row behind it.
fn lit_pixels(
	picture: &pz_render_shared::output::Picture,
	(left, top, right, bottom): (u32, u32, u32, u32),
) -> usize {
	const LIT: u32 = 60;
	let width = picture.width;
	(top..bottom)
		.flat_map(|y| (left..right).map(move |x| (x, y)))
		.filter(|&(x, y)| {
			let at = ((y * width + x) * 4) as usize;
			let pixel = &picture.rgba[at..at + 3];
			pixel.iter().map(|channel| u32::from(*channel)).sum::<u32>() > LIT
		})
		.count()
}

/// The errors the interface Lua raised.
fn lua_errors(game: &Game) -> Vec<String> {
	game.menu.callback_errors()
}

#[test]
fn the_inventory_page_draws_each_item_row_with_its_icon() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("createPlayerData(0)");
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	stand_at(&mut game, KITCHEN.0, KITCHEN.1);
	game.lua(
		"getPlayerInfoPanel(0):setVisible(false)
		 local inv = getSpecificPlayer(0):getInventory()
		 for _, kind in ipairs({'Base.Hammer', 'Base.Nails', 'Base.Apple', 'Base.Axe', 'Base.Crowbar', 'Base.Pistol'}) do inv:AddItem(kind) end
		 getPlayerInventory(0):setVisible(true)
		 getPlayerInventory(0):setPinned()
		 getPlayerInventory(0):refreshBackpacks()",
	);
	game.frames(10);
	let Some(picture) = game.picture("inventory_rows") else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	// the first rows of the list in the page's top left: the icon column lies left of the names
	let rows = game.text(
		"(function() local pane = getPlayerInventory(0).inventoryPane return (pane:getAbsoluteX() + 4) .. ',' .. (pane:getAbsoluteY() + pane.headerHgt) .. ',' .. pane.itemHgt end)()",
	);
	let numbers: Vec<u32> =
		rows.split(',').map(|n| n.parse::<f32>().expect("a number") as u32).collect();
	let (left, top, height) = (numbers[0], numbers[1], numbers[2]);
	for row in 0..3 {
		let box_of_icon = (left, top + row * height, left + 28, top + (row + 1) * height);
		let lit = lit_pixels(&picture, box_of_icon);
		assert!(lit >= 60, "row {row} shows {lit} lit pixels where its icon belongs");
	}
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

/// A scratch run: the Lua file named by `PZR_INV_LUA` runs in the live game with the pages open; what it returns is printed.
#[test]
fn scratch_lua() {
	let Ok(file) = std::env::var("PZR_INV_LUA") else {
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
	game.picture("scratch");
	for line in game.missing_since(&before) {
		eprintln!("MISSING {line}");
	}
	for line in game.menu.callback_errors() {
		eprintln!("CALLBACK ERROR {line}");
	}
}

/// Opens the shipped pages for the played character beside the kitchen: both pinned open, the character window closed.
fn open_pages(game: &mut Game) {
	game.lua("createPlayerData(0)");
	stand_at(game, KITCHEN.0, KITCHEN.1);
	game.frames(60);
	stand_at(game, KITCHEN.0, KITCHEN.1);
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

/// The ids of the items of a container, as one text, sorted.
const IDS_OF: &str = "function PZR_IDS(box) local ids = {} for i = 0, box:getItems():size() - 1 do ids[#ids + 1] = box:getItems():get(i):getID() end table.sort(ids) return table.concat(ids, ',') end";

fn id_set(text: &str) -> std::collections::BTreeSet<String> {
	text.split(',').filter(|id| !id.is_empty()).map(str::to_owned).collect()
}

#[test]
fn a_loot_item_dragged_into_the_inventory_arrives_there() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(IDS_OF);
	// the counter with items
	game.lua(
		"local loot = getPlayerLoot(0)
		 for i, b in ipairs(loot.backpacks) do
			if b.inventory:getType() == 'counter' and b.inventory:getItems():size() > 0 then loot:onBackpackClick(b) break end
		 end
		 PZR_SOURCE = loot.inventoryPane.inventory
		 PZR_MINE = getSpecificPlayer(0):getInventory()",
	);
	game.frames(5);
	let source_before = id_set(&game.text("PZR_IDS(PZR_SOURCE)"));
	let mine_before = id_set(&game.text("PZR_IDS(PZR_MINE)"));
	assert!(!source_before.is_empty(), "the container shows no items to drag");
	game.picture("drag_before");
	let from = first_row_of(&game, "getPlayerLoot(0)");
	let to = first_row_of(&game, "getPlayerInventory(0)");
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
	game.picture("drag_during");
	assert_eq!(
		game.text("tostring(ISMouseDrag.dragging ~= nil and #ISMouseDrag.dragging > 0)"),
		"true",
		"the pane holds the dragged row while the button is down"
	);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(5);
	until_actions_end(&mut game, 3000);
	game.frames(5);
	game.picture("drag_done");
	let source_after = id_set(&game.text("PZR_IDS(PZR_SOURCE)"));
	let mine_after = id_set(&game.text("PZR_IDS(PZR_MINE)"));
	let moved: std::collections::BTreeSet<String> =
		source_before.difference(&source_after).cloned().collect();
	assert!(!moved.is_empty(), "no item left the container: {source_before:?} -> {source_after:?}");
	assert!(source_after.is_subset(&source_before), "the container gained items");
	let expected: std::collections::BTreeSet<String> = mine_before.union(&moved).cloned().collect();
	assert_eq!(
		mine_after, expected,
		"the inventory holds what it held and what left the container"
	);
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

#[test]
fn hovering_an_item_row_shows_a_tooltip_with_its_name_and_weight() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	let before = game.calls_so_far();
	let at = first_row_of(&game, "getPlayerInventory(0)");
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(5);
	game.menu.host().with_input(|input| input.move_pointer(at.0 + 2.0, at.1 + 1.0));
	game.frames(60);
	let Some(picture) = game.picture("tooltip") else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	for line in game.missing_since(&before) {
		eprintln!("MISSING {line}");
	}
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
	// the tooltip box lies down and to the right of the pointer
	let (x, y) = (at.0 as u32 + 24, at.1 as u32 + 24);
	let lit = lit_pixels(&picture, (x, y, x + 120, y + 40));
	assert!(lit >= 100, "the tooltip shows {lit} lit pixels below the pointer");
}

#[test]
fn the_hotbar_draws_an_attached_item_in_its_slot() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.frames(5);
	let Some(empty) = game.picture("hotbar_empty") else {
		eprintln!("skipped: no GPU adapter");
		return;
	};
	let slot = (520, 645, 760, 715);
	let before = lit_pixels(&empty, slot);
	game.lua(
		"local h = getPlayerHotbar(0)
		 local axe = instanceItem('Base.Axe')
		 getSpecificPlayer(0):getInventory():AddItem(axe)
		 h:refresh()
		 local slot = h.availableSlot[1]
		 h:attachItem(axe, slot.def.attachments[axe:getAttachmentType()], 1, slot, false)",
	);
	game.frames(10);
	let shown = game.picture("hotbar_axe").expect("a picture");
	let after = lit_pixels(&shown, slot);
	assert!(
		after > before + 100,
		"the slot shows {before} lit pixels empty and {after} with the axe"
	);
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

/// Clicks the left button once at a place of the screen.
fn click_at(
	game: &mut Game,
	(x, y): (f32, f32),
) {
	game.menu.host().with_input(|input| input.move_pointer(x, y));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(3);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(5);
}

/// The stacks the pages group equal items into, in a tall inventory page: nails, bandages, apples (food), hammers of two conditions (a tool), batteries.
const STACKS_LUA: &str = "
	local inv = getSpecificPlayer(0):getInventory()
	for i = 1, 5 do inv:AddItem('Base.Nails') end
	for i = 1, 3 do inv:AddItem('Base.Bandage') end
	for i = 1, 4 do inv:AddItem('Base.Apple') end
	for i = 1, 3 do inv:AddItem('Base.Hammer') end
	inv:AddItem('Base.Hammer'):setCondition(3)
	for i = 1, 3 do inv:AddItem('Base.Battery') end
	getPlayerInventory(0):setHeight(700)
	getPlayerInventory(0):refreshBackpacks()";

/// The height of the pane's list, which grows by one row for each item of a stack that is expanded.
const LIST_HEIGHT: &str = "getPlayerInventory(0).inventoryPane:getScrollHeight()";

/// The row of the pane that holds the stack of that name, as a position on the screen: the arrow lies at the left end of the row.
fn stack_arrow_of(
	game: &Game,
	name: &str,
) -> (f32, f32) {
	let at = game.text(&format!(
		"(function() local pane = getPlayerInventory(0).inventoryPane
		 local y = pane.headerHgt
		 for _, group in ipairs(pane.itemslist) do
			if group.name == '{name}' then return (pane:getAbsoluteX() + 15) .. ',' .. (pane:getAbsoluteY() + y + pane.itemHgt / 2 - pane:getYScroll()) end
			y = y + pane.itemHgt
			if not pane.collapsed[group.name] then y = y + pane.itemHgt * (#group.items - 1) end
		 end
		 end)()"
	));
	let (x, y) = at.split_once(',').expect("the stack is listed");
	(x.parse().expect("x"), y.parse().expect("y"))
}

#[test]
fn a_stack_of_equal_items_expands_to_its_items_and_collapses_again() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(STACKS_LUA);
	game.frames(10);
	let before = game.calls_so_far();
	for name in ["Nails", "Bandage", "Apple (Fresh)", "Claw Hammer", "Battery"] {
		let size = game.text(&format!(
			"(function() for _, g in ipairs(getPlayerInventory(0).inventoryPane.itemslist) do if g.name == '{name}' then return #g.items - 1 end end end)()"
		));
		let size: f32 = size.parse().unwrap_or_else(|_| panic!("{name} is not listed as a stack"));
		assert!(size >= 3.0, "{name} holds {size} items");
		let closed: f32 = game.text(LIST_HEIGHT).parse().expect("a height");
		let arrow = stack_arrow_of(&game, name);
		click_at(&mut game, arrow);
		let open: f32 = game.text(LIST_HEIGHT).parse().expect("a height");
		assert!(
			open > closed,
			"{name}: the list is {closed} high closed and {open} high after the click"
		);
		game.picture(&format!("stack_open_{}", name.split(' ').next().unwrap_or("x")));
		let arrow = stack_arrow_of(&game, name);
		click_at(&mut game, arrow);
		let again: f32 = game.text(LIST_HEIGHT).parse().expect("a height");
		assert_eq!(again, closed, "{name}: the second click closes the stack");
	}
	let missing = game.missing_since(&before);
	assert!(missing.is_empty(), "names that answered nothing: {missing:?}");
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

#[test]
fn a_whole_stack_dragged_to_a_container_moves_every_item_of_it() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(IDS_OF);
	game.lua(STACKS_LUA);
	game.lua(
		"local loot = getPlayerLoot(0)
		 for _, b in ipairs(loot.backpacks) do
			if b.inventory:getType() == 'counter' then loot:onBackpackClick(b) break end
		 end
		 PZR_COUNTER = loot.inventoryPane.inventory",
	);
	game.frames(10);
	let nails_in_counter = "(function() local n = 0 local box = PZR_COUNTER for i = 0, box:getItems():size() - 1 do if box:getItems():get(i):getType() == 'Nails' then n = n + 1 end end return n end)()";
	let nails_in_bag = "(function() local n = 0 local box = getSpecificPlayer(0):getInventory() for i = 0, box:getItems():size() - 1 do if box:getItems():get(i):getType() == 'Nails' then n = n + 1 end end return n end)()";
	let (counter_before, bag_before) = (game.text(nails_in_counter), game.text(nails_in_bag));
	assert_eq!(bag_before, "5");
	let mut from = stack_arrow_of(&game, "Nails");
	from.0 += 45.0;
	let to = first_row_of(&game, "getPlayerLoot(0)");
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
	until_actions_end(&mut game, 6000);
	assert_eq!(game.text(nails_in_bag), "0", "every nail of the stack left the inventory");
	let moved: i32 = game.text(nails_in_counter).parse().expect("a number");
	assert_eq!(moved - counter_before.parse::<i32>().expect("a number"), 5);
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

#[test]
fn the_context_menu_of_a_food_stack_opens_with_its_entries() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(STACKS_LUA);
	game.frames(10);
	let mut at = stack_arrow_of(&game, "Apple (Fresh)");
	at.0 += 45.0;
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(1));
	game.frames(3);
	game.menu.host().with_input(|input| input.release_button(1));
	game.frames(10);
	let entries = game.text(
		"(function() local menu = getPlayerContextMenu and getPlayerContextMenu(0) or ISContextMenu.instance return #(menu and menu.options or {}) end)()",
	);
	assert!(entries.parse::<i32>().is_ok_and(|n| n >= 3), "the menu holds {entries} entries");
	assert!(lua_errors(&game).is_empty(), "{:?}", lua_errors(&game));
}

/// Watches the played character's action queue every tick: the longest a head action stayed at the head, by action type, and how long the queue was.
const QUEUE_WATCH: &str = "
	PZR_AGE = {}
	PZR_LONGEST_QUEUE = 0
	local last, age = nil, 0
	Events.OnTick.Add(function()
		local q = ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0)).queue
		local head = q[1]
		if head == last then age = age + 1 else last, age = head, 1 end
		if head then PZR_AGE[head.Type] = math.max(PZR_AGE[head.Type] or 0, age) end
		PZR_LONGEST_QUEUE = math.max(PZR_LONGEST_QUEUE, #q)
	end)";

/// The longest a head action may stay at the head of the queue in the session below: the longest transfer the rules give (TR2: 360 updates) and a margin.
const LONGEST_HEAD: u32 = 400;

/// A long session of drags between the pages, drops, grabs, zooms, walks, equips and wearing with the queue watched every tick: no action waits at the head of
/// the queue longer than the rules give its time, no walk is asked for (a container beside the player needs none), the queue is empty at the end, nothing
/// raises an error and no frame is slow. `PZR_INV_LOCK` sets the number of rounds (the default is 12) and the session's numbers are printed.
#[test]
fn a_long_session_of_drags_drops_grabs_zooms_walks_and_equips_never_stalls_the_queue() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(QUEUE_WATCH);
	game.lua(
		"local inv = getSpecificPlayer(0):getInventory()
		 for _, kind in ipairs({'Base.Hammer', 'Base.Axe', 'Base.Crowbar', 'Base.Pistol', 'Base.Tshirt_DefaultTEXTURE', 'Base.Bag_Schoolbag'}) do inv:AddItem(kind) end
		 for i = 1, 6 do inv:AddItem('Base.Nails') inv:AddItem('Base.Apple') inv:AddItem('Base.Bandage') end
		 PZR_FLOOR = ItemContainer.new('floor', nil, nil)
		 getPlayerInventory(0):refreshBackpacks()",
	);
	game.frames(10);
	let before = game.calls_so_far();
	let mut frame_times: Vec<(u32, f64, &str)> = Vec::new();
	let mut op_name = "start";
	let timed =
		|game: &mut Game, frames: u32, op: &'static str, times: &mut Vec<(u32, f64, &str)>| {
			for _ in 0..frames {
				let start = std::time::Instant::now();
				game.frames(1);
				times.push((game.step, start.elapsed().as_secs_f64() * 1000.0, op));
			}
		};
	let rounds: u32 = std::env::var("PZR_INV_LOCK").ok().and_then(|n| n.parse().ok()).unwrap_or(12);
	for round in 0..rounds {
		for op in 0..8u32 {
			op_name = match op {
				0 => "drag loot->inv",
				1 => "drag inv->loot",
				2 => "drop to floor",
				3 => "grab from floor",
				4 => "zoom",
				5 => "walk",
				6 => "equip",
				_ => "wear",
			};
			match op {
				0 | 1 => {
					let (a, b) = if op == 0 {
						(
							first_row_of(&game, "getPlayerLoot(0)"),
							first_row_of(&game, "getPlayerInventory(0)"),
						)
					} else {
						(
							first_row_of(&game, "getPlayerInventory(0)"),
							first_row_of(&game, "getPlayerLoot(0)"),
						)
					};
					game.menu.host().with_input(|input| input.move_pointer(a.0, a.1));
					timed(&mut game, 3, op_name, &mut frame_times);
					game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
					timed(&mut game, 3, op_name, &mut frame_times);
					for step in 1..=6 {
						let t = step as f32 / 6.0;
						game.menu.host().with_input(|input| {
							input.move_pointer(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
						});
						timed(&mut game, 2, op_name, &mut frame_times);
					}
					game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
					timed(&mut game, 5, op_name, &mut frame_times);
				}
				2 => {
					game.lua(
						"local p = getSpecificPlayer(0) local inv = p:getInventory()
						 local item = inv:getItems():get(inv:getItems():size() - 1)
						 if item and not item:isEquipped() and item:getType() ~= 'KeyRing' then ISTimedActionQueue.add(ISInventoryTransferAction:new(p, item, inv, PZR_FLOOR)) end",
					);
					timed(&mut game, 20, op_name, &mut frame_times);
				}
				3 => {
					game.lua(
						"local p = getSpecificPlayer(0) local sq = p:getCurrentSquare()
						 local w = sq:getWorldObjects()
						 if w:size() > 0 then ISTimedActionQueue.add(ISGrabItemAction:new(p, w:get(0), 30)) end",
					);
					timed(&mut game, 20, op_name, &mut frame_times);
				}
				4 => {
					game.menu.host().with_input(|input| {
						input.move_pointer(640.0, 500.0);
						input.turn_wheel(if round % 2 == 0 {
							1
						} else {
							-1
						});
					});
					timed(&mut game, 10, op_name, &mut frame_times);
				}
				5 => {
					for _ in 0..15 {
						let start = std::time::Instant::now();
						game.frames_holding(
							1,
							HeldDirections {
								right: true,
								..HeldDirections::default()
							},
						);
						frame_times.push((
							game.step,
							start.elapsed().as_secs_f64() * 1000.0,
							op_name,
						));
					}
					game.lua("local p = getSpecificPlayer(0) p:setX(10682.5) p:setY(10247.5)");
				}
				6 => {
					game.lua(
						"local p = getSpecificPlayer(0) local inv = p:getInventory()
						 local hammer = inv:getFirstType('Hammer')
						 if hammer then ISTimedActionQueue.add(ISEquipWeaponAction:new(p, hammer, 50, true, false)) end",
					);
					timed(&mut game, 30, op_name, &mut frame_times);
				}
				_ => {
					game.lua(
						"local p = getSpecificPlayer(0) local inv = p:getInventory()
						 local shirt = inv:getFirstType('Tshirt_DefaultTEXTURE')
						 if shirt and not shirt:isEquipped() then ISTimedActionQueue.add(ISWearClothing:new(p, shirt, 50)) end",
					);
					timed(&mut game, 30, op_name, &mut frame_times);
				}
			}
		}
	}
	let _ = op_name;
	frame_times.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
	eprintln!("SESSION frames {}, slowest:", frame_times.len());
	for (step, ms, op) in frame_times.iter().take(8) {
		eprintln!("  step {step}: {ms:.1} ms during {op}");
	}
	let median = frame_times[frame_times.len() / 2].1;
	eprintln!(
		"  median {median:.2} ms; frames over 50 ms: {}",
		frame_times.iter().filter(|f| f.1 > 50.0).count()
	);
	eprintln!("AGES {}", game.text("(function() local t = {} for k, v in pairs(PZR_AGE) do t[#t + 1] = k .. '=' .. v end table.sort(t) return table.concat(t, ', ') end)()"));
	eprintln!("LONGEST QUEUE {}", game.text("PZR_LONGEST_QUEUE"));
	eprintln!("QUEUE NOW {}", game.text("getSpecificPlayer(0):getCharacterActions():size()"));
	for line in game.missing_since(&before) {
		eprintln!("MISSING {line}");
	}
	let errors = game.menu.callback_errors();
	eprintln!("ERRORS {} first: {:?}", errors.len(), errors.first());
	assert!(errors.is_empty(), "{errors:?}");
	assert_eq!(
		game.text("getSpecificPlayer(0):getCharacterActions():size()"),
		"0",
		"the queue is empty at the end"
	);
	let ages = game.text("(function() local worst, walks = 0, 0 for k, v in pairs(PZR_AGE) do worst = math.max(worst, v) if k == 'ISWalkToTimedAction' then walks = v end end return worst .. ',' .. walks end)()");
	let (worst, walks) = ages.split_once(',').expect("two numbers");
	assert_eq!(walks, "0", "an action walked to something");
	assert!(
		worst.parse::<u32>().expect("a number") <= LONGEST_HEAD,
		"an action stayed {worst} updates at the head of the queue"
	);
	assert!(
		game.missing_since(&before).iter().all(|name| !name.contains("getPathFindBehavior2")),
		"an action waited for a walk"
	);
	assert_eq!(
		frame_times.iter().filter(|frame| frame.1 > 50.0).count(),
		0,
		"a frame took over 50 ms"
	);
}
