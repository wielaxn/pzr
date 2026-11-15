//! The timed action engine in a live game: the actions the shipped queue starts for the played character run on its updates, in the order the
//! stock's engine calls them, and the character's state the Lua asks about is the state the simulation holds (spec/sim/timed-actions.md TA3 to TA10;
//! docs/design/lua.md, "One character"), and the player's own input stops what its flags say (player-interaction PJ5).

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
/// More updates than the longest action of the tests needs at any multiplier.
const UPDATES_TO_FINISH: u32 = 30;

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
/// Two actions of the shipped base class that record every callback the engine makes.
const RECORDING_ACTIONS: &str = r#"
PZR_SEQ = {}
local Act = ISBaseTimedAction:derive("PzrRecording")
function Act:isValid() return true end
function Act:waitToStart() return false end
function Act:start() PZR_SEQ[#PZR_SEQ + 1] = self.name .. ".start" end
function Act:perform() PZR_SEQ[#PZR_SEQ + 1] = self.name .. ".perform" ISBaseTimedAction.perform(self) end
function Act:complete() PZR_SEQ[#PZR_SEQ + 1] = self.name .. ".complete" return true end
function Act:stop() PZR_SEQ[#PZR_SEQ + 1] = self.name .. ".stop" ISBaseTimedAction.stop(self) end
function Act:new(c, name, t)
	local o = ISBaseTimedAction.new(self, c)
	o.name, o.maxTime, o.stopOnWalk, o.stopOnRun, o.stopOnAim = name, t, false, false, false
	return o
end
PZR_ACT = Act
"#;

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
		cache,
	};
	game.play();
	Some(game)
}

fn queue_the_recording_actions(game: &Game) {
	game.lua(RECORDING_ACTIONS);
	game.lua(
		"local p = getSpecificPlayer(0)
		ISTimedActionQueue.add(PZR_ACT:new(p, 'A', 4))
		ISTimedActionQueue.add(PZR_ACT:new(p, 'B', 3))",
	);
}

#[test]
fn the_actions_the_queue_starts_for_the_played_player_run_on_its_updates_in_the_stocks_order() {
	let Some(mut game) = started() else {
		return;
	};
	queue_the_recording_actions(&game);
	assert_eq!(
		game.text("table.concat(PZR_SEQ, ' ')"),
		"A.start",
		"the first start is inside the add call"
	);
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():size()"), "1");
	game.frames(UPDATES_TO_FINISH);
	assert_eq!(
		game.text("table.concat(PZR_SEQ, ' ')"),
		"A.start A.perform B.start A.complete B.perform B.complete"
	);
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():size()"), "0");
	assert_eq!(
		game.text("#ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0)).queue"),
		"0"
	);
}

#[test]
fn stopping_the_running_action_drops_the_queued_ones() {
	let Some(mut game) = started() else {
		return;
	};
	queue_the_recording_actions(&game);
	game.frames(1);
	game.lua("getSpecificPlayer(0):StopAllActionQueue()");
	game.frames(UPDATES_TO_FINISH);
	assert_eq!(game.text("table.concat(PZR_SEQ, ' ')"), "A.start A.stop");
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():isEmpty()"), "true");
}

#[test]
fn the_player_state_the_lua_asks_about_is_the_state_the_simulation_holds() {
	let Some(mut game) = started() else {
		return;
	};
	game.frames(5);
	assert_eq!(game.text("getSpecificPlayer(0):isPlayerMoving()"), "false");
	game.frames_holding(
		10,
		HeldDirections {
			down: true,
			..HeldDirections::default()
		},
	);
	assert_eq!(game.text("getSpecificPlayer(0):isPlayerMoving()"), "true");
	assert_eq!(game.text("getSpecificPlayer(0):isAiming()"), "false");
	assert_eq!(game.text("getSpecificPlayer(0):isSneaking()"), "false");
	game.frames(5);
	assert_eq!(game.text("getSpecificPlayer(0):isPlayerMoving()"), "false");
}

/// An action that stops on walking and one that does not, built as the recording action but with its stop flags given.
fn queue_one_action(
	game: &Game,
	stop_on_walk: bool,
) {
	game.lua(RECORDING_ACTIONS);
	game.lua(&format!(
		"local p = getSpecificPlayer(0)
		 local a = PZR_ACT:new(p, 'A', 400)
		 a.stopOnWalk = {stop_on_walk}
		 ISTimedActionQueue.add(a)"
	));
}

#[test]
fn walking_by_the_players_own_input_stops_an_action_that_stops_on_walking() {
	let Some(mut game) = started() else {
		return;
	};
	queue_one_action(&game, true);
	game.frames(3);
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():size()"), "1");
	game.frames_holding(
		5,
		HeldDirections {
			down: true,
			..HeldDirections::default()
		},
	);
	assert_eq!(game.text("table.concat(PZR_SEQ, ' ')"), "A.start A.stop");
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():isEmpty()"), "true");
}

#[test]
fn walking_does_not_stop_an_action_that_does_not_stop_on_walking() {
	let Some(mut game) = started() else {
		return;
	};
	queue_one_action(&game, false);
	game.frames_holding(
		5,
		HeldDirections {
			down: true,
			..HeldDirections::default()
		},
	);
	assert_eq!(game.text("table.concat(PZR_SEQ, ' ')"), "A.start");
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():size()"), "1");
}

/// The names of the engine the first-slice action classes call that a missing placeholder would answer for (the label of a missing name is
/// `Class.member`).
const ACTION_NAMES: [&str; 24] = [
	"getEquipSound",
	"getUnequipSound",
	"getEatTime",
	"getEatType",
	"hasTag",
	"setJobType",
	"getJobType",
	"getIsCraftingConsumed",
	"canBeActivated",
	"isForceDropHeavyItem",
	"isWearingAwkwardGloves",
	"isSitting",
	"getVehicle",
	"tooDarkToRead",
	"shouldBeTurning",
	"getContainerPosition",
	"getTakeSound",
	"getPutSound",
	"isVehicleSeat",
	"setHasBeenLooted",
	"TreatAsSolidFloor",
	"AddWorldInventoryItem",
	"getTotalWeightOfItemsOnFloor",
	"getAlreadyReadPages",
];

#[test]
fn the_first_slice_actions_run_in_the_live_game_without_a_missing_name() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(
		"local p = getSpecificPlayer(0)
		 local inv = p:getInventory()
		 PZR_HAMMER = instanceItem('Base.Hammer')
		 PZR_NAILS = instanceItem('Base.Nails')
		 PZR_BAG = instanceItem('Base.Bag_Schoolbag')
		 inv:AddItem(PZR_HAMMER) inv:AddItem(PZR_NAILS) inv:AddItem(PZR_BAG)
		 ISTimedActionQueue.add(ISEquipWeaponAction:new(p, PZR_HAMMER, 50, true, false))
		 ISTimedActionQueue.add(ISInventoryTransferAction:new(p, PZR_NAILS, inv, PZR_BAG:getInventory()))",
	);
	game.frames(400);
	assert_eq!(game.text("getSpecificPlayer(0):getPrimaryHandItem() == PZR_HAMMER"), "true");
	assert_eq!(game.text("getSpecificPlayer(0):getVariableString('Weapon')"), "1handed");
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():size()"), "0");
	assert_eq!(game.text("PZR_NAILS:getContainer() == PZR_BAG:getInventory()"), "true");
	let missing = game.menu.host().client().not_yet.calls();
	let called: Vec<&String> = missing
		.keys()
		.filter(|label| ACTION_NAMES.iter().any(|name| label.ends_with(&format!(".{name}"))))
		.collect();
	assert!(called.is_empty(), "missing names called by the actions: {called:?}");
}

/// Names of the engine that eating, drinking, taking a pill and reading call (spec sim/timed-actions.md TA50 to TA53).
const CONSUME_NAMES: [&str; 4] = ["Eat", "DrinkFluid", "JustTookPill", "ReadLiterature"];

#[test]
fn eating_and_taking_a_pill_through_the_shipped_actions_change_the_players_body_and_items() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(
		"local p = getSpecificPlayer(0)
		 local inv = p:getInventory()
		 PZR_APPLE = instanceItem('Base.Apple')
		 PZR_PILLS = instanceItem('Base.Pills')
		 inv:AddItem(PZR_APPLE) inv:AddItem(PZR_PILLS)
		 p:getStats():set(CharacterStat.HUNGER, 0.6)
		 PZR_HUNGER_BEFORE = p:getStats():get(CharacterStat.HUNGER)
		 ISTimedActionQueue.add(ISEatFoodAction:new(p, PZR_APPLE, 0.5))
		 ISTimedActionQueue.add(ISTakePillAction:new(p, PZR_PILLS))",
	);
	game.frames(600);
	assert_eq!(game.text("getSpecificPlayer(0):getCharacterActions():size()"), "0");
	assert_eq!(game.text("tostring(PZR_APPLE:getHungChange())"), "-0.07999999821186066");
	assert_eq!(game.text("string.format('%.1f', PZR_PILLS:getCurrentUsesFloat())"), "0.9");
	assert_eq!(
		game.text(
			"tostring(PZR_HUNGER_BEFORE - getSpecificPlayer(0):getStats():get(CharacterStat.HUNGER) > 0.07)"
		),
		"true"
	);
	let missing = game.menu.host().client().not_yet.calls();
	let called: Vec<&String> = missing
		.keys()
		.filter(|label| CONSUME_NAMES.iter().any(|name| label.ends_with(&format!(".{name}"))))
		.collect();
	assert!(called.is_empty(), "missing names called by the actions: {called:?}");
}
