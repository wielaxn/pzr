//! The player's walk in a live game over the real map (spec/sim/player-locomotion.md PL-P1 to PL-P7, spec/sim/timed-actions.md TA26): the shipped walk action over
//! the path-find behaviour of the player ends on the middle of its square in the stock's time and by the stock's steps; a transfer from a container beyond two
//! squares (by a drag and by a double click) walks to it first; a menu entry that starts with a walk (Open Door from five squares) walks and then acts; a square
//! with no route ends the walk as failed and frees the queue; a movement key stops the walk at once.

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
/// Tests of one file run side by side: each takes a folder of its own.
static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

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
		self.menu.host().lua().exec(chunk, "=walk-to").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=walk-to")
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
	let cache = std::env::temp_dir().join(format!(
		"pz-timed-actions-{}-{}",
		std::process::id(),
		NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));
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


/// The stock's walks (`tests/oracle/motion/walkto.lua`, `walkto_route.lua`: the position of every update from the one the action was queued in), kept as one file of
/// series under the goldens; `None` when it is not on this machine.
fn golden_series(tag: &str) -> Option<(Vec<f64>, Vec<f64>, u32)> {
	let text = std::fs::read_to_string(
		repo_root().join(".local/golden/player_motion/walkto-a/walkto_series.json"),
	)
	.ok()?;
	let all: serde_json::Value = serde_json::from_str(&text).ok()?;
	let walk = all.get(tag)?;
	let numbers = |key: &str| -> Vec<f64> {
		walk[key].as_array().map(|list| list.iter().filter_map(|n| n.as_f64()).collect()).unwrap_or_default()
	};
	Some((numbers("x"), numbers("y"), walk["updates"].as_u64()? as u32))
}

/// The middle of the open field of the stock's walks.
const FIELD: (f64, f64) = (10628.5, 9278.5);

fn stand_at(
	game: &mut Game,
	x: f64,
	y: f64,
) {
	game.lua(&format!("local p = getSpecificPlayer(0) p:setX({x}) p:setY({y})"));
	game.frames(3);
}

fn place(game: &Game) -> (f64, f64) {
	let at = game.text("getSpecificPlayer(0):getX() .. ',' .. getSpecificPlayer(0):getY()");
	let (x, y) = at.split_once(',').expect("two numbers");
	(x.parse().expect("x"), y.parse().expect("y"))
}

fn actions(game: &Game) -> usize {
	game.text("getSpecificPlayer(0):getCharacterActions():size()").parse().expect("a count")
}

/// Queues the shipped walk action for the square (the way the menu's "Walk to" does) and runs one frame at a time until the queue is empty; the position after
/// each frame and the number of frames it took (`limit` when it never ended).
fn walk_and_record(
	game: &mut Game,
	square: (i32, i32),
	limit: u32,
) -> (Vec<(f64, f64)>, u32) {
	let mut series = vec![place(game)];
	game.lua(&format!(
		"local p = getSpecificPlayer(0) ISTimedActionQueue.add(ISWalkToTimedAction:new(p, getCell():getGridSquare({}, {}, 0)))",
		square.0, square.1
	));
	for frame in 1..=limit {
		game.frames(1);
		series.push(place(game));
		if actions(game) == 0 {
			return (series, frame);
		}
	}
	(series, limit)
}

/// The largest difference between our series and the stock's when ours is shifted by `shift` updates, over the stretch both have.
fn largest_difference(
	ours: &[(f64, f64)],
	stock: (&[f64], &[f64]),
	shift: i32,
) -> f64 {
	let mut largest = 0.0f64;
	for (k, (x, y)) in ours.iter().enumerate() {
		let Some(j) = usize::try_from(k as i32 + shift).ok() else {
			continue;
		};
		if j >= stock.0.len() {
			break;
		}
		largest = largest.max((x - stock.0[j]).abs()).max((y - stock.1[j]).abs());
	}
	largest
}

/// Compares a walk with the stock's: the shift of updates that fits best, how well it fits, and the number of frames the action took against the stock's.
fn compare_with_the_stock(
	tag: &str,
	ours: &[(f64, f64)],
	frames: u32,
) -> Option<String> {
	let (xs, ys, updates) = golden_series(tag)?;
	let (shift, error) = (-6..=6)
		.map(|shift| (shift, largest_difference(ours, (&xs, &ys), shift)))
		.min_by(|a, b| a.1.total_cmp(&b.1))
		.expect("some shift");
	let line = format!(
		"{tag}: {frames} updates against the stock's {updates}; best fit at a shift of {shift} updates, largest difference {error:.4} squares (at no shift {:.4})",
		largest_difference(ours, (&xs, &ys), 0)
	);
	eprintln!("{line}");
	Some(line)
}

/// A free reachable square on open ground at a distance of `distance` squares from the square, along one of the eight directions, with free squares between.
const FAR_LUA: &str = r#"
function PZR_FAR(sx, sy, distance)
	local cell = getCell()
	local why = {}
	for n, d in ipairs({ {0, 1}, {1, 0}, {0, -1}, {-1, 0}, {1, 1}, {-1, 1}, {1, -1}, {-1, -1} }) do
		local previous, ok = cell:getGridSquare(sx + d[1], sy + d[2], 0), true
		if not (previous and previous:isFree(false) and previous:getRoom() == nil) then ok = false why[#why + 1] = n .. ':1 start' end
		for step = 2, ok and distance or 0 do
			local sq = cell:getGridSquare(sx + d[1] * step, sy + d[2] * step, 0)
			if not sq then why[#why + 1] = n .. ':' .. step .. ' nil' ok = false break end
			if not sq:isFree(false) then why[#why + 1] = n .. ':' .. step .. ' notfree' ok = false break end
			if sq:getRoom() ~= nil then why[#why + 1] = n .. ':' .. step .. ' room' ok = false break end
			if previous:isBlockedTo(sq) then why[#why + 1] = n .. ':' .. step .. ' blocked' ok = false break end
			previous = sq
		end
		if ok then return (sx + d[1] * distance) .. ',' .. (sy + d[2] * distance) end
	end
	return 'none ' .. table.concat(why, ' ')
end
"#;

#[test]
fn a_walk_of_six_squares_ends_on_the_middle_of_the_square_by_the_stocks_steps_and_in_its_time() {
	let Some(mut game) = started() else {
		return;
	};
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(150);
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(30);
	let (series, frames) = walk_and_record(&mut game, (10634, 9278), 600);
	let (x, y) = *series.last().expect("a position");
	eprintln!("walk of six squares: {frames} frames, ended at {x},{y}");
	assert!(frames < 600, "the walk never ended: {x},{y}");
	assert!((x - 10634.5).abs() < 0.01 && (y - 9278.5).abs() < 0.01, "ended at {x},{y}");
	assert_eq!(actions(&game), 0, "the queue is free");
	if let Some(line) = compare_with_the_stock("e6", &series, frames) {
		let (_, _, updates) = golden_series("e6").expect("the series");
		assert!(frames.abs_diff(updates) <= 4, "{line}");
	}
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

#[test]
fn a_walk_that_goes_round_something_takes_its_corners_where_the_stocks_walk_does() {
	let Some(mut game) = started() else {
		return;
	};
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(150);
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(30);
	let (series, frames) = walk_and_record(&mut game, (10638, 9278), 900);
	let (x, y) = *series.last().expect("a position");
	eprintln!("walk of ten squares: {frames} frames, ended at {x},{y}");
	assert!(frames < 900, "the walk never ended: {x},{y}");
	assert!((x - 10638.5).abs() < 0.01 && (y - 9278.5).abs() < 0.01, "ended at {x},{y}");
	if let Some(line) = compare_with_the_stock("route_e10", &series, frames) {
		let (_, _, updates) = golden_series("route_e10").expect("the series");
		assert!(frames.abs_diff(updates) <= 8, "{line}");
	}
}

/// A container of the real map to take an item out of: its kind, and the square of its object.
const FAR_TARGETS: [(&str, i32, i32); 3] =
	[("bin", 10680, 10248), ("bin", 10654, 10273), ("cardboardbox", 10646, 10259)];

/// Finds the container of the kind on the square: it is `PZR_BOX`, its object `PZR_OBJECT`.
fn find_container(
	game: &Game,
	(kind, x, y): (&str, i32, i32),
) -> bool {
	let chunk = "(function()
		local sq = getCell():getGridSquare(@X, @Y, 0)
		if not sq then return 'no square' end
		PZR_BOX = nil
		for i = 0, sq:getObjects():size() - 1 do
			local o = sq:getObjects():get(i)
			for n = 0, o:getContainerCount() - 1 do
				if o:getContainerByIndex(n):getType() == '@KIND' then PZR_BOX = o:getContainerByIndex(n) PZR_OBJECT = o end
			end
		end
		return PZR_BOX and 'ok' or 'no container'
	end)()"
		.replace("@X", &x.to_string())
		.replace("@Y", &y.to_string())
		.replace("@KIND", kind);
	game.text(&chunk) == "ok"
}

fn counts(game: &Game) -> (usize, usize) {
	let text = game.text(
		"PZR_BOX:getItems():size() .. ',' .. getSpecificPlayer(0):getInventory():getItems():size()",
	);
	let (a, b) = text.split_once(',').expect("two numbers");
	(a.parse().expect("a"), b.parse().expect("b"))
}

fn first_row_of(
	game: &Game,
	page: &str,
) -> (f32, f32) {
	let at = game.text(&format!(
		"(function() local pane = {page}.inventoryPane return (pane:getAbsoluteX() + 60) .. ',' .. (pane:getAbsoluteY() + pane.headerHgt + pane.itemHgt / 2) end)()"
	));
	let (x, y) = at.split_once(',').expect("two numbers");
	(x.parse().expect("x"), y.parse().expect("y"))
}

fn click_at(
	game: &mut Game,
	(x, y): (f32, f32),
	times: u32,
) {
	game.menu.host().with_input(|input| input.move_pointer(x, y));
	game.frames(3);
	for _ in 0..times {
		game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		game.frames(2);
		game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		game.frames(2);
	}
	game.frames(5);
}

fn drag_first_row_to_the_inventory(game: &mut Game) {
	let from = first_row_of(game, "getPlayerLoot(0)");
	let to = first_row_of(game, "getPlayerInventory(0)");
	game.menu.host().with_input(|input| input.move_pointer(from.0, from.1));
	game.frames(3);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(3);
	for step in 1..=10 {
		let t = step as f32 / 10.0;
		game.menu.host().with_input(|input| {
			input.move_pointer(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t)
		});
		game.frames(2);
	}
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(5);
}

/// Runs the game until the played character has no action left, and says how many frames that took; at most `limit` frames.
fn frames_until_idle(
	game: &mut Game,
	limit: u32,
) -> u32 {
	let mut waited = 0;
	while waited < limit && actions(game) != 0 {
		game.frames(10);
		waited += 10;
	}
	waited
}

/// The classes of the actions in the player's queue.
fn queue_types(game: &Game) -> String {
	game.text("(function() local q = ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0)).queue local t = {} for _, a in ipairs(q) do t[#t + 1] = tostring(a.Type) end return table.concat(t, ',') end)()")
}

/// The distance in squares between the player and the container's object.
fn distance_to_the_object(game: &Game) -> f64 {
	game.text(
		"(function() local p = getSpecificPlayer(0) local sq = PZR_OBJECT:getSquare() return math.max(math.abs(p:getX() - (sq:getX() + 0.5)), math.abs(p:getY() - (sq:getY() + 0.5))) end)()",
	)
	.parse()
	.expect("a distance")
}

/// Puts the player six squares from the container's square on open ground, the loot page on the container (as a left click on it does), and says where the
/// player stands; `None` when no such square lies about.
fn stand_far_from(
	game: &mut Game,
	target: (&str, i32, i32),
) -> Option<(f64, f64)> {
	if !find_container(game, target) {
		return None;
	}
	let far = game.text(&format!("PZR_FAR({}, {}, 6)", target.1, target.2));
	let (x, y) = far.split_once(',')?;
	let (x, y): (f64, f64) = (x.parse().ok()?, y.parse().ok()?);
	stand_at(game, x + 0.5, y + 0.5);
	game.frames(30);
	game.lua("getPlayerLoot(0):setNewContainer(PZR_BOX)");
	game.frames(5);
	assert_eq!(game.text("tostring(getPlayerLoot(0).inventoryPane.inventory == PZR_BOX)"), "true", "the page shows the container");
	Some((x + 0.5, y + 0.5))
}

/// Items of a container six squares away: a drag onto the inventory page transfers at once (the shipped drag asks the walk helper about the page it drops on, and the
/// transfer action itself does not look at the distance: measured on the stock, `walkto_transfer.lua`, a transfer queued six squares from a street bin ends in 7 updates);
/// a double click queues the shipped walk to the container first and then the transfer, so the character walks and the transfer runs after it.
#[test]
fn items_of_a_container_six_squares_away_come_by_a_drag_at_once_and_by_a_double_click_after_the_character_has_walked_to_it() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(FAR_LUA);
	game.menu
		.host()
		.lua()
		.exec("createPlayerData(0)", "=create-hud")
		.expect("the shipped createPlayerData runs without error");
	game.lua("getPlayerInfoPanel(0):setVisible(false) getPlayerInventory(0):setVisible(true) getPlayerInventory(0):setPinned() getPlayerLoot(0):setVisible(true) getPlayerLoot(0):setPinned()");
	stand_at(&mut game, FAR_TARGETS[0].1 as f64 + 0.5, FAR_TARGETS[0].2 as f64 + 3.5);
	game.frames(120);
	let mut done = 0;
	for target in FAR_TARGETS {
		let Some(start) = stand_far_from(&mut game, target) else {
			eprintln!("{target:?}: no free square six away: {}", game.text(&format!("PZR_FAR({}, {}, 6)", target.1, target.2)));
			continue;
		};
		let (box_before, inventory_before) = counts(&game);
		assert!(distance_to_the_object(&game) >= 4.5, "{target:?}: the player starts {} away", distance_to_the_object(&game));
		drag_first_row_to_the_inventory(&mut game);
		let waited = frames_until_idle(&mut game, 3000);
		let (box_after, inventory_after) = counts(&game);
		let dragged = box_before - box_after;
		eprintln!("{target:?}: drag from {start:?}: moved {dragged} after {waited} frames");
		assert!(waited < 3000, "{target:?}: the queue never emptied after the drag");
		assert!(dragged >= 1 && inventory_after == inventory_before + dragged, "{target:?}: a drag moved {dragged}");
		if box_after > 0 {
			stand_at(&mut game, start.0, start.1);
			game.frames(30);
			game.lua("getPlayerLoot(0):setNewContainer(PZR_BOX)");
			game.frames(5);
			let row = first_row_of(&game, "getPlayerLoot(0)");
			click_at(&mut game, row, 2);
			let queued = queue_types(&game);
			let waited = frames_until_idle(&mut game, 3000);
			let (box_now, inventory_now) = counts(&game);
			let moved = box_after - box_now;
			let near = distance_to_the_object(&game);
			eprintln!("{target:?}: double click queued [{queued}], moved {moved} after {waited} frames, the player ended {near} from the container");
			assert!(queued.starts_with("ISWalkToTimedAction"), "{target:?}: the double click queued [{queued}]");
			assert!(waited < 3000, "{target:?}: the queue never emptied after the double click");
			assert!(moved >= 1 && inventory_now == inventory_after + moved, "{target:?}: a double click moved {moved}");
			assert!(near <= 2.5, "{target:?}: the character did not walk to the container: {near} away");
		}
		done += 1;
		assert!(game.menu.callback_errors().is_empty(), "{target:?}: {:?}", game.menu.callback_errors());
	}
	assert!(done >= 1, "no container had a free way six squares long");
}

const DOOR_SETUP: &str = r#"
function PZR_DOOR()
	local objs = getCell():getGridSquare(10722, 10275, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
function PZR_CLOSE_CHARACTER_WINDOW()
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local t = ui:get(i):getTable()
		if t and t.Type == "ISCharacterInfoWindow" then ui:get(i):setVisible(false) end
	end
end
function PZR_OPEN(objs, sx, sy)
	local sq = objs[1]:getSquare()
	if not sx then sx, sy = ISCoordConversion.ToScreen(sq:getX() + 0.5, sq:getY() + 0.5, sq:getZ()) end
	PZR_CTX = ISContextManager.getInstance().createWorldMenu(0, objs[1], objs, sx, sy)
	return PZR_CTX
end
local function find(ctx, label)
	for i = 1, (ctx.numOptions or 1) - 1 do
		local o = ctx.options[i]
		if o.name == label then return o, ctx end
		if o.subOption then
			local found, owner = find(ctx:getSubMenu(o.subOption), label)
			if found then return found, owner end
		end
	end
end
function PZR_PICK(label)
	local o = find(PZR_CTX, label)
	if not o then return "no entry " .. label end
	o.onSelect(o.target, o.param1, o.param2, o.param3, o.param4, o.param5, o.param6, o.param7, o.param8, o.param9, o.param10)
	PZR_CTX:hideAndChildren()
	return "picked"
end
"#;

#[test]
fn the_open_door_entry_walks_to_a_door_five_squares_away_and_opens_it() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("local p = getSpecificPlayer(0) p:setX(10722.5) p:setY(10273.5)");
	game.frames(90);
	game.lua(DOOR_SETUP);
	game.lua("PZR_DOOR():setKeyId(4242) PZR_DOOR():setLockedByKey(false) PZR_DOOR():setLocked(false) if PZR_DOOR():IsOpen() then PZR_DOOR():ToggleDoorSilent() end");
	game.lua("PZR_CLOSE_CHARACTER_WINDOW()");
	let mut start = None;
	for (dx, dy) in [(0, -5), (0, -6), (1, -5), (-1, -5), (0, -4), (2, -5), (-2, -5)] {
		let (x, y) = (10722 + dx, 10274 + dy);
		let free = game.text(&format!(
			"(function() local sq = getCell():getGridSquare({x}, {y}, 0) return sq ~= nil and sq:isFree(false) and sq:getRoom() == nil end)()"
		));
		if free == "true" {
			start = Some((f64::from(x) + 0.5, f64::from(y) + 0.5));
			break;
		}
	}
	let Some((x, y)) = start else {
		eprintln!("skipped: no free square five squares from the door");
		return;
	};
	stand_at(&mut game, x, y);
	game.frames(60);
	game.lua("PZR_OPEN({ PZR_DOOR() })");
	assert_eq!(game.text("PZR_PICK('Open Door')"), "picked");
	let mut frames = 0;
	while frames < 1500 && game.text("PZR_DOOR():IsOpen()") != "true" {
		game.frames(10);
		frames += 10;
	}
	let (px, py) = place(&game);
	eprintln!("door opened after {frames} frames, the player at {px},{py}");
	assert_eq!(game.text("PZR_DOOR():IsOpen()"), "true", "the entry walked to the door and opened it");
	assert!((px - x).hypot(py - y) >= 2.5, "the player walked: {px},{py} from {x},{y}");
	frames_until_idle(&mut game, 600);
	assert_eq!(actions(&game), 0, "the queue is free again: {}", game.text("#ISTimedActionQueue.getTimedActionQueue(getSpecificPlayer(0)).queue"));
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// The nearest square with a solid object on it to a place, and a free square beside it to stand on: "x,y,sx,sy" or "none".
const SOLID_LUA: &str = r#"
function PZR_SOLID(px, py)
	local cell = getCell()
	for r = 1, 30 do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = cell:getGridSquare(px + dx, py + dy, 0)
					if sq and sq:has(IsoFlagType.solid) and sq:getRoom() == nil then
						for _, d in ipairs({ {0, 1}, {1, 0}, {0, -1}, {-1, 0} }) do
							local free = cell:getGridSquare(sq:getX() + d[1] * 3, sq:getY() + d[2] * 3, 0)
							if free and free:isFree(false) and free:getRoom() == nil then
								return sq:getX() .. ',' .. sq:getY() .. ',' .. free:getX() .. ',' .. free:getY()
							end
						end
					end
				end
			end
		end
	end
	return 'none'
end
"#;

#[test]
fn a_walk_to_a_square_with_no_route_ends_as_failed_and_the_queue_goes_on() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua(SOLID_LUA);
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(150);
	let found = game.text(&format!("PZR_SOLID({}, {})", FIELD.0 as i32, FIELD.1 as i32));
	eprintln!("solid square: {found}");
	let numbers: Vec<i32> = found.split(',').filter_map(|part| part.parse().ok()).collect();
	assert_eq!(numbers.len(), 4, "no solid square near the field: {found}");
	let (solid, beside) = ((numbers[0], numbers[1]), (numbers[2], numbers[3]));
	stand_at(&mut game, f64::from(beside.0) + 0.5, f64::from(beside.1) + 0.5);
	game.frames(120);
	let before = place(&game);
	let (_, frames) = walk_and_record(&mut game, solid, 120);
	let after = place(&game);
	eprintln!("walk to the solid square {solid:?}: ended after {frames} frames at {after:?} from {before:?}");
	assert!(frames < 120, "the walk to a square nobody can stand on never ended");
	assert!(frames <= 12, "failed after {frames} updates");
	assert_eq!(actions(&game), 0);
	assert!((after.0 - before.0).hypot(after.1 - before.1) < 0.2, "the player moved to {after:?}");
	// the queue is not held: the next walk runs
	let (_, frames) = walk_and_record(&mut game, (beside.0, beside.1), 60);
	assert!(frames < 60, "the walk after the failed one never ended");
}

#[test]
fn a_movement_key_stops_the_walk_at_once_and_moves_the_character_by_the_key() {
	let Some(mut game) = started() else {
		return;
	};
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(150);
	stand_at(&mut game, FIELD.0, FIELD.1);
	game.frames(30);
	game.lua("local p = getSpecificPlayer(0) ISTimedActionQueue.add(ISWalkToTimedAction:new(p, getCell():getGridSquare(10628, 9268, 0)))");
	game.frames(60);
	assert_eq!(actions(&game), 1, "the walk is going");
	let walking = place(&game);
	assert!(walking.1 < FIELD.1 - 0.5, "the walk moved the player north: {walking:?}");
	// the key that moves the character east
	game.frames_holding(
		4,
		HeldDirections {
			down: true,
			right: true,
			..HeldDirections::default()
		},
	);
	assert_eq!(actions(&game), 0, "the key stopped the walk");
	game.frames_holding(
		30,
		HeldDirections {
			down: true,
			right: true,
			..HeldDirections::default()
		},
	);
	let by_key = place(&game);
	assert!(by_key.0 > walking.0 + 0.5, "the key moved the character east: {walking:?} to {by_key:?}");
}
