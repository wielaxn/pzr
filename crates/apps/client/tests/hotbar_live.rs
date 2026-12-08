//! The hotbar in the played game (task WPN-5; spec sim/weapon-equip.md WE3, sim/timed-actions.md TA13, TA55, TA56): the shipped hotbar attaches and
//! detaches items and equips them on the keys 1 to 8; the engine hands the animation nodes' events to the running action's `animEvent`, which ends the
//! attach and detach actions.

#[path = "common/world_slots.rs"]
mod world_slots;

use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;
use world_slots::{WorldSlot, WorldSlots};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// More updates than the longest action of these tests needs.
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

struct Game {
	menu: LuaMenu,
	step: u32,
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
		self.menu.host().lua().exec(chunk, "=hotbar-live").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=hotbar-live")
			.unwrap_or_else(|e| panic!("{expression}: {e}"));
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

	/// Updates until the character has no action left (at most [`MOST_UPDATES`]); the answer is the number it took.
	fn until_idle(&mut self) -> u32 {
		let mut updates = 0;
		while updates < MOST_UPDATES
			&& self.text("getSpecificPlayer(0):getCharacterActions():size()") != "0"
		{
			updates += 1;
			self.lua(&format!("PZR_TICK = {updates}"));
			self.frames(1);
		}
		updates
	}

	/// Presses and releases the keyboard key `code`, as the player's finger does, with a frame after each edge: the game's `OnKeyPressed` fires on the release.
	fn tap(
		&mut self,
		code: u16,
	) {
		self.menu.host().with_input(|input| input.press_key(code));
		self.frames(1);
		self.menu.host().with_input(|input| input.release_key(code));
		self.frames(1);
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
		"pz-hotbar-live-{}-{}",
		std::process::id(),
		NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words =
		["pz-client".to_owned(), "-nosound".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		cache,
		_world_slot: world_slot,
	};
	game.play();
	Some(game)
}

/// The first of the number keys: the keys 1 to 8 are the codes 2 to 9.
const KEY_1: u16 = 2;

/// What every scenario needs: the shipped interface's data for the player (the hotbar), a bat and a hammer in the inventory, and a log of the events
/// the actions hear (each wrapped, the shipped function still runs).
const SETUP: &str = r#"
createPlayerData(0)
p = getSpecificPlayer(0)
PZR_TICK, PZR_LOG = 0, {}
PZR_BAT, PZR_HAMMER = instanceItem("Base.BaseballBat"), instanceItem("Base.Hammer")
p:getInventory():AddItem(PZR_BAT) p:getInventory():AddItem(PZR_HAMMER)
for _, class in ipairs({ISAttachItemHotbar, ISDetachItemHotbar, ISEquipWeaponAction, ISUnequipAction}) do
	local shipped = class.animEvent
	class.animEvent = function(self, event, parameter)
		PZR_LOG[#PZR_LOG + 1] = self.Type .. ':' .. tostring(event) .. '@' .. PZR_TICK
		if shipped then return shipped(self, event, parameter) end
	end
end
function PZR_HOTBAR() return getPlayerHotbar(0) end
function PZR_HANDS()
	local function full(x) if x == nil then return "nil" end return x:getFullType() end
	return "P=" .. full(p:getPrimaryHandItem()) .. " S=" .. full(p:getSecondaryHandItem())
end
function PZR_ATTACHED()
	local t = {}
	local list = p:getAttachedItems()
	for i = 0, list:size() - 1 do t[#t + 1] = list:get(i):getLocation() .. '=' .. list:get(i):getItem():getFullType() end
	return table.concat(t, ',')
end
function PZR_LOG_TEXT() local s = table.concat(PZR_LOG, ' ') PZR_LOG = {} return s end
"#;

/// The index of the first hotbar slot that takes the item named by the Lua global `item`, and its attachment name.
const ATTACH_TO_SLOT_OF: &str = r#"
function PZR_ATTACH(item, wanted)
	local h = PZR_HOTBAR()
	local kind = item:getAttachmentType()
	for index, available in ipairs(h.availableSlot) do
		local slot = available.def.attachments and available.def.attachments[kind]
		if slot and (wanted == nil or wanted == index) then
			h:attachItem(item, slot, index, available.def, true)
			return index
		end
	end
	return -1
end
"#;

/// The log of the events the actions heard, and the state of the hands and slots, after the character's actions ran out.
fn settle(game: &mut Game) -> (u32, String) {
	let updates = game.until_idle();
	(
		updates,
		format!(
			"{} hands {} attached [{}]",
			game.text("PZR_LOG_TEXT()"),
			game.text("PZR_HANDS()"),
			game.text("PZR_ATTACHED()")
		),
	)
}

// ledger: sim.action.anim.events.deliver.001, weapon.equip.hotbar.001
#[test]
fn a_hotbar_attach_and_detach_end_by_the_events_of_their_animation_nodes() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.lua(ATTACH_TO_SLOT_OF);
	game.frames(30);
	assert_eq!(game.text("PZR_ATTACH(PZR_BAT, nil)"), "1", "the bat takes the back slot");
	let (updates, seen) = settle(&mut game);
	assert!(updates > 0 && updates < MOST_UPDATES, "the attach ends: {updates} updates, {seen}");
	assert!(
		seen.contains("ISAttachItemHotbar:attachConnect@"),
		"the node's event reached the action: {seen}"
	);
	assert!(seen.ends_with("attached [Shovel Back=Base.BaseballBat]"), "{seen}");
	game.lua("PZR_HOTBAR():removeItem(PZR_BAT, true)");
	let (updates, seen) = settle(&mut game);
	assert!(updates > 0 && updates < MOST_UPDATES, "the detach ends: {updates} updates, {seen}");
	assert!(
		seen.contains("ISDetachItemHotbar:detachConnect@"),
		"the node's event reached the action: {seen}"
	);
	assert!(
		seen.ends_with("attached []"),
		"the slot is empty and the bat stays in the inventory: {seen}"
	);
	assert_eq!(game.text("p:getInventory():contains(PZR_BAT)"), "true");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

// ledger: weapon.equip.hotbar.001
#[test]
fn a_hotbar_key_equips_the_attached_item_in_twenty_units_and_a_second_press_puts_it_away() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.lua(ATTACH_TO_SLOT_OF);
	game.frames(30);
	game.lua("PZR_ATTACH(PZR_BAT, nil)");
	settle(&mut game);
	game.lua("PZR_LOG = {}");
	game.tap(KEY_1);
	let (updates, seen) = settle(&mut game);
	// the action's time is 20 units and the live game counts 0.8 a unit per update (QUESTIONS sim.action.live.multiplier.001): 25 updates
	assert!(
		(24..=27).contains(&updates),
		"the equip from the hotbar takes 20 units: {updates} updates, {seen}"
	);
	assert!(
		seen.contains("ISEquipWeaponAction:detachConnect@"),
		"the detach event moved the item off the slot: {seen}"
	);
	assert!(
		seen.ends_with("hands P=Base.BaseballBat S=Base.BaseballBat attached []"),
		"a two-handed bat goes to both hands: {seen}"
	);
	game.tap(KEY_1);
	let (updates, seen) = settle(&mut game);
	assert!(
		(24..=27).contains(&updates),
		"the put-away from the hotbar takes 20 units: {updates} updates, {seen}"
	);
	assert!(seen.contains("ISUnequipAction:attachConnect@"), "{seen}");
	assert!(seen.ends_with("hands P=nil S=nil attached [Shovel Back=Base.BaseballBat]"), "{seen}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

// ledger: weapon.equip.hotbar.001
#[test]
fn a_key_for_another_slot_puts_the_held_attached_item_away_and_equips_the_new_one() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SETUP);
	game.lua(ATTACH_TO_SLOT_OF);
	game.frames(30);
	game.lua("PZR_ATTACH(PZR_BAT, 1)");
	settle(&mut game);
	let second = game.text("PZR_ATTACH(PZR_HAMMER, nil)");
	assert!(second != "-1" && second != "1", "the hammer takes a belt slot: {second}");
	settle(&mut game);
	game.tap(KEY_1);
	settle(&mut game);
	game.lua("PZR_LOG = {}");
	game.tap(
		KEY_1 + u16::try_from(second.parse::<i32>().expect("a slot") - 1).expect("a small index"),
	);
	let (_, seen) = settle(&mut game);
	assert!(
		seen.contains("hands P=Base.Hammer S=nil"),
		"the hammer is in the primary hand: {seen}"
	);
	assert!(seen.contains("Shovel Back=Base.BaseballBat"), "the bat went back to its slot: {seen}");
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}
