//! The client options through `getCore()` over an empty client (interface step U5; spec/ui/options.md O3, O5, O7 to O11, O13; spec/ui/scaling.md S15): every accessor the
//! spec's table names exists, a value out of range is rejected and logged, the file is written only by `saveOptions`, the performance settings go through the file,
//! the option objects list the 136 options, and the small names of the cache folder.

#[allow(dead_code, reason = "the shared fixture also holds the scratch folders other tests use")]
mod support;

use std::collections::BTreeSet;
use std::fs;

use pz_lua_classes::classes::zombie::core::core::build_over;
use pz_lua_classes::support::client::options_state::OptionsState;
use pz_options::ClientOptionsStore;
use support::{fixture, scratch};

/// The accessors of the table that need the world frame's buffers and wait for the game states step.
const WAITING_FOR_THE_WORLD_FRAME: [&str; 1] = ["setScreenSize"];

const OPTIONS_SPEC: &str = include_str!("../../../../../spec/ui/options.md");

/// A fixture whose client holds the options of `file` (a text), written to `path` on a save.
fn fixture_over(
	path: &std::path::Path,
	file: Option<&str>,
) -> support::Fixture {
	let f = fixture();
	let store =
		ClientOptionsStore::from_file_text(Some(path.to_path_buf()), file).expect("a store");
	f.client().options.replace(OptionsState::over(store));
	f.client().apply_options_to_settings();
	f
}

fn log_lines(f: &support::Fixture) -> Vec<String> {
	f.client().console.borrow().clone()
}

#[test]
fn every_accessor_the_spec_table_names_is_a_method_of_core() {
	let f = fixture();
	let class = build_over(f.client());
	let methods: BTreeSet<&str> = class.methods.iter().map(|m| m.name.as_str()).collect();
	let mut missing = Vec::new();
	for line in OPTIONS_SPEC.lines().filter(|line| line.starts_with("| `")) {
		let cells: Vec<&str> = line.split('|').collect();
		let Some(accessors) = cells.get(6) else {
			continue;
		};
		for name in accessors.split('`').skip(1).step_by(2) {
			let is_accessor =
				name.starts_with("get") || name.starts_with("set") || name.starts_with("is");
			if is_accessor
				&& !methods.contains(name)
				&& !WAITING_FOR_THE_WORLD_FRAME.contains(&name)
			{
				missing.push(name.to_owned());
			}
		}
	}
	assert_eq!(missing, Vec::<String>::new(), "accessors of the spec's table that Core lacks");
}

#[test]
fn a_value_out_of_range_is_rejected_and_logged_and_a_value_in_range_changes_the_option() {
	let f = fixture();
	let text = f.text(
		"local c = getCore() local seen = {} \
		 for _, v in ipairs({ 11, -1, 10, 0, 5.9 }) do c:setOptionBloodDecals(v) seen[#seen + 1] = c:getOptionBloodDecals() end \
		 c:setOptionTooltipFont('Huge') seen[#seen + 1] = c:getOptionTooltipFont() \
		 c:setOptionTooltipFont('small') seen[#seen + 1] = c:getOptionTooltipFont() \
		 c:setOptionTooltipFont('Large') seen[#seen + 1] = c:getOptionTooltipFont() \
		 c:setOptionChatFadeTime(10.5) seen[#seen + 1] = c:getOptionChatFadeTime() \
		 c:setOptionUIRenderFPS(9) c:setOptionUIRenderFPS(121) seen[#seen + 1] = c:getOptionUIRenderFPS() \
		 return table.concat(seen, ',')",
	);
	assert_eq!(text, "10,10,10,0,5,Small,Small,Large,0,60");
	let lines = log_lines(&f);
	assert_eq!(
		lines[0],
		"ERROR: IntegerConfigOption.setValue() \"bloodDecals\" 11 is greater than max=10"
	);
	assert!(lines.contains(
		&"ERROR: StringConfigOption.setValueFromObject() \"tooltipFont\" value \"Huge\" is unknown"
			.to_owned()
	));
	assert_eq!(lines.len(), 7, "seven refusals: 2 + 2 + 1 + 2");
}

#[test]
fn the_derived_getters_do_not_answer_the_stored_value() {
	let f = fixture();
	let text = f.text(
		"local c = getCore() local seen = {} \
		 c:setOptionReloadDifficulty(1) seen[#seen + 1] = c:getOptionReloadDifficulty() \
		 c:setOptionProgressBar(false) seen[#seen + 1] = tostring(c:isOptionProgressBar()) \
		 for i = 0, 6 do c:setIsoCursorVisibility(i) seen[#seen + 1] = c:getIsoCursorAlpha() end \
		 for i = 1, 5 do c:setOptionIgnoreProneZombieRange(i) seen[#seen + 1] = c:getIgnoreProneZombieRange() end \
		 for i = 1, 3 do c:setOptionSimpleClothingTextures(i) seen[#seen + 1] = tostring(c:isOptionSimpleClothingTextures(false)) .. '/' .. tostring(c:isOptionSimpleClothingTextures(true)) end \
		 return table.concat(seen, ',')",
	);
	assert_eq!(
		text,
		"2,true,0,0.05000000074505806,0.10000000149011612,0.15000000596046448,0.30000001192092896,0.5,0.75,-1,1.5,2,2.5,3,false/false,false/true,true/true"
	);
}

#[test]
fn the_screen_filter_has_the_opengl_constant_and_the_colours_keep_three_channels() {
	let f = fixture();
	assert_eq!(f.number("return getCore():getScreenFilter()"), 9728.0);
	assert_eq!(
		f.number("getCore():setOptionScreenFilter('linear') return getCore():getScreenFilter()"),
		9729.0
	);
	let text = f.text(
		"local c = getCore() local color = ColorInfo.new(0.5, 0.25, 0.125, 0.5) c:setTargetColor(color) \
		 local back = c:getTargetColor() return back:getR() .. ',' .. back:getG() .. ',' .. back:getB() .. ',' .. back:getA() .. ',' .. tostring(back)",
	);
	assert_eq!(text, "0.5,0.25,0.125,1,Color (0.5,0.25,0.125,1.0)");
}

#[test]
fn a_change_is_kept_in_memory_and_only_save_options_writes_the_file() {
	let folder = scratch("save");
	let path = folder.join("options.ini");
	{
		let f = fixture_over(&path, None);
		f.run("getCore():setOptionBloodDecals(3) getCore():setOptionClock24Hour(false)");
		assert!(!path.exists(), "a setter writes nothing (O5)");
		f.run("getCore():saveOptions()");
		let text = fs::read_to_string(&path).expect("the file");
		assert!(text.starts_with("version=8\n3DGroundItem=true\n"));
		assert!(text.contains("\nbloodDecals=3\n") && text.contains("\nclock24Hour=false\n"));
		assert!(!text.ends_with('\n'), "no line end after the last line (O1)");
		f.run("getCore():setOptionBloodDecals(7)");
	}
	let after_the_run = fs::read_to_string(&path).expect("the file");
	assert!(after_the_run.contains("\nbloodDecals=3\n"), "the end of a run writes nothing (O5)");
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_performance_settings_come_from_the_file_and_go_back_into_it() {
	let folder = scratch("performance");
	let path = folder.join("options.ini");
	let f = fixture_over(
		&path,
		Some(
			"version=8\nviewConeOpacity=1\nfogQuality=2\nlightFPS=30\nfullScreen=false\nwidth=800\nheight=600\n",
		),
	);
	assert_eq!(f.text("local p = getPerformance() return p:getViewConeOpacity() .. ',' .. p:getFogQuality() .. ',' .. p:getLightingFPS() .. ',' .. p:getFramerate()"), "1,2,30,60");
	f.run("getPerformance():setViewConeOpacity(9) getPerformance():setWaterQuality(2) getPerformance():setFramerate(144)");
	f.run("getCore():saveOptions()");
	let text = fs::read_to_string(&path).expect("the file");
	for line in [
		"viewConeOpacity=5",
		"water=2",
		"frameRate=144",
		"fogQuality=2",
		"lightFPS=30",
		"uncappedFPS=false",
		"width=1280",
		"height=720",
	] {
		assert!(text.contains(&format!("\n{line}")), "{line}");
	}
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_three_performance_options_remember_the_values_the_start_read() {
	let folder = scratch("onload");
	let f = fixture_over(
		&folder.join("options.ini"),
		Some("version=8\nperfSkybox=0\nperfPuddles=2\nbPerfReflections=false\n"),
	);
	f.run(
		"getCore():setPerfSkybox(2) getCore():setPerfPuddles(1) getCore():setPerfReflections(true)",
	);
	assert_eq!(
		f.text("local c = getCore() return c:getPerfSkybox() .. c:getPerfSkyboxOnLoad() .. ',' .. c:getPerfPuddles() .. c:getPerfPuddlesOnLoad() .. ',' .. tostring(c:getPerfReflections()) .. tostring(c:getPerfReflectionsOnLoad())"),
		"20,12,truefalse"
	);
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_option_objects_list_the_136_options_in_the_order_of_the_declaration() {
	let f = fixture();
	let text = f.text(
		"local c = getCore() local o = c:getOptionByIndex(0) local last = c:getOptionByIndex(c:getOptionCount() - 1) \
		 o:setValue(1) local bad = tostring(c:getOptionByIndex(c:getOptionCount())) \
		 return c:getOptionCount() .. ',' .. o:getName() .. ',' .. o:getType() .. ',' .. o:getValueAsString() .. ',' .. o:getMin() .. ',' .. o:getMax() .. ',' .. last:getName() .. ',' .. last:getType() .. ',' .. bad \
		 .. ',' .. tostring(o:isValidString('1')) .. tostring(o:isValidString('5'))",
	);
	assert_eq!(text, "136,reticleMode,integer,1,0,1,autozoom,array,nil,truefalse");
}

#[test]
fn the_player_lists_and_the_controller_list_have_slots() {
	let f = fixture();
	assert_eq!(
		f.text("local c = getCore() c:setAutoZoom(2, true) c:setOptionSingleContextMenu(9, true) return tostring(c:getAutoZoom(0)) .. tostring(c:getAutoZoom(2)) .. tostring(c:getAutoZoom(7)) .. tostring(c:getOptionActiveController('x'))"),
		"falsetruefalsefalse"
	);
	f.client().options.borrow_mut().change("controller", "guid-a,guid-b").expect("two controllers");
	assert_eq!(f.text("return tostring(getCore():getOptionActiveController('guid-b')) .. tostring(getCore():getOptionActiveController('guid-c'))"), "truefalse");
}

#[test]
fn the_screen_modes_are_listed_once_and_kept_in_a_file_with_crlf_and_a_trailing_space() {
	let folder = scratch("modes");
	let f = fixture();
	f.client().cache_dir.replace(Some(folder.clone()));
	f.client().display_modes.replace(vec![(640, 480), (1280, 720)]);
	assert_eq!(
		f.text("local m = getCore():getScreenModes() return #m .. ',' .. m[1] .. ',' .. m[2]"),
		"2,640 x 480,1280 x 720"
	);
	let file = fs::read(folder.join("Lua").join("screenresolution.ini")).expect("the file");
	assert_eq!(file, b"640 x 480 \r\n1280 x 720 \r\n");
	f.client().display_modes.replace(vec![(640, 480), (1280, 720), (1920, 1080)]);
	assert_eq!(
		f.number("return #getCore():getScreenModes()"),
		2.0,
		"the list is frozen after the first call while the display still lists its sizes (O11)"
	);
	assert!(f.run("return getCore():supportRes(1920, 1080)")[0].as_bool().expect("a boolean"));
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_kept_list_that_names_a_size_the_display_does_not_list_is_made_again() {
	let folder = scratch("stale-modes");
	let f = fixture();
	f.client().cache_dir.replace(Some(folder.clone()));
	f.client().display_modes.replace(vec![(640, 480), (1280, 720)]);
	assert_eq!(f.number("return #getCore():getScreenModes()"), 2.0);
	f.client().display_modes.replace(vec![(800, 600), (1024, 768), (1280, 720)]);
	assert_eq!(f.number("return #getCore():getScreenModes()"), 3.0, "D941");
	let file = fs::read(folder.join("Lua").join("screenresolution.ini")).expect("the file");
	assert_eq!(file, b"800 x 600 \r\n1024 x 768 \r\n1280 x 720 \r\n");
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn a_change_of_resolution_changes_the_screen_logs_once_fires_the_event_and_saves() {
	let folder = scratch("resolution");
	let path = folder.join("options.ini");
	let f = fixture_over(&path, None);
	f.run(
		"Events = Events or {} RESULT = {} \
		 function triggerEvent(name, a, b, c, d) RESULT[#RESULT + 1] = name .. ':' .. a .. 'x' .. b .. '>' .. c .. 'x' .. d end",
	);
	f.run("getCore():setResolution('1024x768') getCore():setResolution('1024 x 768')");
	assert_eq!(f.text("return table.concat(RESULT, ';') .. '|' .. getCore():getScreenWidth() .. 'x' .. getCore():getScreenHeight()"), "OnResolutionChange:1280x720>1024x768|1024x768");
	assert_eq!(
		log_lines(&f),
		["Screen resolution changed from 1280x720 to 1024x768 fullScreen=false"]
	);
	let file = fs::read_to_string(&path).expect("setResolution saves (O10)");
	assert!(file.contains("\nwidth=1024\n") && file.contains("\nheight=768\n"));
	assert_eq!(f.client().window_request.get(), Some((1024, 768, false)));
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_flags_of_the_system_disabler_start_off_and_hold_what_the_lua_sets() {
	let f = fixture();
	assert_eq!(f.text("return tostring(SystemDisabler.getUncappedFPS()) .. tostring(SystemDisabler.getEnableAdvancedSoundOptions())"), "falsefalse");
	assert_eq!(
		f.text(
			"SystemDisabler.setUncappedFPS(true) return tostring(SystemDisabler.getUncappedFPS())"
		),
		"true"
	);
}

#[test]
fn the_cache_folder_lists_the_presets_the_saves_and_the_mods_and_names_the_settings_folder() {
	let folder = scratch("lists");
	let touch = |name: &str| {
		let path = folder.join(name);
		fs::create_dir_all(path.parent().unwrap()).unwrap();
		fs::write(path, "").unwrap();
	};
	touch("Sandbox Presets/mine.cfg");
	touch("Saves/Sandbox/w1/map.bin");
	touch("mods/amod/common/mod.info");
	let f = fixture();
	f.client().cache_dir.replace(Some(folder.clone()));
	let text = f.text(
		"local presets = getSandboxPresets() local saves = getFullSaveDirectoryTable() local mods = getModDirectoryTable() \
		 return presets:size() .. presets:get(0) .. ',' .. #saves .. ',' .. #mods .. ',' .. getServerSettingsManager():getSettingsFolder() .. ',' .. #getServerList() .. getServerListFile()",
	);
	let root = folder.display();
	assert_eq!(text, format!("1mine,1,1,{root}/Server,0ServerList.txt"));
	assert_eq!(f.text("return getFullSaveDirectoryTable()[1]"), "Sandbox/w1");
	assert!(f.text("return getModDirectoryTable()[1]").ends_with("mods/amod"));
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_lua_log_writes_the_kind_and_the_text() {
	let f = fixture();
	f.run("log('General', 'hello')");
	assert_eq!(log_lines(&f), ["General: hello"]);
}
