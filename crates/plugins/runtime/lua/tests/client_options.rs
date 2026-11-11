//! The options through the real install's Lua, headless (interface step U5; harness `ui_options` runs the oracle's probes and the visit of the options screen, these are the
//! checks in small): the option objects of the sandbox and server options with their translated names and tooltips, the preset files, the record devices, the file of the key
//! bindings, the options file read at the start and written by the screen. Needs the install named in `.local/config.toml` and the API list; without them the test says so
//! and passes.

use std::fs;
use std::path::PathBuf;

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_options::ClientOptionsStore;
use pz_probe_kit::config::{oracle_install, repo_root};

const FRAME_MS: f64 = 1000.0 / 60.0;
const SETTLE_FRAMES: u32 = 30;

fn scratch(name: &str) -> PathBuf {
	let folder =
		std::env::temp_dir().join(format!("pz-lua-api-options-{name}-{}", std::process::id()));
	let _ = fs::remove_dir_all(&folder);
	fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

fn boot(start: &ClientStart) -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST}");
		return None;
	}
	let host = LuaHost::boot_client(&install, None, start).expect("the client boots");
	for frame in 1..=SETTLE_FRAMES {
		host.run_menu_frame(f64::from(frame) * FRAME_MS).expect("a frame runs");
	}
	Some(host)
}

fn text(
	host: &LuaHost,
	chunk: &str,
) -> String {
	let values = host.lua().eval(chunk, "=test").unwrap_or_else(|e| panic!("{e}"));
	values.first().and_then(|v| v.as_text()).unwrap_or_default()
}

#[test]
fn a_sandbox_option_has_a_translated_name_a_tooltip_and_the_text_of_its_values() {
	let Some(host) = boot(&ClientStart::default()) else {
		return;
	};
	let option = "local o = getSandboxOptions():getOptionByName('Zombies') ";
	assert_eq!(text(&host, &format!("{option} return o:getTranslatedName()")), "Zombie Count");
	assert_eq!(
		text(&host, &format!("{option} return o:getTooltip()")),
		"Changing this also sets the \"Population Multiplier\" in Advanced Zombie Options.\nDefault = Normal"
	);
	assert_eq!(
		text(&host, &format!("{option} return o:getValueTranslationByIndex(2)")),
		"Very High"
	);
	assert_eq!(text(&host, &format!("{option} return tostring(o:isCustom())")), "false");
	let number = "local o = getSandboxOptions():getOptionByName('WaterShutModifier') ";
	assert!(
		text(&host, &format!("{number} return o:getTooltip()"))
			.ends_with("\nMin: -1 Max: 2147483647 Default: 14")
	);
	let decimal = "local o = getSandboxOptions():getOptionByName('FoodLootNew') ";
	assert!(
		text(&host, &format!("{decimal} return o:getTooltip()"))
			.ends_with("\nMin: 0.00 Max: 4.00 Default: 0.80")
	);
	let flag = "local o = getSandboxOptions():getOptionByName('ZombieVoronoiNoise') ";
	assert_eq!(
		text(&host, &format!("{flag} return o:getTooltip()")),
		"Controls whether some randomization is applied to zombie distribution."
	);
}

#[test]
fn a_server_option_names_its_tooltip_from_the_interface_texts() {
	let Some(host) = boot(&ClientStart::default()) else {
		return;
	};
	assert_eq!(
		text(&host, "return getServerOptions():getOptionByName('PVP'):getTooltip()"),
		"Players can hurt and kill other players"
	);
}

#[test]
fn a_preset_file_gives_its_values_and_a_missing_one_changes_nothing() {
	let Some(host) = boot(&ClientStart::default()) else {
		return;
	};
	let zombies = "return getSandboxOptions():getOptionByName('Zombies'):getValue()";
	assert_eq!(text(&host, &format!("{zombies} .. ''")), "4");
	assert_eq!(
		text(&host, "return tostring(getSandboxOptions():loadGameFile('Extinction'))"),
		"true"
	);
	assert_eq!(text(&host, &format!("{zombies} .. ''")), "3");
	assert_eq!(
		text(&host, "return tostring(getSandboxOptions():loadGameFile('NoSuchPreset'))"),
		"true"
	);
	assert_eq!(text(&host, &format!("{zombies} .. ''")), "3");
	assert_eq!(
		text(
			&host,
			"getSandboxOptions():resetToDefault() return tostring(getSandboxOptions():getAllClothesUnlocked())"
		),
		"false"
	);
	assert_eq!(text(&host, &format!("{zombies} .. ''")), "4");
}

#[test]
fn the_voice_table_lists_no_record_device_and_the_log_function_writes() {
	let Some(host) = boot(&ClientStart::default()) else {
		return;
	};
	assert_eq!(text(&host, "return #VoiceManager.RecordDevices() .. ''"), "0");
	text(&host, "log(DebugType.General, 'from the lua') return ''");
	assert!(host.log_lines().contains(&"General: from the lua".to_owned()));
}

#[test]
fn the_options_file_is_read_at_the_start_and_the_screens_save_writes_it_in_the_stocks_format() {
	let folder = scratch("file");
	let path = folder.join("options.ini");
	fs::write(&path, "version=8\nsoundVolume=3\nvsync=1\ntooltipFont=Large\nlanguage=EN\n")
		.expect("a file");
	let store = ClientOptionsStore::from_file_text(
		Some(path.clone()),
		Some(&fs::read_to_string(&path).expect("read")),
	)
	.expect("a store");
	let mut start = ClientStart::default().with_options(store);
	start.cache_dir = Some(folder.clone());
	let Some(host) = boot(&start) else {
		return;
	};
	assert_eq!(
		text(
			&host,
			"local c = getCore() return c:getOptionSoundVolume() .. tostring(c:getOptionVSync()) .. c:getOptionTooltipFont() .. tostring(c:isDefaultOptions())"
		),
		"3trueLargefalse"
	);
	text(&host, "getCore():setOptionSoundVolume(7) getCore():saveOptions() return ''");
	let written = fs::read_to_string(&path).expect("the file");
	assert!(written.starts_with("version=8\n3DGroundItem=true\n"));
	assert!(
		written.contains("\nsoundVolume=7\n")
			&& written.contains("\nvsync=true\n")
			&& written.contains("\ntooltipFont=Large\n")
	);
	drop(host);
	assert_eq!(
		fs::read_to_string(&path).expect("the file"),
		written,
		"nothing is written when the client ends"
	);
	fs::remove_dir_all(&folder).ok();
}

#[test]
fn the_key_bindings_screen_reads_the_key_file_of_the_cache() {
	let keys = repo_root().join(".local/ui");
	let stock = fs::read_dir(&keys).ok().and_then(|runs| {
		let mut found: Vec<PathBuf> = runs
			.flatten()
			.map(|run| run.path().join("client_Lua").join("keysB42.ini"))
			.filter(|file| file.is_file())
			.collect();
		found.sort();
		found.pop()
	});
	let Some(stock) = stock else {
		eprintln!("skipped: no key file of a stock run under .local/ui");
		return;
	};
	let folder = scratch("keys");
	fs::create_dir_all(folder.join("Lua")).expect("the Lua folder");
	fs::copy(&stock, folder.join("Lua").join("keysB42.ini")).expect("the stock's file");
	let start = ClientStart {
		cache_dir: Some(folder.clone()),
		..ClientStart::default()
	};
	let Some(host) = boot(&start) else {
		return;
	};
	// the stock's key list gives the bindings the Lua put in the engine's table
	assert_eq!(
		text(
			&host,
			"return getCore():getKey('Forward') .. ',' .. getCore():getKey('Left') .. ',' .. getCore():getAltKey('Forward')"
		),
		"17,30,0"
	);
	fs::remove_dir_all(&folder).ok();
}
