//! Equip, unequip and swap through the shipped Lua in the played game (task WPN-3; spec sim/weapon-equip.md WE1, WE5 to WE7, sim/timed-actions.md
//! TA40, TA41): the equip action and the inventory pane's menu run as shipped; the engine gives the hand setters with their events and the wound
//! conditions the menu asks. The stock numbers of the later tests are from the probe run `equip_held-20261117T223212Z-1a951b`
//! (`.local/golden/wpn_probes/`, `tests/oracle/player_motion/wpn_equip.lua`, report `wpn_probes_report.py --part menu|queue|live`).

#[path = "common/world_slots.rs"]
mod world_slots;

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
use world_slots::{WorldSlot, WorldSlots};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
const RIGHT_BUTTON: usize = 1;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The kitchen of the stock's capture, where the player can stand on a solid floor.
const KITCHEN: (f64, f64) = (10682.5, 10247.5);
/// More updates than the longest equip of these tests needs.
const MOST_UPDATES: u32 = 200;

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

/// The recorder every scenario uses: the events with the update they fell in and the number of items worn at that moment, and the state of the hands.
const RECORDER: &str = r#"
PZR_TICK, PZR_LOG = 0, {}
local p = getSpecificPlayer(0)
for _, name in ipairs({"OnEquipPrimary", "OnEquipSecondary", "OnClothingUpdated"}) do
	Events[name].Add(function() PZR_LOG[#PZR_LOG + 1] = name .. "@" .. PZR_TICK .. "/worn" .. p:getWornItems():size() end)
end
local function full(x) if x == nil then return "nil" end return x:getFullType() end
function PZR_HANDS()
	return "P=" .. full(p:getPrimaryHandItem()) .. " S=" .. full(p:getSecondaryHandItem()) .. " var=" .. tostring(p:getVariableString("Weapon"))
end
function PZR_EVENTS() local s = table.concat(PZR_LOG, " ") PZR_LOG = {} return s end
PZR_HAMMER, PZR_KNIFE, PZR_AXE = instanceItem("Base.Hammer"), instanceItem("Base.KitchenKnife"), instanceItem("Base.Axe")
for _, it in ipairs({PZR_HAMMER, PZR_KNIFE, PZR_AXE}) do p:getInventory():AddItem(it) end
"#;

struct Game {
	menu: LuaMenu,
	step: u32,
	last: UiFrame,
	cache: std::path::PathBuf,
	/// Held until the game is dropped; the last field, so the world is freed first.
	_world_slot: WorldSlot,
}

impl Game {
	fn frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.last = self.menu.frame(now, SIZE).expect("a frame runs");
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
		self.menu.host().lua().exec(chunk, "=equip-swap").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=equip-swap")
			.unwrap_or_else(|e| panic!("{expression}: {e}"));
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	fn text_bool(
		&self,
		expression: &str,
	) -> bool {
		self.text(expression) == "true"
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

	/// Paints the last frame's interface draw list onto a picture of `PZR_EQUIP_OUT/<name>.png` when that variable names a folder.
	fn picture(
		&self,
		name: &str,
	) {
		let Ok(folder) = std::env::var("PZR_EQUIP_OUT") else {
			return;
		};
		let Ok(context) = GpuContext::open(AdapterPreference::Automatic) else {
			return;
		};
		let mut painter = UiPainter::new(&context);
		let textures = self.menu.textures();
		let Ok(picture) =
			painter.paint_to_picture(&self.last, &textures, SIZE, [0.0, 0.0, 0.0, 1.0])
		else {
			return;
		};
		std::fs::create_dir_all(&folder).expect("the output folder");
		std::fs::write(
			std::path::Path::new(&folder).join(format!("{name}.png")),
			picture.to_png().expect("encodes"),
		)
		.expect("written");
	}

	/// Queues the action given as Lua and runs updates until the character has none left; the answer is the updates it took, the events with the
	/// update they fell in, and the hands afterwards.
	fn run(
		&mut self,
		queue: &str,
	) -> String {
		self.lua("PZR_TICK = 0 PZR_LOG = {}");
		self.lua(queue);
		let mut updates = 0;
		while updates < MOST_UPDATES
			&& self.text("getSpecificPlayer(0):getCharacterActions():size()") != "0"
		{
			updates += 1;
			self.lua(&format!("PZR_TICK = {updates}"));
			self.frames(1);
		}
		format!("{updates} [{}] {}", self.text("PZR_EVENTS()"), self.text("PZR_HANDS()"))
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

/// Games alive at once in this process: three fit in the memory cap of a test run.
static WORLDS: WorldSlots = WorldSlots::new(3);

/// Each game has a scratch folder of its own: tests that run side by side must not clear one another's.
static NEXT_CACHE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn started() -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let world_slot = WORLDS.take();
	let cache = std::env::temp_dir().join(format!(
		"pz-equip-swap-{}-{}",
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
		_world_slot: world_slot,
	};
	game.play();
	game.lua(RECORDER);
	Some(game)
}

/// The updates an action of maximum 50 takes in the played game: the multiplier of an update is 0.8 at 60 frames a second, and the action ends at the first
/// update whose total reaches its maximum (the probe's own count at multiplier 1 is 50: sim/timed-actions.md TA40, run R2 and R4).
const EQUIP_UPDATES: u32 = 63;

/// The six measured cases of the equip and unequip rows of the stock probe, as (queued Lua, updates, events with their update and the worn count, hands).
/// `{w}` stands for the number of items the played character wears: the probe's characters wore none.
const MEASURED: [(&str, &str, &str); 5] = [
	(
		"ISEquipWeaponAction:new(p, PZR_HAMMER, 50, true, false)",
		"[OnEquipPrimary@{n}/worn{w}]",
		"P=Base.Hammer S=nil var=1handed",
	),
	(
		"ISEquipWeaponAction:new(p, PZR_KNIFE, 50, false, false)",
		"[OnEquipSecondary@{n}/worn{w}]",
		"P=Base.Hammer S=Base.KitchenKnife var=1handed",
	),
	(
		"ISEquipWeaponAction:new(p, PZR_AXE, 50, true, true)",
		"[OnEquipPrimary@{n}/worn{w} OnEquipSecondary@{n}/worn{w} OnEquipPrimary@{n}/worn{w} OnEquipSecondary@{n}/worn{w}]",
		"P=Base.Axe S=Base.Axe var=2handed",
	),
	(
		"ISEquipWeaponAction:new(p, PZR_AXE, 50, true, true)",
		"[]",
		"P=Base.Axe S=Base.Axe var=2handed",
	),
	(
		"ISUnequipAction:new(p, PZR_AXE, 50)",
		"[OnClothingUpdated@{n}/worn{w} OnEquipSecondary@{n}/worn{w} OnEquipPrimary@{n}/worn{w} OnClothingUpdated@{n}/worn{w}]",
		"P=nil S=nil var=",
	),
];

// ledger: weapon.equip.live.001
#[test]
fn the_measured_equip_cases_end_as_the_stock_ends_them() {
	let Some(mut game) = started() else {
		return;
	};
	let worn = game.text("getSpecificPlayer(0):getWornItems():size()");
	for (index, (action, events, hands)) in MEASURED.iter().enumerate() {
		let already_held = index == 3;
		let updates = if already_held {
			1
		} else {
			EQUIP_UPDATES
		};
		let events = events.replace("{n}", &updates.to_string()).replace("{w}", &worn);
		let seen =
			game.run(&format!("local p = getSpecificPlayer(0) ISTimedActionQueue.add({action})"));
		assert_eq!(seen, format!("{updates} {events} {hands}"), "{action}");
	}
	assert_eq!(game.text("getSpecificPlayer(0):getInventory():contains(PZR_AXE)"), "true");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The cases of the rules of WE5 that the stock probe did not run: the Lua text decides, so the answer is the hands and the events they fire.
/// Each case is run from empty hands. (what, setup Lua, queued action, hands afterwards)
const BY_THE_RULES: [(&str, &str, &str, &str); 6] = [
	(
		"a handgun in the primary hand empties a weapon in the secondary hand",
		"PZR_HANDS_SET(nil, PZR_KNIFE)",
		"ISEquipWeaponAction:new(p, PZR_PISTOL, 50, true, false)",
		"P=Base.Pistol S=nil var=handgun",
	),
	(
		"a knife in the secondary hand empties a handgun in the primary hand",
		"PZR_HANDS_SET(PZR_PISTOL, nil)",
		"ISEquipWeaponAction:new(p, PZR_KNIFE, 50, false, false)",
		"P=nil S=Base.KitchenKnife var=",
	),
	(
		"a one-handed weapon in the primary hand empties a both-hands item in the secondary hand",
		"PZR_HANDS_SET(PZR_AXE, PZR_AXE)",
		"ISEquipWeaponAction:new(p, PZR_HAMMER, 50, true, false)",
		"P=Base.Hammer S=nil var=1handed",
	),
	(
		"a one-handed weapon in the secondary hand empties a both-hands item in the primary hand",
		"PZR_HANDS_SET(PZR_AXE, PZR_AXE)",
		"ISEquipWeaponAction:new(p, PZR_HAMMER, 50, false, false)",
		"P=nil S=Base.Hammer var=",
	),
	(
		"the item held in the other hand moves to the asked hand",
		"PZR_HANDS_SET(nil, PZR_HAMMER)",
		"ISEquipWeaponAction:new(p, PZR_HAMMER, 50, true, false)",
		"P=Base.Hammer S=nil var=1handed",
	),
	(
		"a torch does not empty the weapon of the other hand",
		"PZR_HANDS_SET(nil, PZR_KNIFE)",
		"ISEquipWeaponAction:new(p, PZR_TORCH, 50, true, false)",
		"P=Base.HandTorch S=Base.KitchenKnife var=",
	),
];

/// A hand put straight by the engine setters, and the extra items.
const RULE_ITEMS: &str = r#"
local p = getSpecificPlayer(0)
PZR_PISTOL, PZR_TORCH = instanceItem("Base.Pistol"), instanceItem("Base.HandTorch")
p:getInventory():AddItem(PZR_PISTOL) p:getInventory():AddItem(PZR_TORCH)
function PZR_HANDS_SET(primary, secondary) p:setPrimaryHandItem(primary) p:setSecondaryHandItem(secondary) PZR_EVENTS() end
"#;

// ledger: weapon.equip.result.001
#[test]
fn the_equip_results_of_the_hand_rules_follow_the_shipped_action() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(RULE_ITEMS);
	for (what, setup, action, hands) in BY_THE_RULES {
		game.lua(setup);
		game.frames(2);
		let seen =
			game.run(&format!("local p = getSpecificPlayer(0) ISTimedActionQueue.add({action})"));
		assert!(seen.ends_with(hands), "{what}: {seen}");
	}
	assert_eq!(game.text("PZR_TORCH:isActivated()"), "true", "an equipped light is switched on");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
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

fn stand_at(
	game: &mut Game,
	x: f64,
	y: f64,
) {
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({x}) p:setY({y})"));
	game.frames(3);
}

/// The names of the entries of the menu the pane opened, joined by commas (the menu texts, translated).
const MENU_NAMES: &str = "(function()
	local menu = getPlayerContextMenu and getPlayerContextMenu(0) or ISContextMenu.instance
	local names = {}
	for _, option in ipairs(menu and menu.options or {}) do names[#names + 1] = tostring(option.name) end
	return table.concat(names, '|')
end)()";

/// Right-clicks the row of the group of the item held in the Lua global `item` in the inventory page and answers the entries of the menu that opens.
fn menu_of(
	game: &mut Game,
	item: &str,
) -> String {
	let name = if item.starts_with("PZR_") {
		game.text(&format!("{item}:getName()"))
	} else {
		item.to_owned()
	};
	let name = name.as_str();
	game.lua("getPlayerInventory(0):refreshBackpacks()");
	game.frames(5);
	let at = game.text(&format!(
		"(function() local pane = getPlayerInventory(0).inventoryPane
		 local y = pane.headerHgt
		 for _, group in ipairs(pane.itemslist) do
			if group.name == '{name}' or group.name == 'equipped:{name}' then return (pane:getAbsoluteX() + 60) .. ',' .. (pane:getAbsoluteY() + y + pane.itemHgt / 2 - pane:getYScroll()) end
			y = y + pane.itemHgt
			if not pane.collapsed[group.name] then y = y + pane.itemHgt * (#group.items - 1) end
		 end
		 local names = {{}}
		 for _, group in ipairs(pane.itemslist) do names[#names + 1] = tostring(group.name) end
		 return 'missing: ' .. table.concat(names, '|')
		 end)()"
	));
	let (x, y) = at.split_once(',').unwrap_or_else(|| panic!("{name} is not listed: {at}"));
	let (x, y): (f32, f32) = (x.parse().expect("x"), y.parse().expect("y"));
	game.menu.host().with_input(|input| input.move_pointer(x, y));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(RIGHT_BUTTON));
	game.frames(3);
	game.menu.host().with_input(|input| input.release_button(RIGHT_BUTTON));
	game.frames(10);
	game.text(MENU_NAMES)
}

/// Closes the menu that is open.
fn close_menu(game: &mut Game) {
	game.lua(
		"local menu = getPlayerContextMenu and getPlayerContextMenu(0) or ISContextMenu.instance
		 if menu and menu.closeAll then menu:closeAll() elseif menu then menu:removeFromUIManager() end",
	);
	game.frames(3);
}

/// Picks the entry of the open menu whose text is the translation of `key`, as a click on it does.
fn choose(
	game: &mut Game,
	key: &str,
) {
	let picked = game.text(&format!(
		"(function()
			local menu = getPlayerContextMenu and getPlayerContextMenu(0) or ISContextMenu.instance
			local wanted = getText('{key}')
			for _, o in ipairs(menu.options) do
				if o.name == wanted then local ok, err = pcall(o.onSelect, o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10) if not ok then return tostring(err) end return true end
			end
			return false
		end)()"
	));
	assert_eq!(picked, "true", "the menu has an entry {key}");
	close_menu(game);
}

/// Sets what the right hand's wounds say: the fracture time, the splint factor and the deep wound of the hand part `part`.
fn wound(
	game: &Game,
	part: &str,
	fracture: f32,
	splint: f32,
	deep: bool,
) {
	game.lua(&format!(
		"local part = getSpecificPlayer(0):getBodyDamage():getBodyPart(BodyPartType.{part})
		 part:setFractureTime({fracture}) part:setSplint({}, {splint}) part:setDeepWounded({deep})",
		splint > 0.0
	));
}

#[test]
fn a_wounded_hand_takes_its_equip_entry_from_the_pane_menu() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	let (primary, secondary) = (
		game.text("getText('ContextMenu_Equip_Primary')"),
		game.text("getText('ContextMenu_Equip_Secondary')"),
	);
	let has = |names: &str, entry: &str| names.split('|').any(|name| name == entry);
	let healthy = menu_of(&mut game, "Claw Hammer");
	game.picture("healthy");
	close_menu(&mut game);
	assert!(has(&healthy, &primary) && has(&healthy, &secondary), "a healthy hand: {healthy}");

	wound(&game, "Hand_R", 21.0, 0.0, false);
	let fractured = menu_of(&mut game, "Claw Hammer");
	game.picture("right_hand_fractured");
	close_menu(&mut game);
	assert!(
		!has(&fractured, &primary),
		"a fractured right hand takes the primary entry: {fractured}"
	);
	assert!(has(&fractured, &secondary), "the left hand still holds: {fractured}");

	wound(&game, "Hand_R", 21.0, 0.9, false);
	let splinted = menu_of(&mut game, "Claw Hammer");
	close_menu(&mut game);
	assert!(has(&splinted, &primary), "a splinted fracture does not count: {splinted}");

	wound(&game, "Hand_R", 0.0, 0.0, true);
	let deep = menu_of(&mut game, "Claw Hammer");
	close_menu(&mut game);
	assert!(
		!has(&deep, &primary) && has(&deep, &secondary),
		"a deep wound takes the primary entry: {deep}"
	);

	wound(&game, "Hand_R", 0.0, 0.0, false);
	wound(&game, "Hand_L", 21.0, 0.0, false);
	let left = menu_of(&mut game, "Claw Hammer");
	close_menu(&mut game);
	assert!(
		has(&left, &primary) && !has(&left, &secondary),
		"a fractured left hand takes the secondary entry: {left}"
	);
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// Waits for the queue of the played character to run empty (the menu's queue is the shipped one).
fn until_idle(game: &mut Game) {
	for _ in 0..MOST_UPDATES * 2 {
		if game.text("getSpecificPlayer(0):getCharacterActions():size() + #ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0)).queue") == "0" {
			return;
		}
		game.frames(1);
	}
	panic!("the queue did not run empty");
}

// ledger: weapon.equip.menu.001
#[test]
fn the_pane_menu_equips_swaps_and_unequips_through_the_shipped_actions() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	let steps = [
		("PZR_HAMMER", "ContextMenu_Equip_Primary", "P=Base.Hammer S=nil var=1handed"),
		(
			"PZR_KNIFE",
			"ContextMenu_Equip_Secondary",
			"P=Base.Hammer S=Base.KitchenKnife var=1handed",
		),
		("PZR_AXE", "ContextMenu_Equip_Two_Hands", "P=Base.Axe S=Base.Axe var=2handed"),
		("PZR_HAMMER", "ContextMenu_Equip_Primary", "P=Base.Hammer S=nil var=1handed"),
		("PZR_HAMMER", "ContextMenu_Unequip", "P=nil S=nil var="),
	];
	for (item, entry, hands) in steps {
		let names = menu_of(&mut game, item);
		assert!(!names.is_empty(), "{item} opens a menu");
		choose(&mut game, entry);
		until_idle(&mut game);
		assert_eq!(game.text("PZR_HANDS()"), hands, "{item}: {entry} (the menu had {names})");
	}
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

#[test]
fn the_two_hands_entry_follows_the_item_and_its_condition() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(
		"local inv = getSpecificPlayer(0):getInventory()
		 PZR_RIFLE = instanceItem('Base.HuntingRifle') inv:AddItem(PZR_RIFLE)",
	);
	let (primary, secondary, both) = (
		game.text("getText('ContextMenu_Equip_Primary')"),
		game.text("getText('ContextMenu_Equip_Secondary')"),
		game.text("getText('ContextMenu_Equip_Two_Hands')"),
	);
	let has = |names: &str, entry: &str| names.split('|').any(|name| name == entry);

	let axe = menu_of(&mut game, "PZR_AXE");
	close_menu(&mut game);
	assert!(has(&axe, &both), "a two-handed axe offers both hands: {axe}");

	let rifle = menu_of(&mut game, "PZR_RIFLE");
	close_menu(&mut game);
	assert!(
		has(&rifle, &both) && !has(&rifle, &primary) && !has(&rifle, &secondary),
		"an item that must be held in both hands offers only both hands: {rifle}"
	);

	game.lua("PZR_AXE:setCondition(0)");
	let broken = menu_of(&mut game, "PZR_AXE");
	close_menu(&mut game);
	assert!(!has(&broken, &both), "a broken weapon has no both-hands entry: {broken}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The helpers of the stock probe's menu and queue rows: the entries of a menu as short keys, the choice of an entry as a click does it, and the
/// actions the queue ran with their maximum time.
const MENU_HELPERS: &str = r#"
local p = getSpecificPlayer(0)
PZR_PLAYER = p
PZR_KEYS = {
	[getText('ContextMenu_Equip_Primary')] = 'primary',
	[getText('ContextMenu_Equip_Secondary')] = 'secondary',
	[getText('ContextMenu_Equip_Two_Hands')] = 'both',
	[getText('ContextMenu_Unequip')] = 'unequip',
}
function PZR_GIVE(type) return p:getInventory():AddItem(type) end
function PZR_RESET()
	ISTimedActionQueue.clear(p)
	p:setPrimaryHandItem(nil) p:setSecondaryHandItem(nil)
	p:clearWornItems()
	p:getInventory():clear()
	PZR_EVENTS()
end
local function open(items, inPlayerInventory)
	local ctx = ISInventoryPaneContextMenu.createMenu(0, inPlayerInventory ~= false, items, 300, 300)
	if type(ctx) ~= 'table' then ctx = getPlayerContextMenu and getPlayerContextMenu(0) or ISContextMenu.instance end
	return ctx
end
local function close(ctx) if ctx.closeAll then ctx:closeAll() else ctx:removeFromUIManager() end end
function PZR_ENTRIES(items, inPlayerInventory)
	local ctx = open(items, inPlayerInventory)
	local out = {}
	for _, o in ipairs(ctx.options) do if PZR_KEYS[o.name] then out[#out + 1] = PZR_KEYS[o.name] end end
	close(ctx)
	return table.concat(out, '|')
end
function PZR_CHOOSE(items, key, inPlayerInventory)
	local ctx = open(items, inPlayerInventory)
	local chosen = false
	for _, o in ipairs(ctx.options) do
		if PZR_KEYS[o.name] == key then
			chosen = pcall(o.onSelect, o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10)
		end
	end
	close(ctx)
	return chosen
end
PZR_SEQ = {}
function PZR_SAMPLE()
	local head = ISTimedActionQueue.getTimedActionQueue(p).queue[1]
	if not head then return end
	local entry = head.Type .. ':' .. string.format('%.3f', head.maxTime)
	if PZR_SEQ[#PZR_SEQ] ~= entry then PZR_SEQ[#PZR_SEQ + 1] = entry end
end
function PZR_WORN()
	local t, w = {}, p:getWornItems()
	for i = 0, w:size() - 1 do t[#t + 1] = w:get(i):getItem():getFullType() end
	table.sort(t)
	return table.concat(t, ',')
end
"#;

/// One menu's equip entries as short keys (`primary`, `secondary`, `both`, `unequip`) in the order the menu lists them.
fn entries_of(
	game: &Game,
	setup: &str,
) -> String {
	game.text(&format!("(function() local items = (function() {setup} end)() return PZR_ENTRIES(items) end)()"))
}

/// What the stock's menu showed for these cases, as (name, setup Lua that makes the items and returns them, the equip entries in the menu's order).
/// Run `equip_held-20261117T223212Z-1a951b`, rows `m.*`; the entry texts of the menu are keyed `primary`, `secondary`, `both` and `unequip`.
const STOCK_MENUS: [(&str, &str, &str); 22] = [
	("m.hammer", "return {PZR_GIVE('Base.Hammer')}", "primary|secondary"),
	("m.axe_twohand", "return {PZR_GIVE('Base.Axe')}", "both|primary|secondary"),
	("m.pistol", "return {PZR_GIVE('Base.Pistol')}", "primary|secondary"),
	("m.rifle_requires_both", "return {PZR_GIVE('Base.HuntingRifle')}", "both"),
	("m.broken_hammer", "local i = PZR_GIVE('Base.Hammer') i:setCondition(0) return {i}", ""),
	("m.broken_axe", "local i = PZR_GIVE('Base.Axe') i:setCondition(0) return {i}", ""),
	("m.broken_bat", "local i = PZR_GIVE('Base.BaseballBat') i:setCondition(0) return {i}", ""),
	("m.broken_pistol", "local i = PZR_GIVE('Base.Pistol') i:setCondition(0) return {i}", ""),
	("m.broken_rifle", "local i = PZR_GIVE('Base.HuntingRifle') i:setCondition(0) return {i}", ""),
	("m.cond1_axe", "local i = PZR_GIVE('Base.Axe') i:setCondition(1) return {i}", "both|primary|secondary"),
	(
		"m.selection_broken_first",
		"local bad, good = PZR_GIVE('Base.Hammer'), PZR_GIVE('Base.Hammer') bad:setCondition(0) return {bad, good}",
		"primary|secondary",
	),
	(
		"m.selection_good_first",
		"local bad, good = PZR_GIVE('Base.Hammer'), PZR_GIVE('Base.Hammer') bad:setCondition(0) return {good, bad}",
		"primary|secondary",
	),
	(
		"m.selection_broken_hammer_and_apple",
		"local a, b = PZR_GIVE('Base.Hammer'), PZR_GIVE('Base.Apple') a:setCondition(0) return {a, b}",
		"primary|secondary",
	),
	(
		"m.hammer_in_primary",
		"local i = PZR_GIVE('Base.Hammer') PZR_PLAYER:setPrimaryHandItem(i) return {i}",
		"secondary|unequip",
	),
	(
		"m.hammer_in_secondary",
		"local i = PZR_GIVE('Base.Hammer') PZR_PLAYER:setSecondaryHandItem(i) return {i}",
		"primary|unequip",
	),
	(
		"m.axe_in_both",
		"local i = PZR_GIVE('Base.Axe') PZR_PLAYER:setPrimaryHandItem(i) PZR_PLAYER:setSecondaryHandItem(i) return {i}",
		"primary|secondary|unequip",
	),
	(
		"m.rifle_in_both",
		"local i = PZR_GIVE('Base.HuntingRifle') PZR_PLAYER:setPrimaryHandItem(i) PZR_PLAYER:setSecondaryHandItem(i) return {i}",
		"unequip",
	),
	(
		"m.broken_axe_in_both",
		"local i = PZR_GIVE('Base.Axe') i:setCondition(0) PZR_PLAYER:setPrimaryHandItem(i) PZR_PLAYER:setSecondaryHandItem(i) return {i}",
		"unequip",
	),
	("m.holdable.Bag_Schoolbag", "return {PZR_GIVE('Base.Bag_Schoolbag')}", "primary|secondary"),
	("m.holdable.Apple", "return {PZR_GIVE('Base.Apple')}", ""),
	("m.holdable.PaintBlack", "return {PZR_GIVE('Base.PaintBlack')}", "primary|secondary"),
	(
		"m.replace.in_secondary.PaintBlack",
		"local i = PZR_GIVE('Base.PaintBlack') PZR_PLAYER:setSecondaryHandItem(i) return {i}",
		"primary|unequip",
	),
];

// ledger: weapon.equip.menu.002
#[test]
fn the_pane_menu_equip_entries_equal_the_stock_menus_for_broken_weapons_hands_and_holdables() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(MENU_HELPERS);
	let mut differences = Vec::new();
	for (name, setup, wanted) in STOCK_MENUS {
		game.lua("PZR_RESET()");
		let seen = entries_of(&game, setup);
		if seen != wanted {
			differences.push(format!("{name}: ours `{seen}`, the stock's `{wanted}`"));
		}
	}
	assert!(differences.is_empty(), "{differences:#?}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// One wound of the stock's rows `m.wound.*`: name, hand part, fracture time, splint factor, deep wound, then the entries for a hammer, an axe and a hunting rifle.
type WoundMenu = (&'static str, &'static str, f32, f32, bool, [&'static str; 3]);

/// The wounds of the stock's rows `m.wound.*`: (name, hand part, fracture time, splint factor, deep wound, then the entries for a hammer, an axe and
/// a hunting rifle).
const STOCK_WOUND_MENUS: [WoundMenu; 8] = [
	("right_fracture", "Hand_R", 20.0, 0.0, false, ["secondary", "both|secondary", "both"]),
	(
		"right_fracture_splinted",
		"Hand_R",
		20.0,
		0.6,
		false,
		["primary|secondary", "both|primary|secondary", "both"],
	),
	(
		"right_fracture_splint_only_flag",
		"Hand_R",
		0.0,
		0.6,
		false,
		["primary|secondary", "both|primary|secondary", "both"],
	),
	("right_deep", "Hand_R", 0.0, 0.0, true, ["secondary", "both|secondary", "both"]),
	("left_fracture", "Hand_L", 20.0, 0.0, false, ["primary", "both|primary", "both"]),
	(
		"left_fracture_splinted",
		"Hand_L",
		20.0,
		0.6,
		false,
		["primary|secondary", "both|primary|secondary", "both"],
	),
	("left_deep", "Hand_L", 0.0, 0.0, true, ["primary", "both|primary", "both"]),
	("healthy", "Hand_L", 0.0, 0.0, false, ["primary|secondary", "both|primary|secondary", "both"]),
];

#[test]
fn the_wounds_of_the_hands_take_the_entries_the_stock_menus_lose() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(MENU_HELPERS);
	for (name, part, fracture, splint, deep, wanted) in STOCK_WOUND_MENUS {
		for (item, wanted) in ["Base.Hammer", "Base.Axe", "Base.HuntingRifle"].iter().zip(wanted) {
			game.lua("PZR_RESET()");
			wound(&game, "Hand_R", 0.0, 0.0, false);
			wound(&game, "Hand_L", 0.0, 0.0, false);
			wound(&game, part, fracture, splint, deep);
			let seen = entries_of(&game, &format!("return {{PZR_GIVE('{item}')}}"));
			assert_eq!(seen, wanted, "{name}: {item}");
		}
	}
	wound(&game, "Hand_R", 20.0, 0.0, false);
	wound(&game, "Hand_L", 20.0, 0.0, false);
	game.lua("PZR_RESET()");
	assert_eq!(entries_of(&game, "return {PZR_GIVE('Base.Hammer')}"), "", "m.wound.both_fractured");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// What the stock read for the multiplier before and after `setMultiplier(1.25)`, and the updates of an equip of 50 at each (probe `wpn_live`, rows
/// `speed1` and `setMultiplier1.25`; ledger `sim.action.live.multiplier.001`).
const STOCK_READING: &str = "0.800";
const STOCK_READING_AFTER_SETTING_1_25: &str = "1.000";
const STOCK_EQUIP_UPDATES_AT_0_8: u32 = 63;
const STOCK_EQUIP_UPDATES_AT_1_0: u32 = 50;
const READING: &str = "string.format('%.3f', getGameTime():getMultiplier())";

#[test]
fn set_multiplier_changes_the_action_clock_as_in_the_stock() {
	let Some(mut game) = started() else {
		return;
	};
	assert_eq!(game.text(READING), STOCK_READING);
	let at_normal =
		game.run("local p = getSpecificPlayer(0) ISTimedActionQueue.add(ISEquipWeaponAction:new(p, PZR_HAMMER, 50, true, false))");
	assert!(at_normal.starts_with(&format!("{STOCK_EQUIP_UPDATES_AT_0_8} ")), "{at_normal}");

	game.lua("getGameTime():setMultiplier(1.25)");
	game.frames(1);
	assert_eq!(game.text(READING), STOCK_READING_AFTER_SETTING_1_25);
	let faster =
		game.run("local p = getSpecificPlayer(0) ISTimedActionQueue.add(ISEquipWeaponAction:new(p, PZR_KNIFE, 50, false, false))");
	assert!(faster.starts_with(&format!("{STOCK_EQUIP_UPDATES_AT_1_0} ")), "{faster}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// What one chosen entry did: the updates until the queue ran empty, the actions it ran with their maximum time (two decimals), the events in order,
/// and the hands and the worn items afterwards.
struct Queued {
	updates: u32,
	actions: String,
	events: String,
	hands: String,
	worn: String,
}

/// Opens the pane menu for the items `setup` makes, chooses the entry `key` as a click does, and runs until the queue is empty.
fn choose_and_run(
	game: &mut Game,
	setup: &str,
	key: &str,
	in_player_inventory: bool,
) -> Queued {
	game.lua("PZR_RESET() PZR_SEQ = {}");
	game.lua(&format!("PZR_ITEMS = (function() {setup} end)()"));
	game.frames(3);
	game.lua("PZR_TICK = 0 PZR_LOG = {}");
	let chosen = game.text(&format!("PZR_CHOOSE(PZR_ITEMS, '{key}', {in_player_inventory})"));
	assert_eq!(chosen, "true", "the menu has the entry {key}");
	let mut updates = 0;
	while updates < QUEUE_LIMIT
		&& game.text("getSpecificPlayer(0):getCharacterActions():size() + #ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0)).queue") != "0"
	{
		updates += 1;
		game.lua(&format!("PZR_TICK = {updates}"));
		game.frames(1);
		game.lua("PZR_SAMPLE()");
	}
	let events = game.text("PZR_EVENTS()");
	Queued {
		updates,
		actions: game.text("table.concat(PZR_SEQ, ' ')"),
		events: events
			.split(' ')
			.map(|event| event.split('@').next().unwrap_or(event))
			.collect::<Vec<_>>()
			.join(" "),
		hands: game.text("PZR_HANDS()"),
		worn: game.text("PZR_WORN()"),
	}
}

/// More updates than the longest queue of these tests needs (a transfer from a bag and an equip: about 290).
const QUEUE_LIMIT: u32 = 500;

/// The maximum times of the stock's rows are 50.005 to 50.07 and 180.06 to 180.12: the shipped base action adds the summed pain of the hands and forearms to
/// them (timed-actions TA16), which the probe's character had a little of; the tests of the actions name the whole part before the decimals.
/// The stock's pane equip of a hammer from the inventory: 61 updates, counted from the click on the entry with the stock's own counter. The updates of
/// the other rows are compared as the difference to this row, so that the counting convention of the two harnesses cancels (ours 63 from the queued action).
const STOCK_DIRECT_EQUIP: u32 = 61;
/// The stock's differences to the direct equip, in updates (probe rows `q.bag.hammer_primary` 286, `q.wornbag.hammer_primary` 287,
/// `q.floor.hammer_primary` 26, `q.heavy_in_primary.*` 124, `q.heavy_in_secondary.Generator` 61).
const STOCK_BAG_EXTRA: i64 = 286 - 61;
const STOCK_WORN_BAG_EXTRA: i64 = 287 - 61;
const STOCK_FLOOR_EXTRA: i64 = 26 - 61;
const STOCK_DROP_FIRST_EXTRA: i64 = 124 - 61;
/// How far the difference may be off: the stock's own spread of a repeated queue is 1 to 2 updates.
const QUEUE_TOLERANCE: i64 = 3;

fn extra_over(
	direct: &Queued,
	other: &Queued,
) -> i64 {
	i64::from(other.updates) - i64::from(direct.updates)
}

// ledger: weapon.equip.queue.002
#[test]
fn the_equip_entries_queue_what_the_stock_queues_for_bag_floor_heavy_and_sprayer_items() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(MENU_HELPERS);
	let direct =
		choose_and_run(&mut game, "return {PZR_GIVE('Base.Hammer')}", "primary", true);
	assert!(direct.actions.starts_with("ISEquipWeaponAction:50."), "{}", direct.actions);
	assert_eq!(direct.events, "OnEquipPrimary");
	assert_eq!(direct.hands, "P=Base.Hammer S=nil var=1handed");
	assert!(
		(i64::from(direct.updates) - i64::from(STOCK_DIRECT_EQUIP)).abs() <= QUEUE_TOLERANCE,
		"the direct equip took {} updates, the stock's count is {STOCK_DIRECT_EQUIP}",
		direct.updates
	);

	let bag = choose_and_run(
		&mut game,
		"local bag = PZR_GIVE('Base.Bag_Schoolbag') return {bag:getInventory():AddItem('Base.Hammer')}",
		"primary",
		true,
	);
	assert!(bag.actions.starts_with("ISInventoryTransferAction:180."), "{}", bag.actions);
	assert!(bag.actions.contains(" ISEquipWeaponAction:50."), "{}", bag.actions);
	assert_eq!(bag.events, "OnEquipPrimary");
	assert_eq!(bag.hands, "P=Base.Hammer S=nil var=1handed");
	assert!(
		(extra_over(&direct, &bag) - STOCK_BAG_EXTRA).abs() <= QUEUE_TOLERANCE,
		"a hammer in a carried bag: {} updates, the direct equip {}",
		bag.updates,
		direct.updates
	);

	let worn_bag = choose_and_run(
		&mut game,
		"local bag = PZR_GIVE('Base.Bag_Schoolbag') PZR_PLAYER:setWornItem(bag:canBeEquipped(), bag) return {bag:getInventory():AddItem('Base.Hammer')}",
		"primary",
		true,
	);
	assert!(worn_bag.actions.starts_with("ISInventoryTransferAction:180."), "{}", worn_bag.actions);
	assert_eq!(worn_bag.events, "OnEquipPrimary");
	assert!(
		(extra_over(&direct, &worn_bag) - STOCK_WORN_BAG_EXTRA).abs() <= QUEUE_TOLERANCE,
		"a hammer in a worn bag: {} updates",
		worn_bag.updates
	);

	let generator = choose_and_run(
		&mut game,
		"local g = PZR_GIVE('Base.Generator') PZR_PLAYER:setPrimaryHandItem(g) return {PZR_GIVE('Base.Hammer')}",
		"primary",
		true,
	);
	assert!(generator.actions.starts_with("ISUnequipAction:50."), "{}", generator.actions);
	assert_eq!(generator.events, "OnClothingUpdated OnEquipPrimary OnClothingUpdated OnEquipPrimary");
	assert_eq!(generator.hands, "P=Base.Hammer S=nil var=1handed");
	assert!(
		(extra_over(&direct, &generator) - STOCK_DROP_FIRST_EXTRA).abs() <= QUEUE_TOLERANCE,
		"a generator in the primary hand: {} updates",
		generator.updates
	);

	let corpse = choose_and_run(
		&mut game,
		"local g = PZR_GIVE('Base.CorpseMale') PZR_PLAYER:setPrimaryHandItem(g) return {PZR_GIVE('Base.Hammer')}",
		"primary",
		true,
	);
	assert!(corpse.actions.starts_with("ISUnequipAction:50."), "{}", corpse.actions);
	assert_eq!(corpse.events, generator.events);
	assert_eq!(corpse.hands, generator.hands);

	let secondary_generator = choose_and_run(
		&mut game,
		"local g = PZR_GIVE('Base.Generator') PZR_PLAYER:setSecondaryHandItem(g) return {PZR_GIVE('Base.Hammer')}",
		"secondary",
		true,
	);
	assert!(secondary_generator.actions.starts_with("ISEquipWeaponAction:50."));
	assert!(!secondary_generator.actions.contains("ISUnequipAction"), "{}", secondary_generator.actions);
	assert_eq!(secondary_generator.events, "OnEquipSecondary OnEquipSecondary");
	assert_eq!(secondary_generator.hands, "P=nil S=Base.Hammer var=");

	let worn_sprayer = choose_and_run(
		&mut game,
		"local sp = PZR_GIVE('Base.KnapsackSprayer') PZR_PLAYER:setWornItem(sp:getBodyLocation(), sp) PZR_PLAYER:resetModel() return {sp}",
		"primary",
		true,
	);
	assert_eq!(worn_sprayer.events, "OnClothingUpdated OnEquipPrimary");
	assert_eq!(worn_sprayer.hands, "P=Base.KnapsackSprayer S=nil var=");
	assert_eq!(worn_sprayer.worn, "Base.KnapsackSprayer_Stowed", "the worn sprayer swaps to its stowed form");

	let unworn_sprayer = choose_and_run(
		&mut game,
		"return {PZR_GIVE('Base.KnapsackSprayer')}",
		"primary",
		true,
	);
	assert_eq!(unworn_sprayer.events, "OnEquipPrimary");
	assert_eq!(unworn_sprayer.hands, "P=Base.KnapsackSprayer S=nil var=");
	let floor = choose_and_run(
		&mut game,
		"local square = getCell():getGridSquare(math.floor(PZR_PLAYER:getX()), math.floor(PZR_PLAYER:getY()), math.floor(PZR_PLAYER:getZ()))
		 square:AddWorldInventoryItem(instanceItem('Base.Hammer'), 0.5, 0.5, 0)
		 getPlayerLoot(0):refreshBackpacks()
		 local items = ISInventoryPage.GetFloorContainer(0):getItems()
		 for i = 0, items:size() - 1 do if items:get(i):getFullType() == 'Base.Hammer' then return {items:get(i)} end end",
		"primary",
		false,
	);
	assert!(floor.actions.starts_with("ISInventoryTransferAction:20."), "{}", floor.actions);
	assert!(floor.actions.ends_with(" ISEquipWeaponAction:1.000"), "an equip of time 1 follows the pick-up: {}", floor.actions);
	assert_eq!(floor.events, "OnEquipPrimary");
	assert_eq!(floor.hands, "P=Base.Hammer S=nil var=1handed");
	assert!(
		(extra_over(&direct, &floor) - STOCK_FLOOR_EXTRA).abs() <= QUEUE_TOLERANCE,
		"a hammer on the floor: {} updates, the direct equip {}",
		floor.updates,
		direct.updates
	);
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

// ledger: weapon.equip.menu.003
/// The stock's menus for a bag in a hand and a worn bag offer Unequip (rows `m.replace.in_primary.Bag_DuffelBag`, `m.worn_bag`: `secondary|unequip` and
/// `primary|secondary|unequip`); ours offers no Unequip for a bag, though it does for a worn T-shirt and for a hammer in a hand. No placeholder
/// answer is involved (`spec/QUESTIONS.md`, `weapon.equip.menu.003`: for a spec writer to say which engine answer the shipped menu reads).
#[test]
fn a_bag_in_a_hand_or_on_the_back_offers_unequip() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(MENU_HELPERS);
	game.lua("PZR_RESET()");
	let in_hand = entries_of(
		&game,
		"local i = PZR_GIVE('Base.Bag_DuffelBag') PZR_PLAYER:setPrimaryHandItem(i) return {i}",
	);
	assert_eq!(in_hand, "secondary|unequip", "m.replace.in_primary.Bag_DuffelBag");
	game.lua("PZR_RESET()");
	let worn = entries_of(
		&game,
		"local i = PZR_GIVE('Base.Bag_Schoolbag') PZR_PLAYER:setWornItem(i:canBeEquipped(), i) return {i}",
	);
	assert_eq!(worn, "primary|secondary|unequip", "m.worn_bag");
}

/// Choosing Unequip on a worn bag and on a bag in a hand (stock rows `q.wornbag.unequip` and `q.bag_in_hand.unequip`): the unequip action of 50, the hands and the
/// worn items empty and the bag still in the inventory, 61 updates counted like the direct equip's, and the events of the stock in order.
#[test]
fn unequip_on_a_bag_runs_the_action_the_stock_runs() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(MENU_HELPERS);
	let worn = choose_and_run(
		&mut game,
		"local i = PZR_GIVE('Base.Bag_Schoolbag') PZR_PLAYER:setWornItem(i:canBeEquipped(), i) return {i}",
		"unequip",
		true,
	);
	assert!(worn.actions.starts_with("ISUnequipAction:50."), "{}", worn.actions);
	assert_eq!(worn.events, "OnClothingUpdated OnClothingUpdated", "q.wornbag.unequip");
	assert_eq!(worn.hands, "P=nil S=nil var=");
	assert_eq!(worn.worn, "");
	assert!(
		(i64::from(worn.updates) - i64::from(STOCK_DIRECT_EQUIP)).abs() <= QUEUE_TOLERANCE,
		"unequipping a worn bag took {} updates, the stock's count is {STOCK_DIRECT_EQUIP}",
		worn.updates
	);
	let in_hand = choose_and_run(
		&mut game,
		"local i = PZR_GIVE('Base.Bag_DuffelBag') PZR_PLAYER:setPrimaryHandItem(i) return {i}",
		"unequip",
		true,
	);
	assert!(in_hand.actions.starts_with("ISUnequipAction:50."), "{}", in_hand.actions);
	assert_eq!(in_hand.events, "OnClothingUpdated OnEquipPrimary OnClothingUpdated", "q.bag_in_hand.unequip");
	assert_eq!(in_hand.hands, "P=nil S=nil var=");
	assert!(
		(i64::from(in_hand.updates) - i64::from(STOCK_DIRECT_EQUIP)).abs() <= QUEUE_TOLERANCE,
		"unequipping a bag in a hand took {} updates, the stock's count is {STOCK_DIRECT_EQUIP}",
		in_hand.updates
	);
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The answers of a bag that the stock's engine gave for the three cases (probe `bag_getters`, `weapon.equip.menu.003`): the clothing record named for the bag, or
/// for the bag in a hand; `isWorn` false for a bag whether it is worn or not; `isInPlayerInventory` true; `isForceDropHeavyItem` false (the menu offers Unequip only then).
#[test]
fn a_bag_answers_what_the_stock_answers_when_the_menu_asks() {
	let Some(mut game) = started() else {
		return;
	};
	open_pages(&mut game);
	game.lua(MENU_HELPERS);
	game.lua("PZR_RESET()");
	game.lua("PZR_BAG = PZR_GIVE('Base.Bag_DuffelBag')");
	let answers = |game: &Game| {
		[
			"PZR_BAG:getClothingItem():getName()",
			"PZR_BAG:isWorn()",
			"PZR_BAG:isInPlayerInventory()",
			"PZR_BAG:isForceDropHeavyItem()",
			"PZR_PLAYER:isEquipped(PZR_BAG)",
			"PZR_PLAYER:isEquippedClothing(PZR_BAG)",
		]
		.map(|expression| game.text(expression))
		.join(" ")
	};
	assert_eq!(answers(&game), "Bag_DuffelBag false true false false false", "in the inventory");
	game.lua("PZR_PLAYER:setPrimaryHandItem(PZR_BAG)");
	assert_eq!(answers(&game), "Bag_DuffelBag_RHand false true false true false", "in the primary hand");
	game.lua("PZR_RESET() PZR_BAG = PZR_GIVE('Base.Bag_DuffelBag') PZR_PLAYER:setWornItem(PZR_BAG:canBeEquipped(), PZR_BAG)");
	assert_eq!(answers(&game), "Bag_DuffelBag false true false true true", "worn on the back");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The recorders of the drop tests: the falls of items in order, and the items lying on the player's square.
const DROP_HELPERS: &str = r#"
PZR_FALLS = {}
Events.onItemFall.Add(function(item) PZR_FALLS[#PZR_FALLS + 1] = item:getFullType() end)
function PZR_FLOOR()
	local p = getSpecificPlayer(0)
	local square = getCell():getGridSquare(math.floor(p:getX()), math.floor(p:getY()), math.floor(p:getZ()))
	local out, objects = {}, square:getWorldObjects()
	for i = 0, objects:size() - 1 do out[#out + 1] = objects:get(i):getItem():getFullType() end
	table.sort(out)
	return table.concat(out, ',')
end
function PZR_FALL_ORDER() local s = table.concat(PZR_FALLS, ',') PZR_FALLS = {} return s end
function PZR_IN_INVENTORY(fullType) local items = getSpecificPlayer(0):getInventory():getItems() for i = 0, items:size() - 1 do if items:get(i):getFullType() == fullType then return true end end return false end
"#;

/// A player standing in the kitchen with the recorders set, the hands empty and nothing on the floor of the square.
fn standing_with_recorders(game: &mut Game) {
	open_pages(game);
	game.lua(MENU_HELPERS);
	game.lua(DROP_HELPERS);
	game.lua("PZR_RESET()");
}

// ledger: weapon.equip.drops.both.001
#[test]
fn the_player_drops_both_hands_with_the_bag_first_and_a_two_handed_item_once() {
	let Some(mut game) = started() else {
		return;
	};
	standing_with_recorders(&mut game);
	game.lua(
		"PZR_P = PZR_GIVE('Base.Hammer') PZR_B = PZR_GIVE('Base.Bag_Schoolbag')
		 PZR_PLAYER:setPrimaryHandItem(PZR_P) PZR_PLAYER:setSecondaryHandItem(PZR_B) PZR_EVENTS()",
	);
	game.lua("PZR_PLAYER:dropHandItems()");
	assert_eq!(game.text("PZR_HANDS()"), "P=nil S=nil var=");
	assert_eq!(game.text("PZR_FALL_ORDER()"), "Base.Bag_Schoolbag,Base.Hammer", "the heavy bag falls first");
	assert_eq!(game.text("PZR_FLOOR()"), "Base.Bag_Schoolbag,Base.Hammer");
	assert!(!game.text_bool("PZR_IN_INVENTORY('Base.Hammer')"), "a dropped item leaves the inventory");

	game.lua("PZR_RESET()");
	game.lua(
		"PZR_A = PZR_GIVE('Base.Axe') PZR_PLAYER:setPrimaryHandItem(PZR_A) PZR_PLAYER:setSecondaryHandItem(PZR_A) PZR_EVENTS()",
	);
	game.lua("PZR_PLAYER:dropHandItems()");
	assert_eq!(game.text("PZR_FALL_ORDER()"), "Base.Axe", "an item held in both hands falls once");
	assert_eq!(game.text("PZR_HANDS()"), "P=nil S=nil var=");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// Puts a request of the movement to the host, as the player's systems do, and lets the game run the two updates that carry it out.
fn ask_hands(
	game: &mut Game,
	make: impl FnOnce(pz_entities::hecs::Entity) -> pz_player::HandRequest,
) {
	let current = game.menu.current_game().expect("a game is played");
	let player = current
		.with_world(|world, _| {
			world
				.query::<(pz_entities::hecs::Entity, &pz_actors::LocalPlayer)>()
				.iter()
				.next()
				.map(|(entity, _)| entity)
		})
		.flatten()
		.expect("the played player");
	current.runner().resources.write::<pz_player::HandRequests>().expect("the requests").0.push(make(player));
	game.frames(2);
}

#[test]
fn a_request_to_drop_the_hands_drops_them_with_their_events() {
	let Some(mut game) = started() else {
		return;
	};
	standing_with_recorders(&mut game);
	for cause in [
		pz_player::HandDropCause::HardLanding,
		pz_player::HandDropCause::Stumble,
	] {
		game.lua("PZR_RESET()");
		game.lua(
			"PZR_PLAYER:setPrimaryHandItem(PZR_GIVE('Base.Hammer')) PZR_PLAYER:setSecondaryHandItem(PZR_GIVE('Base.KitchenKnife')) PZR_EVENTS() PZR_FALL_ORDER()",
		);
		ask_hands(&mut game, |player| pz_player::HandRequest::DropHands { player, cause });
		assert_eq!(game.text("PZR_HANDS()"), "P=nil S=nil var=", "{cause:?}");
		assert_eq!(game.text("PZR_FALL_ORDER()"), "Base.Hammer,Base.KitchenKnife", "{cause:?}");
		let events = game.text("PZR_EVENTS()");
		assert!(
			events.starts_with("OnEquipPrimary@") && events.contains(" OnEquipSecondary@"),
			"{cause:?}: {events}"
		);
	}
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

// ledger: weapon.equip.leave.001
#[test]
fn a_broken_weapon_leaves_the_hands_but_stays_in_the_inventory() {
	let Some(mut game) = started() else {
		return;
	};
	standing_with_recorders(&mut game);
	let release = |player| pz_player::HandRequest::ReleaseBrokenWeapon { player };

	game.lua("PZR_GIVE('Base.Hammer') PZR_GIVE('Base.BaseballBat')");
	game.lua("PZR_H = PZR_GIVE('Base.Hammer') PZR_H:setCondition(0) PZR_PLAYER:setPrimaryHandItem(PZR_H) PZR_EVENTS()");
	ask_hands(&mut game, release);
	assert_eq!(
		game.text("PZR_HANDS()"),
		"P=nil S=nil var=",
		"a hammer at condition 0 leaves and no spare weapon of the inventory takes its place (weapon.equip.swap.001)"
	);
	assert!(game.text_bool("PZR_IN_INVENTORY('Base.Hammer')"), "it stays in the inventory");
	assert_eq!(game.text("PZR_FLOOR()"), "", "it is not dropped");

	game.lua("PZR_RESET()");
	game.lua("PZR_A = PZR_GIVE('Base.Axe') PZR_A:setCondition(0) PZR_PLAYER:setPrimaryHandItem(PZR_A) PZR_PLAYER:setSecondaryHandItem(PZR_A) PZR_EVENTS()");
	ask_hands(&mut game, release);
	assert_eq!(game.text("PZR_HANDS()"), "P=nil S=nil var=", "a two-handed weapon leaves both hands");

	game.lua("PZR_RESET()");
	game.lua("PZR_H = PZR_GIVE('Base.Hammer') PZR_H:setCondition(5) PZR_PLAYER:setPrimaryHandItem(PZR_H)");
	ask_hands(&mut game, release);
	assert_eq!(game.text("PZR_HANDS()"), "P=Base.Hammer S=nil var=1handed", "a weapon with condition left stays");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The three breaks the stock probe measured (`equip_leave` run `20261117T224006Z-9e493b`, rows `leave_swing` with the hands after the hit; ledger
/// `weapon.equip.leave.001`): the shipped `OnBreak` function of the weapon's script runs with the item and the character when its condition falls to 0.
/// (label, the item and the hands it is held in, the script's OnBreak function, the hands after the function, the events it fired, the hands after the
/// swing ended).
const STOCK_BREAKS: [(&str, &str, &str, &str, &str, &str); 3] = [
	(
		"a bat in both hands from condition 1",
		"Base.BaseballBat both",
		"OnBreak.BaseballBat",
		"P=Base.BaseballBat_Broken S=nil var=1handed",
		"OnEquipPrimary OnEquipSecondary",
		"P=Base.BaseballBat_Broken S=nil var=1handed",
	),
	(
		"a kitchen knife from condition 1",
		"Base.KitchenKnife primary",
		"OnBreak.KitchenKnife",
		"P=Base.SmallHandle S=nil var=",
		"OnEquipPrimary",
		"P=Base.SmallHandle S=nil var=",
	),
	(
		"a hammer from condition 1",
		"Base.Hammer primary",
		"OnBreak.Clawhammer",
		"P=Base.Handle S=nil var=1handed",
		"OnEquipPrimary",
		"P=nil S=nil var=",
	),
];

#[test]
fn the_shipped_break_functions_leave_the_hands_the_stock_left() {
	let Some(mut game) = started() else {
		return;
	};
	standing_with_recorders(&mut game);
	let mut differences = Vec::new();
	for (label, held, function, after_break, events, after_swing) in STOCK_BREAKS {
		let (item, hands) = held.split_once(' ').expect("an item and its hands");
		let set_hands = if hands == "both" {
			"PZR_PLAYER:setPrimaryHandItem(i) PZR_PLAYER:setSecondaryHandItem(i)"
		} else {
			"PZR_PLAYER:setPrimaryHandItem(i)"
		};
		game.lua("PZR_RESET()");
		game.lua(&format!("local i = PZR_GIVE('{item}') i:setCondition(1) {set_hands} PZR_I = i PZR_EVENTS()"));
		game.lua(&format!("PZR_I:setCondition(0) {function}(PZR_I, PZR_PLAYER)"));
		let broke = game.text("PZR_HANDS()");
		let fired: Vec<String> = game
			.text("PZR_EVENTS()")
			.split(' ')
			.map(|event| event.split('@').next().unwrap_or(event).to_owned())
			.collect();
		if broke != after_break || fired.join(" ") != events {
			differences.push(format!("{label}: after the function ours `{broke}` {fired:?}, the stock's `{after_break}` {events}"));
		}
		ask_hands(&mut game, |player| pz_player::HandRequest::ReleaseBrokenWeapon { player });
		let ended = game.text("PZR_HANDS()");
		if ended != after_swing {
			differences.push(format!("{label}: after the swing ours `{ended}`, the stock's `{after_swing}`"));
		}
	}
	assert!(differences.is_empty(), "{differences:#?}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}
