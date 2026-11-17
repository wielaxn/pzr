//! The options screens of the shipped Lua, driven with the pointer as a player drives them (harness `ui_options`, spec/ui/options.md O1 to O5, docs/parity/options-audit.md).
//!
//! Every option object of the screens (118) has its control changed with the pointer (a tick box clicked, a choice list opened and a row clicked, a slider clicked), APPLY is
//! pressed, and the options that changed are read back. The checks:
//!
//! - every control changes the file key the stock's control changes (`tools/parity/ui_options/screen_options.tsv`, taken from the stock's run of the same probe);
//! - the options file the screens wrote reads back to the values the client holds;
//! - the lists of choices of every control are the stock's (when the stock's capture is there: `.local/golden/options-screens/choices.json`).
//!
//! The probes are `tests/oracle/ui/probes/C_options_effects.lua` and `C_options_controls.lua`, the runner `tests/oracle/ui/engine_runner.lua`; the same scripts run on the stock client
//! through `tools/oracle/ui_oracle.py`. Skipped with a message when the install or the API list is missing.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua::{MethodDef, Overload, ParamType, Value};
use pz_lua_api::{ClientStart, LuaHost};
use pz_options::ClientOptionsStore;

const FRAME_MS: f64 = 1000.0 / 60.0;
const SETTLE_FRAMES: u32 = 30;
const MAX_FRAMES: u32 = 40_000;
const RUNNER: &str = include_str!("../../../../tests/oracle/ui/engine_runner.lua");
const EFFECTS_PROBE: &str = "C_options_effects.lua";
const CONTROLS_PROBE: &str = "C_options_controls.lua";
const SCREEN_OPTIONS: &str = "tools/parity/ui_options/screen_options.tsv";
const STOCK_CHOICES: &str = ".local/golden/options-screens/choices.json";
/// The window the oracle's runs use.
const WINDOW: (u32, u32) = (1280, 720);

fn scratch(name: &str) -> PathBuf {
	let folder =
		std::env::temp_dir().join(format!("pz-options-screens-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

/// What one visit of the screens gave: the rows of the probe, and the client's options at the end.
struct Visit {
	rows: Vec<serde_json::Value>,
	options: ClientOptionsStore,
	file: PathBuf,
}

/// The injected input: the pointer and the buttons of the host's devices, as a window's events put them there.
fn install_injector(host: &LuaHost) {
	let client = host.client().clone();
	let method = MethodDef::single(
		"PZR_INPUT",
		Overload::new(&[ParamType::Text, ParamType::Text], "void", move |call| {
			let argument = call.text(1).unwrap_or_default();
			let mut devices = client.input.host.borrow_mut();
			match call.text(0).unwrap_or_default() {
				"move" => {
					let at: Vec<f32> = argument.split(',').filter_map(|n| n.parse().ok()).collect();
					if let [x, y] = at[..] {
						devices.move_pointer(
							x.clamp(0.0, WINDOW.0 as f32 - 1.0),
							y.clamp(0.0, WINDOW.1 as f32 - 1.0) - 1.0,
						);
					}
				}
				"mousedown" => devices.press_button(0),
				"mouseup" => devices.release_button(0),
				"wheel" => devices.turn_wheel(argument.parse().unwrap_or(0)),
				_ => {}
			}
			Ok(pz_lua::Return::Void)
		}),
	);
	host.lua()
		.register_global_function(method)
		.expect("the injector is registered");
}

fn hand_over_script(host: &LuaHost, name: &str) {
	let text = std::fs::read_to_string(repo_root().join("tests/oracle/ui/probes").join(name))
		.expect("the probe script");
	let lua = host.lua();
	let list = lua.create_table();
	let entry = lua.create_table();
	entry.set_str("name", &Value::text(name)).expect("a name");
	entry.set_str("text", &Value::text(&text)).expect("a text");
	list.set(&Value::Number(1.0), &Value::Table(entry))
		.expect("a list");
	lua.globals()
		.set_str("PZR_SCRIPTS", &Value::Table(list))
		.expect("the scripts");
}

/// Boots the client over a scratch options file and runs one probe on the screens.
fn visit(probe: &str, folder: &Path) -> Option<Visit> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let file = folder.join("options.ini");
	std::fs::write(&file, "version=8\nsoundVolume=0\nmusicVolume=0\nambientVolume=0\nvehicleEngineVolume=0\njumpScareVolume=0\nfullScreen=false\ntermsOfServiceVersion=1\nshowSurvivalGuide=false\n")
		.expect("the profile");
	let text = std::fs::read_to_string(&file).ok();
	let store = ClientOptionsStore::from_file_text(Some(file.clone()), text.as_deref())
		.expect("the profile reads");
	let mut start = ClientStart::default().with_options(store);
	start.cache_dir = Some(folder.to_path_buf());
	let host = LuaHost::boot_client(&install, None, &start).expect("the client boots");
	let mut frame = 0u32;
	for _ in 0..SETTLE_FRAMES {
		frame += 1;
		host.run_menu_frame(f64::from(frame) * FRAME_MS)
			.expect("a frame runs");
	}
	install_injector(&host);
	hand_over_script(&host, probe);
	host.lua()
		.exec(RUNNER, "=ui-options-runner")
		.expect("the runner loads");
	let done = |host: &LuaHost| {
		host.lua()
			.globals()
			.get_str("PZR_DONE")
			.ok()
			.and_then(|v| v.as_bool())
			.unwrap_or(false)
	};
	while !done(&host) && frame < MAX_FRAMES {
		frame += 1;
		host.run_menu_frame(f64::from(frame) * FRAME_MS)
			.expect("a frame runs");
	}
	assert!(done(&host), "the probe did not end in {MAX_FRAMES} frames");
	let rows = host
		.lua()
		.eval("return PZR_OUTPUT()", "=rows")
		.expect("the rows");
	let rows = rows.first().and_then(Value::as_text).unwrap_or_default();
	let rows = rows
		.lines()
		.filter_map(|line| serde_json::from_str(line).ok())
		.collect();
	let options = host.client().options.borrow().store().clone();
	Some(Visit {
		rows,
		options,
		file,
	})
}

/// The rows a probe wrote under one tag, their data.
fn rows_tagged<'a>(rows: &'a [serde_json::Value], tag: &str) -> Vec<&'a serde_json::Value> {
	rows.iter()
		.filter(|row| row["tag"] == tag)
		.map(|row| &row["d"])
		.collect()
}

/// The expected file keys of each option object of the screens: the stock's control changes these (name, keys separated by commas).
fn expected_keys() -> BTreeMap<String, Vec<String>> {
	let text = std::fs::read_to_string(repo_root().join(SCREEN_OPTIONS))
		.expect("the table of the screens' options");
	text.lines()
		.filter(|line| !line.starts_with('#') && !line.trim().is_empty())
		.filter_map(|line| {
			let mut parts = line.split('\t');
			let name = parts.next()?.to_owned();
			let keys = parts
				.next()?
				.split(',')
				.filter(|key| !key.is_empty())
				.map(str::to_owned)
				.collect();
			Some((name, keys))
		})
		.collect()
}

/// The keys of the options that changed in a row: `name: old -> new` of the probe's `changed`, without the live settings it adds.
fn changed_keys(row: &serde_json::Value) -> Vec<String> {
	let mut keys: Vec<String> = row["changed"]
		.as_array()
		.map(|list| {
			list.iter()
				.filter_map(|item| item.as_str())
				.filter(|item| !item.starts_with('#'))
				.filter_map(|item| item.split(':').next())
				.map(str::to_owned)
				.collect()
		})
		.unwrap_or_default();
	keys.sort();
	keys
}

#[test]
fn every_control_of_the_screens_changes_the_options_the_stock_control_changes() {
	let folder = scratch("effects");
	let Some(visit) = visit(EFFECTS_PROBE, &folder) else {
		return;
	};
	let expected = expected_keys();
	let rows = rows_tagged(&visit.rows, "opt");
	let errors: Vec<&serde_json::Value> = visit
		.rows
		.iter()
		.filter(|row| row["kind"] == "error")
		.collect();
	assert!(errors.is_empty(), "the probe failed: {errors:?}");
	assert_eq!(
		rows.len(),
		118,
		"the screens have 118 option objects ({} rows in all)",
		visit.rows.len()
	);
	let mut wrong = Vec::new();
	for row in &rows {
		let name = row["name"].as_str().unwrap_or_default();
		if row.get("skipped").is_some() {
			continue;
		}
		// the first apply of a profile with no zoom list writes the default list
		let mut want = expected
			.get(name)
			.cloned()
			.unwrap_or_else(|| panic!("the table has no row for {name}"));
		want.sort();
		let mut have = changed_keys(row);
		have.retain(|key| !(name == "framerate" && key == "zoomLevels2x"));
		want.retain(|key| !(name == "framerate" && key == "zoomLevels2x"));
		if have != want {
			wrong.push(format!(
				"{name}: changed {:?}, the stock changes {want:?}",
				changed_keys(row)
			));
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
	let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_file_the_screens_wrote_reads_back_to_the_values_the_client_holds() {
	let folder = scratch("roundtrip");
	let Some(visit) = visit(EFFECTS_PROBE, &folder) else {
		return;
	};
	let text = std::fs::read_to_string(&visit.file).expect("APPLY wrote the file");
	let read = ClientOptionsStore::from_file_text(None, Some(&text)).expect("the file reads");
	let mut different = Vec::new();
	for def in visit.options.options().defs() {
		if matches!(def.name.as_str(), "width" | "height" | "controller") {
			continue;
		}
		let (held, written) = (visit.options.value(&def.name), read.value(&def.name));
		if held != written {
			different.push(format!("{}: held {held:?}, the file {written:?}", def.name));
		}
	}
	assert!(different.is_empty(), "{}", different.join("\n"));
	let _ = std::fs::remove_dir_all(&folder);
}

/// The choices of a control as the dump of the controls writes them: label, kind, the texts of the list.
fn choices_of(rows: &[serde_json::Value]) -> BTreeMap<String, Vec<String>> {
	let mut lists = BTreeMap::new();
	for tab in 1..=7 {
		for chunk in rows_tagged(rows, &format!("opt_tab{tab}")) {
			let Some(elements) = chunk.as_array() else {
				continue;
			};
			for element in elements {
				let options = &element["lists"]["options"];
				if let (Some(name), Some(map)) = (element["label"].as_str(), options.as_object())
					&& element["fields"]["isCombobox"].as_bool() == Some(true)
				{
					let mut entries: Vec<(usize, String)> = map
						.iter()
						.filter_map(|(key, value)| {
							let text = value.as_str().or_else(|| value["text"].as_str())?;
							Some((key.parse().ok()?, text.to_owned()))
						})
						.collect();
					entries.sort();
					lists.insert(
						name.to_owned(),
						entries.into_iter().map(|(_, text)| text).collect(),
					);
				}
			}
		}
	}
	lists
}

#[test]
fn the_choice_lists_of_the_screens_are_the_stocks_in_the_stocks_order() {
	let capture = repo_root().join(STOCK_CHOICES);
	let Ok(stock) = std::fs::read_to_string(&capture) else {
		eprintln!(
			"skipped: no stock capture at {STOCK_CHOICES} (tools/parity/ui_options/make_screen_options.py writes it)"
		);
		return;
	};
	let stock: BTreeMap<String, Vec<String>> =
		serde_json::from_str(&stock).expect("the capture is JSON");
	let folder = scratch("choices");
	let Some(visit) = visit(CONTROLS_PROBE, &folder) else {
		return;
	};
	let ours = choices_of(&visit.rows);
	let mut different = Vec::new();
	for (label, list) in &stock {
		match ours.get(label) {
			Some(have) if have == list => {}
			Some(have) => different.push(format!("{label}: ours {have:?}, the stock {list:?}")),
			None => different.push(format!(
				"{label}: the stock lists choices, ours has no such control"
			)),
		}
	}
	assert!(different.is_empty(), "{}", different.join("\n"));
	assert!(
		stock.len() > 40,
		"the stock's capture holds {} lists",
		stock.len()
	);
	let _ = std::fs::remove_dir_all(&folder);
}
