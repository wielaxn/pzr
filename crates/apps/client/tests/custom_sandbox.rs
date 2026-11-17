//! The custom sandbox path of the new-game flow (roadmap A7, B2; queue SO tasks): the shipped Lua's sandbox screen runs on the engine, its choices reach the
//! world the loading screen builds, and the presets of the screen (the install's, the user's saved ones) are read, written and deleted in the stock's
//! folders and formats. The Lua world is driven through the screens' own functions and a real click on the Custom Sandbox panel; no window, no GPU.
//! Skipped with a message when the install or the API list is missing.

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::{ClientStart, LuaHost, Screen};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
const LEFT_BUTTON: usize = 0;
/// The frame the build must have ended by: the screens take a few hundred frames, the build thirty.
const BUILD_FRAME_LIMIT: u32 = 3000;
/// The Custom Sandbox panel of the solo screen: its centre (spec/ui: the panels of the new-game screen, measured on the stock client), and the screen's NEXT button.
const CUSTOM_SANDBOX_PANEL: (f32, f32) = (956.0, 540.0);
const NEXT_BUTTON: (f32, f32) = (1228.0, 698.0);
/// The folder of the user's presets in the cache folder.
const PRESET_FOLDER: &str = "Sandbox Presets";

/// Which of the new-game screens are up, as a text of their names.
const WHO_IS_UP: &str = r#"
local main = MainScreen.instance
local t = {}
local function add(name, s) if s and s.getIsVisible and s:getIsVisible() then t[#t + 1] = name end end
add("solo", main.soloScreen) add("sand", main.sandOptions) add("world", WorldSelect and WorldSelect.instance) add("map", MapSpawnSelect and MapSpawnSelect.instance)
add("prof", main.charCreationProfession) add("charmain", main.charCreationMain)
return table.concat(t, ",")
"#;

/// Presses NEXT (or PLAY on the sandbox page) on the screen that is up.
const PRESS_NEXT: &str = r#"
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

struct Flow {
	host: LuaHost,
	step: u32,
	cache: std::path::PathBuf,
}

fn unique() -> u64 {
	use std::sync::atomic::{AtomicU64, Ordering};
	static NEXT: AtomicU64 = AtomicU64::new(0);
	NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Flow {
	fn start() -> Option<Flow> {
		let Ok(install) = oracle_install() else {
			eprintln!("skipped: no install in .local/config.toml");
			return None;
		};
		if !repo_root().join(".local/lua-api/surface.txt").is_file() {
			eprintln!("skipped: no .local/lua-api/surface.txt");
			return None;
		}
		let cache = std::env::temp_dir().join(format!("pz-custom-sandbox-{}-{}", std::process::id(), unique()));
		let _ = std::fs::remove_dir_all(&cache);
		std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
		let mut start = ClientStart::default();
		start.resolution.new_width = SIZE.0;
		start.resolution.new_height = SIZE.1;
		start.cache_dir = Some(cache.clone());
		let host = LuaHost::boot_client(&install, None, &start).expect("the client boots");
		Some(Flow { host, step: 0, cache })
	}

	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.step += 1;
			self.host.run_frame(f64::from(self.step) * FRAME_MS).expect("a frame runs");
		}
	}

	fn lua(&self, chunk: &str) {
		self.host.lua().exec(chunk, "=custom-sandbox").expect("the chunk runs");
	}

	fn text(&self, chunk: &str) -> String {
		let answer = self.host.lua().eval(chunk, "=custom-sandbox").expect("the chunk answers");
		answer.first().and_then(|value| value.as_text()).unwrap_or_default()
	}

	fn number(&self, chunk: &str) -> f64 {
		let answer = self.host.lua().eval(chunk, "=custom-sandbox").expect("the chunk answers");
		answer[0].as_number().expect("a number")
	}

	fn click_at(&mut self, (x, y): (f32, f32)) {
		self.host.with_input(|input| input.move_pointer(x, y));
		self.frames(2);
		self.host.with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.host.with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(3);
	}

	fn up(&self) -> String {
		self.text(WHO_IS_UP)
	}

	/// The Lua errors the log holds.
	fn errors(&self) -> Vec<String> {
		self.host.log_lines().into_iter().filter(|line| line.starts_with("ERROR")).collect()
	}

	/// Chooses the Custom Sandbox panel with a click and presses Play and NEXT on the map screen: the sandbox screen is up.
	fn open_the_sandbox_screen(&mut self) {
		self.frames(30);
		assert_eq!(self.host.screen(), Screen::MainMenu);
		self.lua("ActiveMods.getById('currentGame'):copyFrom(ActiveMods.getById('default')) MainScreen.instance.soloScreen:setVisible(true)");
		self.frames(10);
		self.click_at(CUSTOM_SANDBOX_PANEL);
		self.click_at(NEXT_BUTTON);
		self.frames(30);
		assert_eq!(self.up(), "map");
		self.lua(PRESS_NEXT);
		self.frames(30);
		assert_eq!(self.up(), "sand", "the sandbox page follows the map choice");
	}

	/// Presses the buttons from the sandbox screen to the loading screen and waits for the end of the build.
	fn play_to_the_end_of_the_build(&mut self) {
		for _ in 0..12 {
			self.frames(20);
			self.lua(PRESS_NEXT);
		}
		self.frames(10);
		assert_eq!(self.host.screen(), Screen::GameLoading);
		while !self.host.fired_events().iter().any(|name| name == "OnSave") {
			assert!(self.step < BUILD_FRAME_LIMIT, "the build did not end");
			self.frames(1);
		}
	}
}

impl Drop for Flow {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

#[test]
fn the_sandbox_screen_follows_the_custom_sandbox_choice_and_lists_the_options() {
	let Some(mut flow) = Flow::start() else {
		return;
	};
	flow.open_the_sandbox_screen();
	assert!(flow.errors().is_empty(), "no Lua error: {:?}", flow.errors());
	let controls = flow.number("local n = 0 for _ in pairs(MainScreen.instance.sandOptions.controls) do n = n + 1 end return n");
	assert!(controls >= 250.0, "the screen makes a control for the options it lists: {controls}");
	let presets = flow.text("local o = {} for i, p in ipairs(MainScreen.instance.sandOptions.presetList.options) do o[#o + 1] = p.text end return table.concat(o, '|')");
	let _ = presets;
	let pages = flow.text("local t = {} for i, it in ipairs(MainScreen.instance.sandOptions.listbox.items) do t[#t + 1] = it.text end return table.concat(t, '|')");
	assert_eq!(pages, "Time|Zombie|Loot|World|Nature|Meta|Character|Vehicles|Livestock");
	// the day list follows the month (July has 31 days) and the defaults are the Apocalypse's (the stock's page, measured)
	let values = flow.text(
		"local sc = MainScreen.instance.sandOptions local t = {} for _, name in ipairs({ 'Zombies', 'DayLength', 'StartMonth', 'StartDay', 'StartTime' }) do local c = sc.controls[name] t[#t + 1] = name .. '=' .. c.selected .. '/' .. #c.options end return table.concat(t, ';')",
	);
	assert_eq!(values, "Zombies=4/6;DayLength=4/27;StartMonth=7/12;StartDay=9/31;StartTime=2/9");
}

/// Selects an entry of the saved presets list the way a click on it does.
const SELECT_PRESET: &str = r#"
local sc = MainScreen.instance.sandOptions
local combo = sc.presetList
combo.selected = PZR_PRESET_INDEX
combo.onChange(combo.target, combo, combo.onChangeArgs[1], combo.onChangeArgs[2], combo.onChangeArgs[3], combo.onChangeArgs[4])
"#;

/// How many of the screen's choice controls differ from the options object `options` (a `SandboxOptions` the Lua names): the choice options only.
const CHOICES_THAT_DIFFER: &str = r#"
local sc = MainScreen.instance.sandOptions
local differ = {}
for i = 0, PZR_EXPECTED:getNumOptions() - 1 do
	local option = PZR_EXPECTED:getOptionByIndex(i)
	local control = sc.controls[option:getName()]
	if control and option:getType() == "enum" and control.selected ~= option:getValue() then differ[#differ + 1] = option:getName() .. ":" .. control.selected .. "/" .. option:getValue() end
end
return table.concat(differ, ",")
"#;

#[test]
fn choosing_a_vanilla_preset_on_the_screen_sets_its_values() {
	let Some(mut flow) = Flow::start() else {
		return;
	};
	flow.open_the_sandbox_screen();
	for (index, name) in [(2, "Outbreak"), (3, "Extinction"), (4, "Rising"), (5, "SixMonthsLater"), (1, "Apocalypse")] {
		flow.lua(&format!("PZR_PRESET_INDEX = {index} PZR_EXPECTED = SandboxOptions.new() PZR_EXPECTED:loadGameFile('{name}')"));
		flow.lua(SELECT_PRESET);
		flow.frames(5);
		let differ = flow.text(CHOICES_THAT_DIFFER);
		assert!(differ.is_empty(), "the controls hold the values of {name}: {differ}");
	}
	assert!(flow.errors().is_empty(), "no Lua error: {:?}", flow.errors());
}

#[test]
fn the_choices_of_the_screen_reach_the_options_the_world_is_built_with() {
	let Some(mut flow) = Flow::start() else {
		return;
	};
	flow.open_the_sandbox_screen();
	// Zombies option 2, start month March, start hour 12 AM-ish: chosen on the screen's own controls
	flow.lua(r#"
local sc = MainScreen.instance.sandOptions
local function choose(name, index)
	local c = sc.controls[name]
	c.selected = index
	c.onChange(c.target, c, c.onChangeArgs[1], c.onChangeArgs[2], c.onChangeArgs[3], c.onChangeArgs[4])
end
choose("Zombies", 2)
choose("StartMonth", 3)
choose("StartTime", 3)
"#);
	flow.play_to_the_end_of_the_build();
	assert_eq!(flow.number("return getSandboxOptions():getOptionByName('Zombies'):getValue()"), 2.0);
	assert_eq!(flow.number("return SandboxVars.Zombies"), 2.0);
	let started = flow.host.take_started_world().expect("the world is built");
	assert_eq!(started.clock.date().month, 2, "the clock starts in March");
	assert_eq!(started.clock.hour_of_day(), 12.0, "StartTime 3 is noon");
	assert!(flow.errors().is_empty(), "no Lua error: {:?}", flow.errors());
}

/// The text box the screen opened (the one with an entry and a yes and a no button): the name is typed and yes is pressed.
const ANSWER_THE_TEXT_BOX: &str = r#"
local ui = UIManager.getUI()
for i = ui:size() - 1, 0, -1 do
	local e = ui:get(i):getTable()
	if type(e) == "table" and e.entry and e.yes then
		e.entry:setText(PZR_PRESET_NAME)
		e.yes.onclick(e.yes.target, e.yes)
		return true
	end
end
return false
"#;

/// The confirmation box of a deletion (a yes and a no button, no entry): yes is pressed.
const CONFIRM_THE_DIALOG: &str = r#"
local ui = UIManager.getUI()
for i = ui:size() - 1, 0, -1 do
	local e = ui:get(i):getTable()
	if type(e) == "table" and e.yes and not e.entry then
		e.yes.onclick(e.yes.target, e.yes, e.yes.onclickArgs and e.yes.onclickArgs[1], e.yes.onclickArgs and e.yes.onclickArgs[2])
		return true
	end
end
return false
"#;

#[test]
fn a_preset_saved_on_the_screen_is_the_stocks_file_and_can_be_loaded_and_deleted() {
	let Some(mut flow) = Flow::start() else {
		return;
	};
	flow.open_the_sandbox_screen();
	flow.lua(r#"
local sc = MainScreen.instance.sandOptions
local function choose(name, index)
	local c = sc.controls[name]
	c.selected = index
	c.onChange(c.target, c, c.onChangeArgs[1], c.onChangeArgs[2], c.onChangeArgs[3], c.onChangeArgs[4])
end
choose("Zombies", 2)
choose("DayLength", 7)
PZR_PRESET_NAME = "pzr test preset"
local b = sc.savePresetButton
b.onclick(b.target, b)
"#);
	flow.frames(5);
	assert!(flow.host.lua().eval(ANSWER_THE_TEXT_BOX, "=answer").unwrap()[0].as_bool().unwrap(), "the screen asked for a name");
	flow.frames(5);
	let file = flow.cache.join(PRESET_FOLDER).join("pzr test preset.cfg");
	let text = std::fs::read_to_string(&file).expect("the preset file is written to the stock's folder");
	assert!(text.starts_with("Version=6"), "{}", &text[..40.min(text.len())]);
	assert!(text.contains("\nZombies=2"), "the chosen value is in the file");
	assert!(text.contains("\nDayLength=7"));
	assert!(text.contains("\nZombieLore.Speed="), "an option of a table is written with its full name");
	assert_eq!(flow.text("local t = getSandboxPresets() return t:size() .. ':' .. t:get(0)"), "1:pzr test preset");
	// a vanilla preset and back: choosing the saved one restores its values
	flow.lua("PZR_PRESET_INDEX = 3 PZR_EXPECTED = SandboxOptions.new() PZR_EXPECTED:loadGameFile('Extinction')");
	flow.lua(SELECT_PRESET);
	flow.frames(5);
	flow.lua("PZR_PRESET_INDEX = 6 PZR_EXPECTED = SandboxOptions.new() PZR_EXPECTED:loadPresetFile('pzr test preset')");
	flow.lua(SELECT_PRESET);
	flow.frames(5);
	assert_eq!(flow.text(CHOICES_THAT_DIFFER), "", "the screen holds the values of the saved preset");
	assert_eq!(flow.number("return MainScreen.instance.sandOptions.controls.Zombies.selected"), 2.0);
	// delete it: the Del button and the confirmation
	flow.lua("local sc = MainScreen.instance.sandOptions local b = sc.deletePresetButton b.onclick(b.target, b)");
	flow.frames(5);
	assert!(flow.host.lua().eval(CONFIRM_THE_DIALOG, "=confirm").unwrap()[0].as_bool().unwrap(), "the screen asked to confirm");
	flow.frames(5);
	assert!(!file.exists(), "the preset file is gone");
	assert!(flow.errors().is_empty(), "no Lua error: {:?}", flow.errors());
}

/// Takes the screens from the sandbox page to the main character creation screen.
fn to_the_character_screen(flow: &mut Flow) {
	for _ in 0..8 {
		flow.frames(20);
		flow.lua(PRESS_NEXT);
		if flow.up() == "charmain" {
			break;
		}
	}
	flow.frames(30);
	assert_eq!(flow.up(), "charmain");
}

#[test]
fn a_character_saved_on_the_creation_screen_is_kept_in_the_cache_folder_and_deleted_again() {
	let Some(mut flow) = Flow::start() else {
		return;
	};
	flow.open_the_sandbox_screen();
	to_the_character_screen(&mut flow);
	flow.lua(r#"
local m = MainScreen.instance.charCreationMain
m.forenameEntry:setText("Pzr")
m.surnameEntry:setText("Tester")
PZR_PRESET_NAME = "pzr kept build"
local b = m.saveBuildButton
b.onclick(b.target, b)
"#);
	flow.frames(5);
	assert!(flow.host.lua().eval(ANSWER_THE_TEXT_BOX, "=answer").unwrap()[0].as_bool().unwrap(), "the screen asked for a name");
	flow.frames(5);
	let file = flow.cache.join("Lua").join("saved_outfits.txt");
	let text = std::fs::read_to_string(&file).expect("the saved characters file is in the Lua folder of the cache");
	assert!(text.starts_with("VERSION=1\n"), "the file starts with its version: {text}");
	let line = text.lines().find(|line| line.starts_with("pzr kept build:")).expect("the build is a line named by its name");
	for field in ["gender=", ";name=Pzr|Tester;", ";hair=", ";voiceStyle=", ";voicePitch="] {
		assert!(line.contains(field), "the line holds {field}: {line}");
	}
	let listed = flow.number("return #MainScreen.instance.charCreationMain.savedBuilds.options");
	assert!(listed >= 1.0, "the list of saved builds shows it");
	flow.lua("local m = MainScreen.instance.charCreationMain m.savedBuilds.selected = #m.savedBuilds.options local b = m.deleteBuildButton b.onclick(b.target, b)");
	flow.frames(5);
	let _ = flow.host.lua().eval(CONFIRM_THE_DIALOG, "=confirm");
	flow.frames(5);
	let after = std::fs::read_to_string(&file).unwrap_or_default();
	assert!(!after.contains("pzr kept build"), "the build is deleted: {after}");
	assert!(flow.errors().is_empty(), "no Lua error: {:?}", flow.errors());
}
