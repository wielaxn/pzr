//! The windows of the played game (task WINDOW-SWEEP): the Health tab opened with the HUD's health button and the Fitness window opened from it, both with the mouse as
//! the player does it; one element whose callbacks fail among elements that work; and the element tree of the Fitness window against the stock's.
//!
//! The Lua that plays the creation screens and opens the windows is `tests/oracle/ui/windows/windows_body.lua`, the same text the stock client runs through the probe mod
//! (`tools/oracle/ui_oracle.py --script tests/oracle/ui/windows/windows_a.lua`). The stock's rows are read from `.local/golden/windows/mod_output.jsonl` (copy the
//! `mod_output.jsonl` of a stock run there); a comparison without its golden is skipped. Pictures are compared by `tools/parity/client_window/windows_compare.py`.

use std::collections::BTreeMap;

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
const FRAME_LIMIT: u32 = 14_000;
const LEFT_BUTTON: usize = 0;
const ONE_UPDATE: std::time::Duration = std::time::Duration::from_nanos(16_666_667);
const NUMBER_TOLERANCE: f64 = 0.01;
/// The fields of an element row that say where it is and how big, and the text it shows.
const TREE_FIELDS: [&str; 10] = ["class", "x", "y", "w", "h", "ax", "ay", "visible", "anchors", "title"];

/// The classes the Health tab and the Fitness window read the character's body from.
const HEALTH_CLASSES: [&str; 6] = ["Fitness.", "BodyDamage.", "BodyPart.", "BodyPartType.", "Thermoregulator.", "Nutrition."];

const SETUP: &str = r#"
PZR_ROWS, PZR_DONE, PZR_ERROR, PZR_REQUESTS = {}, false, nil, {}
local body = loadstring(PZR_BODY, "windows_body")()
local started = false
Events.OnGameStart.Add(function() started = true end)
local P = {}
function P.emit(tag, row) PZR_ROWS[#PZR_ROWS + 1] = { tag = tag, d = row } if tag == "start" then PZR_STARTED = true end end
function P.wait(count) for _ = 1, count or 1 do coroutine.yield() end end
function P.shot(name) end
function P.in_game() return started end
function P.done() PZR_DONE = true end
local function ask(act, x, y) PZR_REQUESTS[#PZR_REQUESTS + 1] = act .. "," .. (x or 0) .. "," .. (y or 0) coroutine.yield() end
function P.mouse(x, y) ask("move", math.floor(x), math.floor(y)) end
function P.mousedown(button) ask("down") end
function P.mouseup(button) ask("up") end
function P.click(button) ask("down") P.wait(3) ask("up") end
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
		local parts, array = {}, #v > 0
		if array then for i = 1, #v do parts[#parts + 1] = encode(v[i]) end return "[" .. table.concat(parts, ",") .. "]" end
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
	/// The calls of names the engine does not have yet, when the script said the world was ready.
	missing_at_start: Option<std::collections::BTreeMap<String, usize>>,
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
			.eval(&format!("return tostring({expression})"), "=window-sweep")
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

	/// Does the mouse requests the script made in its last step ("move,x,y", "down", "up") and clears them.
	fn press_requested_input(&mut self) {
		let asked = self.text("table.concat(PZR_REQUESTS, ';')");
		if asked.is_empty() {
			return;
		}
		self.menu.host().lua().exec("PZR_REQUESTS = {}", "=window-sweep").expect("the requests are cleared");
		for request in asked.split(';') {
			let mut parts = request.split(',');
			match parts.next() {
				Some("move") => {
					let x: f32 = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
					let y: f32 = parts.next().and_then(|n| n.parse().ok()).unwrap_or(0.0);
					self.menu.host().with_input(|input| input.move_pointer(x, y));
				}
				Some("down") => self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON)),
				Some("up") => self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON)),
				_ => {}
			}
		}
	}

	/// Runs the script of the oracle for the entries named, with the click that ends the loading screen, until it says it is done. The rows it wrote, one JSON line each.
	fn run_entries(
		&mut self,
		entries: &[&str],
	) -> String {
		let body =
			std::fs::read_to_string(repo_root().join("tests/oracle/ui/windows/windows_body.lua"))
				.expect("the script");
		let only: Vec<String> = entries.iter().map(|name| format!("[\"{name}\"] = true")).collect();
		let description = format!(
			"{{ name = \"carpenter\", profession = \"Carpenter\", only = {{ {} }} }}",
			only.join(", ")
		);
		let lua = self.menu.host().lua();
		lua.globals().set_str("PZR_BODY", &Value::text(&body)).expect("the script is given");
		lua.exec(&format!("PZR_DESCRIPTION = {description}"), "=window-sweep").expect("the description");
		lua.exec(SETUP, "=window-sweep-setup").expect("the setup");
		let mut loading = 0;
		for _ in 0..FRAME_LIMIT {
			self.frame();
			self.menu.host().lua().exec("PZR_RESUME()", "=window-sweep-resume").expect("the script resumes");
			self.press_requested_input();
			if self.missing_at_start.is_none() && self.text("PZR_STARTED") == "true" {
				self.missing_at_start = Some(self.menu.host().client().not_yet.calls());
			}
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
		let values = self.menu.host().lua().eval(ENCODE, "=window-sweep-encode").expect("the rows are written");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn booted(name: &str) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-window-sweep-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	Some(Game {
		menu,
		missing_at_start: None,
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

fn rows_tagged<'a>(
	rows: &'a Rows,
	tag: &str,
) -> Vec<&'a serde_json::Value> {
	rows.iter().filter(|(name, _)| name == tag).map(|(_, row)| row).collect()
}

fn field(
	row: &serde_json::Value,
	name: &str,
) -> String {
	match &row[name] {
		serde_json::Value::String(text) => text.clone(),
		serde_json::Value::Null => String::new(),
		other => other.to_string(),
	}
}

fn same_text(
	stock: &str,
	ours: &str,
) -> bool {
	match (stock.parse::<f64>(), ours.parse::<f64>()) {
		(Ok(a), Ok(b)) => (a - b).abs() <= NUMBER_TOLERANCE * a.abs().max(1.0),
		_ => stock == ours,
	}
}

/// The element rows of window `name` that differ from the stock's, as text.
fn tree_differences(
	stock: &Rows,
	ours: &Rows,
	name: &str,
) -> Vec<String> {
	let tag = format!("{name}_element");
	let (stock_rows, our_rows) = (rows_tagged(stock, &tag), rows_tagged(ours, &tag));
	let by_path: BTreeMap<String, &serde_json::Value> =
		our_rows.iter().map(|row| (field(row, "path"), *row)).collect();
	let mut found = Vec::new();
	if stock_rows.len() != our_rows.len() {
		found.push(format!("{tag}: stock has {} elements, ours {}", stock_rows.len(), our_rows.len()));
	}
	for row in &stock_rows {
		let path = field(row, "path");
		let Some(other) = by_path.get(&path) else {
			found.push(format!("{tag} {path}: missing in ours"));
			continue;
		};
		for key in TREE_FIELDS {
			let (a, b) = (field(row, key), field(other, key));
			if !same_text(&a, &b) {
				found.push(format!("{tag} {path} {} {key}: stock {a:?} ours {b:?}", field(row, "class")));
			}
		}
	}
	found
}

fn golden() -> Option<Rows> {
	let path = repo_root().join(".local/golden/windows/mod_output.jsonl");
	let Ok(text) = std::fs::read_to_string(path) else {
		eprintln!("no golden: .local/golden/windows/mod_output.jsonl");
		return None;
	};
	Some(rows_of(&text))
}

fn callback_errors_of(game: &Game) -> Vec<String> {
	game.menu.callback_errors()
}

/// The names the engine does not have yet that the windows called after the world was ready, one per line with the count (the missing-name log). `PZR_MISSING_OUT` names
/// a file they are written to.
fn missing_names_of(game: &Game) -> Vec<String> {
	let before = game.missing_at_start.clone().unwrap_or_default();
	let names: Vec<String> = game
		.menu
		.host()
		.client()
		.not_yet
		.calls()
		.into_iter()
		.filter_map(|(label, count)| {
			let new = count - before.get(&label).copied().unwrap_or(0);
			(new > 0).then(|| format!("{label} x{new}"))
		})
		.collect();
	if let Some(path) = std::env::var_os("PZR_MISSING_OUT") {
		let _ = std::fs::write(path, names.join("\n"));
	}
	names
}

/// The Health tab opened with the HUD's health button, the mouse moved over it, and the Fitness window opened from its button, as the player does it: the interface goes on
/// answering (the button opens the window, the second button opens the Fitness window) and no Lua callback raises an error.
#[test]
fn the_health_tab_and_the_fitness_window_open_with_the_mouse_and_raise_no_error() {
	let Some(mut game) = booted("health") else {
		return;
	};
	let rows = rows_of(&game.run_entries(&["health_by_mouse"]));
	let opened = rows_tagged(&rows, "health_by_mouse");
	assert_eq!(opened.len(), 1, "the health button did not open the character window");
	assert_eq!(field(opened[0], "visible"), "true");
	assert_eq!(field(opened[0], "active"), "Health");
	let fitness = rows_tagged(&rows, "fitness_mouse_open");
	assert_eq!(field(fitness[0], "ok"), "true", "the Exercise button did not open the Fitness window");
	assert!(!rows_tagged(&rows, "fitness_mouse_element").is_empty(), "the Fitness window has no elements");
	assert_eq!(callback_errors_of(&game), Vec::<String>::new(), "a Lua callback raised an error");
	let missing: Vec<String> = missing_names_of(&game).into_iter().filter(|name| HEALTH_CLASSES.iter().any(|class| name.starts_with(class))).collect();
	assert!(missing.is_empty(), "the Health tab and the Fitness window called names of the body classes the engine does not have: {missing:?}");
}

/// An element whose update, prerender or render raises an error does not stop the others: every panel of the script was updated, prerendered and rendered the same number
/// of times, and the errors are the ones the script raised.
#[test]
fn an_error_in_one_element_leaves_the_others_running() {
	let Some(mut game) = booted("errors") else {
		return;
	};
	let rows = rows_of(&game.run_entries(&["error_isolation"]));
	let counts = rows_tagged(&rows, "error_isolation_counts");
	assert_eq!(counts.len(), 1);
	let counts: Vec<String> = counts[0]
		.as_array()
		.expect("a list of counts")
		.iter()
		.map(|count| count.as_str().unwrap_or_default().split_once(':').map(|(_, rest)| rest.to_owned()).unwrap_or_default())
		.collect();
	assert_eq!(counts.len(), 6, "the six panels");
	assert!(counts.iter().all(|count| count == &counts[0]), "the panels were called a different number of times: {counts:?}");
	let errors = callback_errors_of(&game);
	for message in ["prerender fails", "update fails", "render fails after a clip was set", "render fails after the clip was cleared"] {
		assert!(errors.iter().any(|error| error.contains(message)), "no error {message:?} was kept: {errors:?}");
	}
}

/// The texts the Fitness window is made of (the exercise names, `getText` with arguments, the item display names, the body part names) and what a character who has not
/// exercised reads, against the stock's rows.
fn row_differences(
	stock: &Rows,
	ours: &Rows,
	tag: &str,
) -> Vec<String> {
	let (Some(stock_row), Some(our_row)) = (rows_tagged(stock, tag).first().copied(), rows_tagged(ours, tag).first().copied()) else {
		return vec![format!("{tag}: no row on one side")];
	};
	let keys: std::collections::BTreeSet<String> = stock_row.as_object().into_iter().flat_map(|map| map.keys().cloned()).collect();
	keys.into_iter()
		.filter(|key| !same_text(&field(stock_row, key), &field(our_row, key)))
		.map(|key| format!("{tag} {key}: stock {:?} ours {:?}", field(stock_row, &key), field(our_row, &key)))
		.collect()
}

/// The Fitness window's element tree, element by element, against the stock's.
#[test]
fn the_fitness_window_has_the_stocks_element_tree() {
	let Some(stock) = golden() else {
		return;
	};
	let Some(mut game) = booted("fitness") else {
		return;
	};
	let ours = rows_of(&game.run_entries(&["fitness"]));
	let mut found = tree_differences(&stock, &ours, "fitness");
	found.extend(tree_differences(&stock, &ours, "fitness_again"));
	for tag in ["text_args", "fitness_values"] {
		found.extend(row_differences(&stock, &ours, tag));
	}
	assert!(found.is_empty(), "the Fitness window differs from the stock's:\n{}", found.join("\n"));
	assert_eq!(callback_errors_of(&game), Vec::<String>::new(), "a Lua callback raised an error");
}
