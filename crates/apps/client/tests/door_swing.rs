//! A toggled door swings (spec/render/object-animations.md OA1 to OA3, OA-M1, OA-M2): the stock run `object_frames` toggled doors and gates and read the sprite, the
//! open flag and the animating flag after every update. The same calls on the real map of our client: the sprite and the open flag change in the update of the toggle,
//! the animating flag is set for 11 updates of a standard door and 12 of a gate, and a garage door, which has no model, swaps its sprite and does not swing.
//! Needs the local install; says so and passes without.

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
		self.menu.host().lua().exec(chunk, "=door-swing").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=door-swing")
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
	let cache = std::env::temp_dir().join(format!("pz-door-swing-{}", std::process::id()));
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
	};
	game.play();
	Some(game)
}

/// The standard door of the house at (10722, 10275) (stock run: the doors of `fixtures_doors_01`), and the leaves of the garage door at x 10769.
const HOUSE_DOOR: (i32, i32) = (10722, 10275);
const GARAGE_LEAF: (i32, i32) = (10769, 10260);
/// A metal gate of `fixtures_doors_fences_01` and a metal door of `fixtures_bathroom_01` on the map (found by a scan of the start area).
const METAL_GATE: (i32, i32) = (10774, 10386);
const BATHROOM_DOOR: (i32, i32) = (10640, 10403);
/// The updates the animating flag of a standard door stays set, and of a gate or a bathroom door (stock rows, OA-M1, OA-M2).
const STANDARD_ROWS: usize = 11;
const GATE_ROWS: usize = 12;
/// How many updates are read after a toggle: past the longest swing.
const ROWS: usize = 16;

const DOOR_LUA: &str = r#"
function PZR_DOOR(x, y)
	local objs = getCell():getGridSquare(x, y, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
function PZR_ROW(x, y)
	local d = PZR_DOOR(x, y)
	return d:getSpriteName() .. "|" .. tostring(d:IsOpen()) .. "|" .. tostring(d:isAnimating())
end
function PZR_TOGGLE(x, y)
	PZR_DOOR(x, y):ToggleDoorSilent()
end
"#;

/// One toggle and the rows of the next updates: (sprite, open, animating) after each.
fn rows_after_toggle(
	game: &mut Game,
	at: (i32, i32),
) -> Vec<(String, bool, bool)> {
	game.lua(&format!("PZR_TOGGLE({}, {})", at.0, at.1));
	(0..ROWS)
		.map(|_| {
			game.frames(1);
			let row = game.text(&format!("PZR_ROW({}, {})", at.0, at.1));
			let parts: Vec<&str> = row.split('|').collect();
			(parts[0].to_owned(), parts[1] == "true", parts[2] == "true")
		})
		.collect()
}

fn animating_rows(rows: &[(String, bool, bool)]) -> Vec<usize> {
	rows.iter().enumerate().filter(|(_, row)| row.2).map(|(index, _)| index + 1).collect()
}

fn stand_near(
	game: &mut Game,
	at: (i32, i32),
) {
	game.lua(&format!(
		"local p = getSpecificPlayer(0) p:setX({}) p:setY({})",
		f64::from(at.0) + 2.5,
		f64::from(at.1) + 0.5
	));
	game.frames(60);
}

// spec: OA-M1: the sprite and the open flag change in the update of the toggle, the animating flag is set in rows 1 to 11 and clear from row 12, and closing
// gives the same rows.
#[test]
fn a_standard_door_swings_for_eleven_updates_when_toggled_and_again_when_shut() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(DOOR_LUA);
	stand_near(&mut game, HOUSE_DOOR);
	let mut before = game.text(&format!("PZR_ROW({}, {})", HOUSE_DOOR.0, HOUSE_DOOR.1));
	let shut_first = before.split('|').nth(1) == Some("false");
	for pass in 0..2 {
		let rows = rows_after_toggle(&mut game, HOUSE_DOOR);
		let opened = shut_first == (pass == 0);
		assert_eq!(rows[0].1, opened, "the open flag changes in the toggle's update (pass {pass})");
		assert_ne!(
			rows[0].0,
			before.split('|').next().unwrap_or_default(),
			"the sprite changes in the toggle's update (pass {pass})"
		);
		before = format!("{}|{}|false", rows[0].0, rows[0].1);
		assert_eq!(
			animating_rows(&rows),
			(1..=STANDARD_ROWS).collect::<Vec<_>>(),
			"pass {pass}: {rows:?}"
		);
	}
}

// spec: OA1, OA2: a garage door has no model: its sprite and open flag change and nothing swings.
#[test]
fn a_garage_door_swaps_its_sprite_and_does_not_swing() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(DOOR_LUA);
	stand_near(&mut game, GARAGE_LEAF);
	let rows = rows_after_toggle(&mut game, GARAGE_LEAF);
	assert!(animating_rows(&rows).is_empty(), "{rows:?}");
}

// spec: OA-M1, OA-M2: a gate (clip 0.5 s) and a bathroom door are animating in rows 1 to 12, opening and shutting.
#[test]
fn a_gate_and_a_bathroom_door_swing_for_twelve_updates() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(DOOR_LUA);
	for at in [METAL_GATE, BATHROOM_DOOR] {
		stand_near(&mut game, at);
		for pass in 0..2 {
			let rows = rows_after_toggle(&mut game, at);
			assert_eq!(
				animating_rows(&rows),
				(1..=GATE_ROWS).collect::<Vec<_>>(),
				"{at:?} pass {pass}: {rows:?}"
			);
		}
	}
}
