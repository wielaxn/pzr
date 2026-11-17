//! The Skills and Info tabs of the character window in the played game (task SKILLS-TAB): the perk list, the character's levels, experience and boosts, and the
//! tabs' own elements, for descriptions chosen on the creation screens, against the rows the stock client wrote for the same description.
//!
//! The Lua that plays the creation screens and reads the rows is `tests/oracle/ui/skills_tab/skills_body.lua`, the same text the stock client runs through the probe mod
//! (`tools/oracle/ui_oracle.py --script tests/oracle/ui/skills_tab/skills_a.lua`). The stock's rows are read from `.local/golden/skills_tab/<description>.jsonl` (copy the
//! `mod_output.jsonl` of a stock run there); a test without its golden is skipped. `PZR_SKILLS_OUT` names a file the rows are written to, one line each.

use std::collections::BTreeMap;
use std::time::Duration;

use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua::Value;
use pz_lua_api::Screen;
use pz_render_ui::UiFrame;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until the click that ends it is taken: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
/// The most frames a description is given to reach the end of the script.
const FRAME_LIMIT: u32 = 12_000;
const LEFT_BUTTON: usize = 0;
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// Rows whose values are the character's own random draws, not the description's: not compared.
const RANDOM_ROWS: [&str; 3] = ["start", "build_done", "end"];
/// Fields of a row that differ between two characters of one description (name, carried weight): not compared.
const RANDOM_FIELDS: [&str; 3] = ["name", "max_weight", "total_xp"];
/// Two numbers written as text agree when they differ by less than this share of the larger.
const NUMBER_TOLERANCE: f64 = 1e-3;

const SETUP: &str = r#"
PZR_ROWS, PZR_DONE, PZR_ERROR = {}, false, nil
local body = loadstring(PZR_BODY, "skills_body")()
local started = false
Events.OnGameStart.Add(function() started = true end)
local P = {}
function P.emit(tag, row) PZR_ROWS[#PZR_ROWS + 1] = { tag = tag, d = row } end
function P.wait(count) for _ = 1, count or 1 do coroutine.yield() end end
function P.shot(name) end
function P.in_game() return started end
function P.done() PZR_DONE = true end
local thread = coroutine.create(function() body(P, PZR_DESCRIPTION) end)
function PZR_RESUME()
	if coroutine.status(thread) == "dead" then return end
	local ok, err = coroutine.resume(thread)
	if not ok then PZR_ERROR = tostring(err) PZR_DONE = true end
end
"#;

const ENCODE: &str = r#"
local function encode(v)
	local t = type(v)
	if t == "nil" then return "null" end
	if t == "boolean" or t == "number" then return tostring(v) end
	if t == "string" then return '"' .. string.gsub(v, '[%c"\\]', function(c) return string.format("\\u%04x", string.byte(c)) end) .. '"' end
	if t == "table" then
		local parts, array, empty = {}, #v > 0, true
		for _ in pairs(v) do empty = false break end
		if array or empty then for i = 1, #v do parts[#parts + 1] = encode(v[i]) end return "[" .. table.concat(parts, ",") .. "]" end
		for k, x in pairs(v) do parts[#parts + 1] = encode(tostring(k)) .. ":" .. encode(x) end
		return "{" .. table.concat(parts, ",") .. "}"
	end
	return '"' .. tostring(v) .. '"'
end
local lines = {}
for _, row in ipairs(PZR_ROWS) do lines[#lines + 1] = '{"kind":"probe","tag":' .. encode(row.tag) .. ',"d":' .. encode(row.d) .. "}" end
return table.concat(lines, "\n")
"#;

struct Game {
	menu: LuaMenu,
	step: u32,
	last: UiFrame,
	cache: std::path::PathBuf,
}

impl Game {
	fn frame(&mut self) {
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

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=skills-tab")
			.expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	fn click_to_start(&mut self) {
		self.menu.host().with_input(|input| input.move_pointer(640.0, 360.0));
		self.frame();
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frame();
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	}

	/// Runs the script of the oracle, with the click that ends the loading screen, until it says it is done. The rows it wrote, one JSON line each.
	fn run_description(
		&mut self,
		description: &str,
	) -> String {
		let body =
			std::fs::read_to_string(repo_root().join("tests/oracle/ui/skills_tab/skills_body.lua"))
				.expect("the script");
		let lua = self.menu.host().lua();
		lua.globals().set_str("PZR_BODY", &Value::text(&body)).expect("the script is given");
		lua.exec(&format!("PZR_DESCRIPTION = {description}"), "=skills-tab")
			.expect("the description");
		lua.exec(SETUP, "=skills-tab-setup").expect("the setup");
		let mut loading = 0;
		for _ in 0..FRAME_LIMIT {
			self.frame();
			self.menu
				.host()
				.lua()
				.exec("PZR_RESUME()", "=skills-tab-resume")
				.expect("the script resumes");
			if self.menu.host().screen() == Screen::GameLoading {
				loading += 1;
				if loading >= LOADING_FRAMES && loading % 120 == 0 {
					self.click_to_start();
				}
			}
			if self.text("PZR_DONE") == "true" {
				break;
			}
		}
		assert_eq!(self.text("tostring(PZR_ERROR)"), "nil", "the script raised an error");
		assert_eq!(self.text("PZR_DONE"), "true", "the script did not reach its end");
		let values = self
			.menu
			.host()
			.lua()
			.eval(ENCODE, "=skills-tab-encode")
			.expect("the rows are written");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn booted() -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-skills-tab-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	Some(Game {
		menu,
		step: 0,
		last: UiFrame::default(),
		cache,
	})
}

type Rows = Vec<(String, serde_json::Value)>;

fn rows_of(lines: &str) -> Rows {
	lines
		.lines()
		.filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
		.filter(|row| row["kind"] == "probe")
		.map(|row| (row["tag"].as_str().unwrap_or_default().to_owned(), row["d"].clone()))
		.collect()
}

fn same_value(
	stock: &serde_json::Value,
	ours: &serde_json::Value,
) -> bool {
	if stock == ours {
		return true;
	}
	let (Some(a), Some(b)) = (
		stock.as_str().and_then(|t| t.parse::<f64>().ok()),
		ours.as_str().and_then(|t| t.parse::<f64>().ok()),
	) else {
		return false;
	};
	(a - b).abs() <= NUMBER_TOLERANCE * a.abs().max(1.0)
}

fn row_differences(
	stock: &serde_json::Value,
	ours: &serde_json::Value,
) -> Vec<String> {
	let (Some(stock), Some(ours)) = (stock.as_object(), ours.as_object()) else {
		return if stock == ours {
			vec![]
		} else {
			vec![format!("stock {stock} ours {ours}")]
		};
	};
	let mut keys: Vec<&String> = stock.keys().chain(ours.keys()).collect();
	keys.sort();
	keys.dedup();
	keys.into_iter()
		.filter(|key| !RANDOM_FIELDS.contains(&key.as_str()))
		// a field the stock's run did not yet write (its rows are older than the script's last change) has nothing to be compared with
		.filter(|key| stock.contains_key(*key))
		.filter(|key| {
			!same_value(
				stock.get(*key).unwrap_or(&serde_json::Value::Null),
				ours.get(*key).unwrap_or(&serde_json::Value::Null),
			)
		})
		.map(|key| {
			format!(
				"{key}: stock {} ours {}",
				stock.get(key).unwrap_or(&serde_json::Value::Null),
				ours.get(key).unwrap_or(&serde_json::Value::Null)
			)
		})
		.collect()
}

fn by_tag(rows: &Rows) -> BTreeMap<&str, Vec<&serde_json::Value>> {
	let mut grouped: BTreeMap<&str, Vec<&serde_json::Value>> = BTreeMap::new();
	for (tag, row) in rows {
		grouped.entry(tag.as_str()).or_default().push(row);
	}
	grouped
}

/// The width of the Info tab's window and what is placed from its right edge (the profession icon) change from run to run in both games with something that is
/// not pinned (343 to 376 in six stock runs with the same description), so they are not compared (QUESTIONS `ui.skills.info.width.001`).
fn follows_the_window_width(
	tag: &str,
	at: usize,
	text: &str,
) -> bool {
	let width_of_window = tag.ends_with("_info_window") && text.starts_with("w:");
	let width_of_page = tag.ends_with("_info_element") && at == 0 && text.starts_with("w:");
	let profession_icon = tag.ends_with("_info_element") && at == 1 && text.starts_with("x:");
	width_of_window || width_of_page || profession_icon
}

/// What differs between the stock's rows and ours, the first few of each tag.
fn differences(
	stock: &Rows,
	ours: &Rows,
) -> Vec<String> {
	let (stock, ours) = (by_tag(stock), by_tag(ours));
	let mut found = Vec::new();
	for (tag, stock_rows) in &stock {
		if RANDOM_ROWS.iter().any(|name| tag.ends_with(name)) || tag.starts_with("choose_") {
			continue;
		}
		let empty = Vec::new();
		let our_rows = ours.get(tag).unwrap_or(&empty);
		if stock_rows.len() != our_rows.len() {
			found.push(format!(
				"{tag}: stock has {} rows, ours {}",
				stock_rows.len(),
				our_rows.len()
			));
		}
		for (at, (a, b)) in stock_rows.iter().zip(our_rows).enumerate() {
			for text in row_differences(a, b) {
				if !follows_the_window_width(tag, at, &text) {
					found.push(format!("{tag}[{at}] {text}"));
				}
			}
		}
	}
	found
}

fn golden(name: &str) -> Option<Rows> {
	let path = repo_root().join(format!(".local/golden/skills_tab/{name}.jsonl"));
	let Ok(text) = std::fs::read_to_string(&path) else {
		eprintln!("skipped: no stock rows at {}", path.display());
		return None;
	};
	Some(rows_of(&text))
}

/// Plays one description and compares its rows with the stock's.
fn check(
	name: &str,
	description: &str,
) {
	let Some(stock) = golden(name) else {
		return;
	};
	let Some(mut game) = booted() else {
		return;
	};
	let lines = game.run_description(description);
	if let Ok(file) = std::env::var("PZR_SKILLS_LUA") {
		let chunk = std::fs::read_to_string(file).expect("the scratch file");
		for value in game
			.menu
			.host()
			.lua()
			.eval(&chunk, "=skills-tab-scratch")
			.expect("the scratch chunk runs")
		{
			eprintln!("SCRATCH {:?}", value.as_text());
		}
	}
	if let Ok(file) = std::env::var("PZR_SKILLS_OUT") {
		std::fs::write(file, &lines).expect("the rows are written");
	}
	let ours = rows_of(&lines);
	let found = differences(&stock, &ours);
	for line in found.iter().take(40) {
		eprintln!("DIFF {line}");
	}
	assert!(
		found.is_empty(),
		"{} rows differ from the stock's (the first are printed above)",
		found.len()
	);
}

#[test]
fn profession_start() {
	check(
		"carpenter",
		r#"{ name = "carpenter", profession = "Carpenter", later = { { "Woodwork", 700 }, { "Cooking", 100 }, { "Aiming", 80 } } }"#,
	);
}

#[test]
fn trait_boosts() {
	check("traits", r#"{ name = "traits", traits = { "Gardener", "Mason", "Dextrous" } }"#);
}
