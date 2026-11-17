//! The interact key in a live game over the real map (spec/sim/player-interaction.md PI1 to PI5, world-interaction.md WI1, WI5 to WI7): the stock's door
//! trials of `tests/oracle/world_interaction/interact_client.lua` run on our client (the door of the house at 10722, 10275, with and without its key, from
//! the room and from outdoors, with taps and holds of E), and the event of a key that finds nothing at a fridge. The stock's states are read from the
//! golden run at run time.

use std::time::Duration;

use pz_animation::ActionMachine;
use pz_camera::logic::actions::HeldGaitKeys;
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
		self.frames_with(count, held, HeldGaitKeys::default());
	}

	/// `count` frames, each one update, with these keys held.
	fn frames_with(
		&mut self,
		count: u32,
		held: HeldDirections,
		gait: HeldGaitKeys,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held,
					gait,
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

	/// The action state the machine of the local player is in, in lower case; empty before the game runs.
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

/// The keys that walk the player south (backward and left) and north (forward and right): the stock's compass.
const SOUTH: HeldDirections = HeldDirections {
	up: false,
	down: true,
	left: true,
	right: false,
};
const NORTH: HeldDirections = HeldDirections {
	up: true,
	down: false,
	left: false,
	right: true,
};

/// The key number the stock's capture gave the door.
const DOOR_KEY: i64 = 4242;

/// The Lua the trials share: the door of the capture, its state as the stock's report writes it, and the count of `OnContextKey` events.
const TRIAL_LUA: &str = r#"
PZR_CTX = 0
PZR_CONTAINER = 0
Events.OnContextKey.Add(function(p, ms) PZR_CTX = PZR_CTX + 1 end)
Events.OnContainerUpdate.Add(function() PZR_CONTAINER = PZR_CONTAINER + 1 end)
function PZR_DOOR()
	local objs = getCell():getGridSquare(10722, 10275, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
function PZR_STATE()
	local d = PZR_DOOR()
	return tostring(d:IsOpen()) .. "/" .. tostring(d:isLocked()) .. "/" .. tostring(d:isLockedByKey()) .. "/" .. tostring(d:getKeyId())
end
PZR_GIVEN = {}
function PZR_KEYS(numbers)
	local inv = getSpecificPlayer(0):getInventory()
	for _, k in ipairs(PZR_GIVEN) do inv:Remove(k) end
	PZR_GIVEN = {}
	for _, n in ipairs(numbers) do
		local k = inv:AddItem("Base.Key1")
		k:setKeyId(n)
		PZR_GIVEN[#PZR_GIVEN + 1] = k
	end
end
function PZR_RESET(key, locked, lbk, open)
	local d = PZR_DOOR()
	d:setKeyId(key)
	d:setLockedByKey(lbk)
	d:setLocked(locked)
	if d:IsOpen() ~= open then d:ToggleDoorSilent() end
end
"#;

/// One door trial of the stock's run: the tag, where the player stood and which way, the keys it carried, the state the door was in, how many
/// updates E was held, and the state of the door 150 updates later.
struct DoorTrial {
	tag: String,
	at: (f64, f64),
	north: bool,
	keys: Vec<i64>,
	before: (i64, bool, bool, bool),
	updates: u32,
	after: String,
}

/// The door trials of the stock's run `wi-interact-...` that has the room-side tags, read from `.local/golden/world_interaction`.
fn golden_door_trials() -> Vec<DoorTrial> {
	let root = repo_root().join(".local/golden/world_interaction");
	let Some(entries) = std::fs::read_dir(&root).ok() else {
		return Vec::new();
	};
	for run in entries.filter_map(Result::ok).map(|entry| entry.path()) {
		let text = std::fs::read_to_string(run.join("mod_output.jsonl")).unwrap_or_default();
		if !text.contains("door_plainlock_outdoor_key_e3") {
			continue;
		}
		let rows: Vec<serde_json::Value> =
			text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
		return rows
			.iter()
			.filter(|row| row["ev"] == "trial_start")
			.filter_map(|start| {
				let tag = start["tag"].as_str()?.to_owned();
				if !tag.starts_with("door_") {
					return None;
				}
				let end = rows.iter().find(|row| row["ev"] == "trial_end" && row["tag"] == tag)?;
				let before = &start["before"];
				let keys = if tag.contains("wrongkey") {
					vec![DOOR_KEY + 1]
				} else if tag.contains("_key_") {
					vec![DOOR_KEY]
				} else {
					Vec::new()
				};
				Some(DoorTrial {
					at: (start["x"].as_f64()?, start["y"].as_f64()?),
					north: start["dir"] == "N",
					keys,
					before: (
						before["key"].as_i64()?,
						before["locked"].as_bool()?,
						before["lbk"].as_bool()?,
						before["open"].as_bool()?,
					),
					updates: start["updates"].as_u64()? as u32,
					after: state_text(&end["after"]),
					tag,
				})
			})
			.collect();
	}
	Vec::new()
}

/// The state text `PZR_STATE` writes, from the stock's row.
fn state_text(state: &serde_json::Value) -> String {
	format!(
		"{}/{}/{}/{}",
		state["open"].as_bool().unwrap_or(false),
		state["locked"].as_bool().unwrap_or(false),
		state["lbk"].as_bool().unwrap_or(false),
		state["key"].as_i64().unwrap_or(-1)
	)
}

fn stand_facing(
	game: &mut Game,
	at: (f64, f64),
	north: bool,
) {
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({}) p:setY({})", at.0, at.1));
	game.frames(3);
	// the keys of the way set the facing at once; a few updates of them leave the player where it stands (the door or the room's wall is in the way)
	game.frames_holding(
		4,
		if north {
			NORTH
		} else {
			SOUTH
		},
	);
	game.frames(20);
}

fn press_e(
	game: &mut Game,
	updates: u32,
) {
	let down = HeldGaitKeys {
		interact: true,
		..HeldGaitKeys::default()
	};
	game.frames_with(updates, HeldDirections::default(), down);
	game.frames(10);
}

#[test]
fn the_stocks_door_trials_come_out_the_same_with_the_interact_key_on_our_client() {
	let trials = golden_door_trials();
	if trials.is_empty() {
		eprintln!(
			"skipped: no golden run wi-interact with the door trials under .local/golden/world_interaction"
		);
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	// the squares of the house must be loaded before anything is looked up
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10272.5)");
	game.frames(90);
	game.lua(TRIAL_LUA);
	let mut differing = Vec::new();
	for trial in &trials {
		let (key, locked, lbk, open) = trial.before;
		game.lua(&format!("PZR_RESET({key}, {locked}, {lbk}, {open})"));
		let keys: Vec<String> = trial.keys.iter().map(i64::to_string).collect();
		game.lua(&format!("PZR_KEYS({{{}}})", keys.join(",")));
		stand_facing(&mut game, trial.at, trial.north);
		press_e(&mut game, trial.updates);
		let ours = game.text("PZR_STATE()");
		if ours != trial.after {
			differing.push(format!("{}: stock {} ours {}", trial.tag, trial.after, ours));
		}
		// no event for a door that was found
		assert_eq!(game.text("PZR_CTX"), "0", "{}: a door was found, so no key event", trial.tag);
	}
	eprintln!(
		"door trials compared with the stock's: {}, differing: {}",
		trials.len(),
		differing.len()
	);
	assert!(
		differing.is_empty(),
		"{} of {} trials differ:\n{}",
		differing.len(),
		trials.len(),
		differing.join("\n")
	);
}

#[test]
fn a_door_opens_for_a_tap_and_a_hold_toggles_it_twice_and_a_fridge_fires_the_key_event() {
	let trials = golden_door_trials();
	if trials.is_empty() {
		eprintln!("skipped: no golden run wi-interact under .local/golden/world_interaction");
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10272.5)");
	game.frames(90);
	game.lua(TRIAL_LUA);
	let room = (10722.5, 10274.5);
	// the toggles of WI1: 29 updates once, 31 and 45 twice (open, then closed again)
	for (updates, expected) in [(3, "true"), (29, "true"), (31, "false"), (45, "false")] {
		game.lua(&format!("PZR_RESET({DOOR_KEY}, false, false, false) PZR_CONTAINER = 0"));
		stand_facing(&mut game, room, false);
		press_e(&mut game, updates);
		let moved = if expected == "true" {
			"1"
		} else {
			"2"
		};
		assert_eq!(
			game.text("PZR_CONTAINER"),
			moved,
			"{updates} updates: the container update fires once for each toggle"
		);
		assert_eq!(
			game.text("tostring(PZR_DOOR():IsOpen())"),
			expected,
			"{updates} updates of E at an unlocked door"
		);
	}
	// the door in the way again: an open door lets the player through, so walking south goes out and the next tap closes it
	game.lua(&format!("PZR_RESET({DOOR_KEY}, false, false, false)"));
	// a fridge: nothing for the key, one event for a tap, 16 to 19 for 45 updates
	game.lua("PZR_CTX = 0");
	stand_facing(&mut game, (10683.51, 10247.54), true);
	press_e(&mut game, 3);
	assert_eq!(game.text("PZR_CTX"), "1", "a tap at a fridge");
	game.lua("PZR_CTX = 0");
	press_e(&mut game, 45);
	let held: i64 = game.text("PZR_CTX").parse().expect("a count");
	assert!((16..=19).contains(&held), "a 45-update hold at a fridge fired {held} events");
}

/// WI3: what the engine starts through `triggerContextualAction` reaches the handlers added to `Hook.ContextualAction` with the name, the player and
/// the parameters, and is dropped while the player does an action unless its name is on the allowed list.
#[test]
fn a_contextual_action_reaches_the_hook_and_is_dropped_while_an_action_runs() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(
		"PZR_HOOKED = {}
		 Hook.ContextualAction.Add(function(name, player, a, b)
			if name:find('^Pzr') then PZR_HOOKED[#PZR_HOOKED + 1] = name .. ':' .. tostring(player == getSpecificPlayer(0)) .. ':' .. tostring(a) .. ':' .. tostring(b) end
		 end)
		 local p = getSpecificPlayer(0)
		 p:triggerContextualAction('PzrFirst', 7, 8)",
	);
	assert_eq!(game.text("table.concat(PZR_HOOKED, ',')"), "PzrFirst:true:7:8");
	game.lua(
		"local p = getSpecificPlayer(0)
		 local Act = ISBaseTimedAction:derive('PzrLong')
		 function Act:isValid() return true end
		 function Act:waitToStart() return false end
		 function Act:new(c) local o = ISBaseTimedAction.new(self, c) o.maxTime = 600 o.stopOnWalk = false o.stopOnRun = false o.stopOnAim = false return o end
		 ISTimedActionQueue.add(Act:new(p))",
	);
	game.frames(5);
	assert_eq!(game.text("getSpecificPlayer(0):isDoingActionThatCanBeCancelled()"), "true");
	game.lua("getSpecificPlayer(0):triggerContextualAction('PzrSecond', 1)");
	assert_eq!(game.text("#PZR_HOOKED"), "1", "dropped while an action runs");
}

// ------------------------------------------------------------------------------------------------------------------------------ the windows

// The window of the stock's capture: on the west edge of (10725, 10266); its west side (x 10724) is the room, its east side (x 10725) is outdoors.

/// The Lua the window trials share: the window, its state as the stock's report writes it, the resets, and the counts of the events.
const WINDOW_LUA: &str = r#"
PZR_CTX = 0
PZR_CONTAINER = 0
Events.OnContextKey.Add(function(p, ms) PZR_CTX = PZR_CTX + 1 end)
Events.OnContainerUpdate.Add(function() PZR_CONTAINER = PZR_CONTAINER + 1 end)
function PZR_WINDOW()
	local objs = getCell():getGridSquare(10725, 10266, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoWindow") then return objs:get(i) end
	end
end
function PZR_WIN()
	local w = PZR_WINDOW()
	return tostring(w:IsOpen()) .. "/" .. tostring(w:isLocked()) .. "/" .. tostring(w:isPermaLocked()) .. "/" .. tostring(w:isSmashed())
end
function PZR_WRESET(open, locked, perma)
	local w = PZR_WINDOW()
	if w:IsOpen() ~= open then w:ToggleWindow(getSpecificPlayer(0)) end
	w:setIsLocked(locked)
	w:setPermaLocked(perma)
end
"#;

/// One window trial of the stock's run: the tag, where the player stood and which way, the state the window was in, how many updates E was held, the
/// window's state 150 updates later, and when the state began, the window changed and the state ended, in updates from the key-down request.
struct WindowTrial {
	tag: String,
	at: (f64, f64),
	facing: &'static str,
	before: (bool, bool, bool),
	updates: u32,
	after: String,
	begin: Option<u32>,
	flip: Option<u32>,
	end: Option<u32>,
	context_events: u32,
}

/// The `win_` trials of the stock's run that are not the climb, the curtain or the struggle (E held at an open window climbs: TRV3; the curtain is S4a.4; the
/// struggle at a locked window is drawn).
const WINDOW_TRIALS: [&str; 7] = [
	"win_closed_room_e3",
	"win_closed_room_e31",
	"win_closed_room_e45",
	"win_closed_outdoor_e3",
	"win_open_room_e3",
	"win_locked_room_e3",
	"win_perma_room_e45",
];

fn golden_window_trials() -> Vec<WindowTrial> {
	let root = repo_root().join(".local/golden/world_interaction");
	let Some(entries) = std::fs::read_dir(&root).ok() else {
		return Vec::new();
	};
	for run in entries.filter_map(Result::ok).map(|entry| entry.path()) {
		let text = std::fs::read_to_string(run.join("mod_output.jsonl")).unwrap_or_default();
		if !text.contains("win_closed_room_e3") {
			continue;
		}
		let rows: Vec<serde_json::Value> =
			text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
		return rows
			.iter()
			.filter(|row| row["ev"] == "trial_start")
			.filter_map(|start| {
				let tag = start["tag"].as_str()?.to_owned();
				if !WINDOW_TRIALS.contains(&tag.as_str()) {
					return None;
				}
				let end = rows.iter().find(|row| row["ev"] == "trial_end" && row["tag"] == tag)?;
				let before = &start["before"];
				let changes = end["changes"].as_array()?;
				let change_at = |wanted: &dyn Fn(&serde_json::Value) -> bool| {
					changes
						.iter()
						.find(|change| wanted(change))
						.and_then(|change| change["at"].as_u64())
						.map(|at| at as u32)
				};
				Some(WindowTrial {
					at: (start["x"].as_f64()?, start["y"].as_f64()?),
					facing: if start["dir"] == "E" {
						"E"
					} else {
						"W"
					},
					before: (
						before["open"].as_bool()?,
						before["locked"].as_bool()?,
						before["perma"].as_bool()?,
					),
					updates: start["updates"].as_u64()? as u32,
					after: window_text(&end["after"]),
					begin: change_at(&|change| {
						change["state"].as_str().is_some_and(|state| state.ends_with("WindowState"))
					}),
					flip: change_at(&|change| {
						change["obj"]
							.as_str()
							.is_some_and(|obj| obj.contains("open=") && flipped(obj, before))
					}),
					end: change_at(&|change| change["state"] == "IdleState"),
					context_events: end["ctxEvents"].as_u64()? as u32,
					tag,
				})
			})
			.collect();
	}
	Vec::new()
}

/// Whether the object text of a change has the window's `open` flag the other way from the `before` row.
fn flipped(
	obj: &str,
	before: &serde_json::Value,
) -> bool {
	let now = obj.contains("open=true");
	before["open"].as_bool() != Some(now)
}

/// The state text `PZR_WIN` writes, from the stock's row.
fn window_text(state: &serde_json::Value) -> String {
	format!(
		"{}/{}/{}/{}",
		state["open"].as_bool().unwrap_or(false),
		state["locked"].as_bool().unwrap_or(false),
		state["perma"].as_bool().unwrap_or(false),
		state["smashed"].as_bool().unwrap_or(false)
	)
}

/// The keys that turn the player to face east or west (the stock's compass).
fn facing_keys(facing: &str) -> HeldDirections {
	if facing == "E" {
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

/// What one trial did, in updates from the first update of the press.
#[derive(Debug, Default)]
struct WindowRun {
	begin: Option<u32>,
	flip: Option<u32>,
	end: Option<u32>,
}

/// Stands the player at the stock's place facing its way, presses E for `updates` updates and watches 220 more: when the state began, when the window
/// changed and when the state ended.
fn run_window_trial(
	game: &mut Game,
	trial: &WindowTrial,
) -> (WindowRun, String) {
	let (open, locked, perma) = trial.before;
	game.lua(&format!("PZR_WRESET({open}, {locked}, {perma}) PZR_CTX = 0 PZR_CONTAINER = 0"));
	game.lua(&format!(
		"local p = getSpecificPlayer(0) p:setX({}) p:setY({})",
		trial.at.0, trial.at.1
	));
	game.frames(3);
	game.frames_holding(4, facing_keys(trial.facing));
	game.frames(20);
	let before_window = game.text("PZR_WIN()");
	let down = HeldGaitKeys {
		interact: true,
		..HeldGaitKeys::default()
	};
	let mut run = WindowRun::default();
	for update in 1..=trial.updates + 220 {
		let gait = if update <= trial.updates {
			down
		} else {
			HeldGaitKeys::default()
		};
		game.frames_with(1, HeldDirections::default(), gait);
		let state = game.machine_state();
		if run.begin.is_none() && (state == "openwindow" || state == "closewindow") {
			run.begin = Some(update);
		}
		if run.flip.is_none() && game.text("PZR_WIN()") != before_window {
			run.flip = Some(update);
		}
		if run.begin.is_some()
			&& run.end.is_none()
			&& state != "openwindow"
			&& state != "closewindow"
		{
			run.end = Some(update);
		}
	}
	(run, game.text("PZR_WIN()"))
}

/// The stock's window trials on our client: the same end states, the key event where the stock fires it, and the animation's timeline inside the spread of
/// the stock's own rows (the stock's animation counts real time, so its rows differ by a few updates).
#[test]
fn the_stocks_window_trials_come_out_the_same_with_the_interact_key_on_our_client() {
	let trials = golden_window_trials();
	if trials.is_empty() {
		eprintln!(
			"skipped: no golden run wi-interact with the window trials under .local/golden/world_interaction"
		);
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(WINDOW_LUA);
	let mut differing = Vec::new();
	let mut spans: Vec<(String, WindowRun, &WindowTrial)> = Vec::new();
	for trial in &trials {
		let (run, after) = run_window_trial(&mut game, trial);
		eprintln!(
			"{}: ours {run:?} {after} stock begin {:?} flip {:?} end {:?} {}",
			trial.tag, trial.begin, trial.flip, trial.end, trial.after
		);
		if after != trial.after {
			differing.push(format!("{}: stock {} ours {}", trial.tag, trial.after, after));
		}
		let context: u32 = game.text("PZR_CTX").parse().expect("a count");
		if trial.context_events == 0 && context != 0
			|| trial.context_events != 0 && !(16..=19).contains(&context)
		{
			differing.push(format!(
				"{}: stock fired {} key events, ours {context}",
				trial.tag, trial.context_events
			));
		}
		spans.push((trial.tag.clone(), run, trial));
	}
	for (tag, run, stock) in &spans {
		let (Some(stock_begin), Some(stock_flip), Some(stock_end)) =
			(stock.begin, stock.flip, stock.end)
		else {
			continue;
		};
		let (Some(begin), Some(flip), Some(end)) = (run.begin, run.flip, run.end) else {
			differing.push(format!("{tag}: the state or the flip never came: {run:?}"));
			continue;
		};
		let kind = tag.contains("_open_");
		let pooled: Vec<&WindowTrial> = trials
			.iter()
			.filter(|other| {
				other.tag.contains("_open_") == kind
					&& other.begin.is_some()
					&& other.flip.is_some()
					&& other.end.is_some()
			})
			.collect();
		let flips: Vec<u32> =
			pooled.iter().map(|other| other.flip.unwrap() - other.begin.unwrap()).collect();
		let ends: Vec<u32> =
			pooled.iter().map(|other| other.end.unwrap() - other.begin.unwrap()).collect();
		let within = |ours: u32, stock: &[u32]| {
			let (low, high) = (*stock.iter().min().unwrap(), *stock.iter().max().unwrap());
			ours + TOLERANCE >= low && ours <= high + TOLERANCE
		};
		if !within(flip - begin, &flips) || !within(end - begin, &ends) {
			differing.push(format!(
				"{tag}: ours flip {} end {} after the state began; stock spread flips {flips:?} ends {ends:?} (this trial {} and {})",
				flip - begin,
				end - begin,
				stock_flip - stock_begin,
				stock_end - stock_begin
			));
		}
	}
	eprintln!(
		"window trials compared with the stock's: {}, differing: {}",
		trials.len(),
		differing.len()
	);
	assert!(
		differing.is_empty(),
		"{} of {} trials differ:\n{}",
		differing.len(),
		trials.len(),
		differing.join("\n")
	);
}

/// The updates of slack on the stock's spread: the stock's animation clock counts real time.
const TOLERANCE: u32 = 4;

// ------------------------------------------------------------------------------------------------------------------------------ the climb through a window

/// The stock's trials of E held at an open window, from `win_open_room_e45` and `win_open_outdoor_e45`: where the player stood, which way it faced, how long
/// E was held, and the per-update rows of the trial (the place and whether the climb state was entered), counted from the press.
struct StockClimb {
	tag: &'static str,
	at: (f64, f64),
	facing: &'static str,
	updates: u32,
	/// The place and the state name of each update of the stock's trial.
	rows: Vec<((f64, f64), String)>,
}

impl StockClimb {
	/// The update at which the stock's climb state was entered, and the one at which it was left.
	fn span(&self) -> Option<(usize, usize)> {
		let begin = self.rows.iter().position(|(_, state)| state == "ClimbThroughWindowState")?;
		let end = begin
			+ self.rows[begin..].iter().position(|(_, state)| state != "ClimbThroughWindowState")?;
		Some((begin, end))
	}
}

const CLIMB_TRIALS: [&str; 2] = ["win_open_room_e45", "win_open_outdoor_e45"];

fn golden_climbs() -> Vec<StockClimb> {
	let root = repo_root().join(".local/golden/world_interaction");
	let Some(entries) = std::fs::read_dir(&root).ok() else {
		return Vec::new();
	};
	for run in entries.filter_map(Result::ok).map(|entry| entry.path()) {
		let text = std::fs::read_to_string(run.join("mod_output.jsonl")).unwrap_or_default();
		if !text.contains("win_open_room_e45") {
			continue;
		}
		let rows: Vec<serde_json::Value> =
			text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
		return CLIMB_TRIALS
			.iter()
			.filter_map(|tag| {
				let start = rows.iter().find(|row| row["ev"] == "trial_start" && row["tag"] == *tag)?;
				let path = rows
					.iter()
					.filter(|row| row["kind"] == "row" && row["tag"] == *tag)
					.filter_map(|row| {
						let p = &row["p"];
						Some(((p["x"].as_f64()?, p["y"].as_f64()?), p["st"].as_str()?.to_owned()))
					})
					.collect();
				Some(StockClimb {
					tag,
					at: (start["x"].as_f64()?, start["y"].as_f64()?),
					facing: if start["dir"] == "E" {
						"E"
					} else {
						"W"
					},
					updates: start["updates"].as_u64()? as u32,
					rows: path,
				})
			})
			.collect();
	}
	Vec::new()
}

/// The player's place, from the Lua.
fn place_of(game: &Game) -> (f64, f64) {
	let text = game.text("getSpecificPlayer(0):getX() .. ' ' .. getSpecificPlayer(0):getY()");
	let mut parts = text.split(' ').map(|part| part.parse::<f64>().expect("a number"));
	(parts.next().expect("x"), parts.next().expect("y"))
}

/// What our climb did: the update at which the state began, the one at which it ended and the places of the updates in it, counted from the press.
#[derive(Debug, Default)]
struct ClimbRun {
	begin: Option<usize>,
	end: Option<usize>,
	path: Vec<(f64, f64)>,
	end_place: (f64, f64),
}

fn run_climb_trial(
	game: &mut Game,
	trial: &StockClimb,
) -> ClimbRun {
	game.lua("PZR_WRESET(true, false, false) PZR_CTX = 0 PZR_CONTAINER = 0");
	press_at_the_sill(game, trial.at, trial.facing, trial.updates as usize)
}

/// Stands the player at `at` facing east or west, presses E for `updates` updates and watches 200 more: when the climb state began and ended, and the places.
fn press_at_the_sill(
	game: &mut Game,
	at: (f64, f64),
	facing: &str,
	updates: usize,
) -> ClimbRun {
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({}) p:setY({})", at.0, at.1));
	game.frames(3);
	game.frames_holding(4, facing_keys(facing));
	game.frames(20);
	let down = HeldGaitKeys {
		interact: true,
		..HeldGaitKeys::default()
	};
	let mut run = ClimbRun::default();
	for update in 1..=updates + 200 {
		let gait = if update <= updates {
			down
		} else {
			HeldGaitKeys::default()
		};
		game.frames_with(1, HeldDirections::default(), gait);
		let state = game.machine_state();
		let climbing = state == "climbwindow";
		if climbing && run.begin.is_none() {
			run.begin = Some(update);
		}
		if run.begin.is_some() && run.end.is_none() {
			run.path.push(place_of(game));
			if !climbing {
				run.end = Some(update);
			}
		}
	}
	run.end_place = place_of(game);
	run
}

/// E held at an open window climbs through it on our client as in the stock: the same state began a hold's half second after the press, the climb lasts
/// the same updates (within 2), and the player ends the same distance past the window's line.
#[test]
fn e_held_at_an_open_window_climbs_through_it_as_in_the_stock() {
	let trials = golden_climbs();
	if trials.is_empty() {
		eprintln!("skipped: no golden run wi-interact with the climb trials under .local/golden/world_interaction");
		return;
	}
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(WINDOW_LUA);
	let mut differing = Vec::new();
	for trial in &trials {
		let run = run_climb_trial(&mut game, trial);
		let (Some((stock_begin, stock_end)), Some(begin), Some(end)) = (trial.span(), run.begin, run.end)
		else {
			differing.push(format!("{}: no climb: ours {run:?}", trial.tag));
			continue;
		};
		let stock_length = stock_end - stock_begin;
		let length = end - begin;
		let stock_place = trial.rows[stock_end].0;
		let off = (run.path.last().map_or(0.0, |place| place.0) - stock_place.0)
			.hypot(run.path.last().map_or(0.0, |place| place.1) - stock_place.1);
		eprintln!(
			"{}: stock began at {stock_begin} and lasted {stock_length}, ours began at {begin} and lasted {length}; ends {:.3} from the stock's",
			trial.tag, off
		);
		if length.abs_diff(stock_length) > 2 || begin.abs_diff(stock_begin) > 8 || off > 0.05 {
			differing.push(format!("{}: stock {stock_begin}+{stock_length} ours {begin}+{length}, {off:.3} tile apart", trial.tag));
		}
	}
	assert!(differing.is_empty(), "{}", differing.join("\n"));
}

/// E at a window with its glass broken (measured on the stock, 28 trials): a tap at a window whose glass is left does nothing and a hold climbs through it; a
/// tap at a window whose glass is out climbs through at once; a plank across it stops both (shipped Lua handler, `climbThroughWindow` of the engine).
#[test]
fn e_at_a_broken_window_climbs_on_a_hold_when_the_glass_is_left_and_on_a_tap_when_it_is_out() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10724.5) p:setY(10266.5)");
	game.frames(90);
	game.lua(WINDOW_LUA);
	let room = (10724.6, 10266.5);
	for (name, glass_out, updates, climbs, begin_at_most) in [
		("glass left, a tap", false, 3, false, 0),
		("glass left, a hold", false, 45, true, 36),
		("glass out, a tap", true, 3, true, 16),
		("glass out, a hold", true, 45, true, 36),
	] {
		game.lua(&format!(
			"PZR_WRESET(true, false, false) local w = PZR_WINDOW() w:setSmashed(true) w:setGlassRemoved({glass_out}) PZR_CTX = 0"
		));
		let run = press_at_the_sill(&mut game, room, "E", updates);
		eprintln!("{name}: {run:?}");
		assert_eq!(run.begin.is_some(), climbs, "{name}: the climb {run:?}");
		if let (Some(begin), Some(end)) = (run.begin, run.end) {
			assert!(begin <= begin_at_most, "{name}: the climb began {begin} updates after the press");
			assert!((82..=86).contains(&(end - begin)), "{name}: the climb lasted {} updates", end - begin);
			assert!(run.end_place.0 > 10725.0, "{name}: the player ended on the far side: {:?}", run.end_place);
		}
	}
	game.lua("local w = PZR_WINDOW() w:setSmashed(false) w:setGlassRemoved(false)");
}
