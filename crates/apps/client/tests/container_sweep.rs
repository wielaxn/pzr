//! The container sweep (BUG-CONTAINER-LIST-2, 2026-11-21): the owner found that in real play about three of every five houses hold a container that cannot be
//! opened and is missing from the list beside the inventory. This sweep stands the played character beside every container of the buildings of many
//! places of the real map, with the loot the game fills itself when its squares load (no hand-made furniture), and for each container records whether the
//! shipped inventory page lists it, whether a real click on its button opens it, what the shipped Lua raised, and what lies inside. A failure is grouped
//! by its cause (the error text, the container kind, the item types inside, whether the page was late).
//!
//! The reduced sweeps (a few buildings) run in the suite; the full, the wide and the world-click ones are `-- --ignored`.
use std::collections::BTreeMap;
use std::time::Duration;

use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::logic::offsets::{FollowedPlace, centred_offsets, shown_offsets};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_camera::logic::camera::HeldDirections;
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;
use pz_world::{BuildingId, SharedTerrain, SquarePos};

#[path = "common/world_slots.rs"]
mod world_slots;
use world_slots::{WorldSlot, WorldSlots};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The height the tall sweep gives the loot page, as a player does by dragging its corner: the buttons of a long list (a kitchen lists ten or more) all fit.
const PAGE_HEIGHT: u32 = 700;
/// The height of one button of the page's column, with its gap.
const BUTTON_STEP: usize = 32;
/// Frames the page gets after the player arrives on a square, before its list is read.
const FRAMES_AFTER_ARRIVAL: u32 = 6;
/// Frames the squares round a teleport get to load.
const FRAMES_TO_LOAD: u32 = 60;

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

/// Lua of the sweep. `PZR_SCAN` lists the containers of the room squares round a place, each with a free square beside it from which the container is
/// reachable; the other functions read what the shipped page shows for target `i`.
const SWEEP: &str = r##"
PZR_TARGETS = {}
local ORDER = { {0, 1}, {0, -1}, {1, 0}, {-1, 0}, {1, 1}, {-1, 1}, {1, -1}, {-1, -1} }
local function standSquare(sq)
	for _, d in ipairs(ORDER) do
		local n = getCell():getGridSquare(sq:getX() + d[1], sq:getY() + d[2], sq:getZ())
		if n and not n:isSolid() and n:TreatAsSolidFloor() and n:canReachTo(sq) then return n end
	end
	return nil
end
function PZR_STAND(x, y, z)
	local p = getSpecificPlayer(0)
	p:setX(x + 0.5) p:setY(y + 0.5) p:setZ(z)
end
-- every container of the squares of the box x0,y0 to x1,y1 on levels z0 to z1: PZR_TARGETS; returns "targets boxed"
function PZR_SCAN(x0, y0, x1, y1, z0, z1)
	PZR_TARGETS = {}
	local boxed = 0
	for z = z0, z1 do for x = x0, x1 do for y = y0, y1 do
		local sq = getCell():getGridSquare(x, y, z)
		if sq then
			local objects = sq:getObjects()
			for i = 0, objects:size() - 1 do
				local o = objects:get(i)
				for n = 0, o:getContainerCount() - 1 do
					local stand = standSquare(sq)
					if stand then
						PZR_TARGETS[#PZR_TARGETS + 1] = { obj = o, box = o:getContainerByIndex(n), sq = sq, stand = stand, index = n }
					else
						boxed = boxed + 1
					end
				end
			end
		end
	end end end
	return #PZR_TARGETS .. " " .. boxed
end
function PZR_INFO(i)
	local t = PZR_TARGETS[i]
	local sprite = t.obj.getSprite and t.obj:getSprite() and t.obj:getSprite():getName() or "?"
	return table.concat({ t.box:getType(), sprite, t.sq:getX(), t.sq:getY(), t.sq:getZ(), t.stand:getX(), t.stand:getY(), t.stand:getZ(), t.index }, "|")
end
function PZR_GO(i)
	local s = PZR_TARGETS[i].stand
	PZR_STAND(s:getX(), s:getY(), s:getZ())
end
function PZR_LISTED(i)
	local t = PZR_TARGETS[i]
	for _, b in ipairs(getPlayerLoot(0).backpacks) do
		if b.inventory == t.box then return "yes" end
	end
	return "no"
end
function PZR_ITEMS(i)
	local items, names = PZR_TARGETS[i].box:getItems(), {}
	for k = 0, items:size() - 1 do names[#names + 1] = items:get(k):getFullType() end
	return items:size() .. ":" .. table.concat(names, ",")
end
function PZR_BUTTON_OF(i)
	local t = PZR_TARGETS[i]
	for _, b in ipairs(getPlayerLoot(0).backpacks) do
		if b.inventory == t.box then
			return (b:getAbsoluteX() + b:getWidth() / 2) .. " " .. (b:getAbsoluteY() + b:getHeight() / 2)
		end
	end
	return "none"
end
-- where the button is, the page and the screen, and what is open now
function PZR_WHERE(i)
	local t = PZR_TARGETS[i]
	local page = getPlayerLoot(0)
	local out = { "page " .. page:getAbsoluteX() .. "," .. page:getAbsoluteY() .. " " .. page:getWidth() .. "x" .. page:getHeight() .. " visible " .. tostring(page:isVisible()) }
	for k, b in ipairs(page.backpacks) do
		if b.inventory == t.box then
			out[#out + 1] = "button " .. k .. " of " .. #page.backpacks .. " at " .. b:getAbsoluteX() .. "," .. b:getAbsoluteY() .. " " .. b:getWidth() .. "x" .. b:getHeight() .. " visible " .. tostring(b:isVisible())
		end
	end
	local open = page.inventory
	out[#out + 1] = "open " .. (open and open:getType() or "nil")
	return table.concat(out, "; ")
end
-- whether the button of target i is inside the page, and a place on the page's column of buttons to turn the wheel on
function PZR_IN_VIEW(i)
	local t = PZR_TARGETS[i]
	local page = getPlayerLoot(0)
	for _, b in ipairs(page.backpacks) do
		if b.inventory == t.box then
			local top, bottom = b:getAbsoluteY(), b:getAbsoluteY() + b:getHeight()
			if top < page:getAbsoluteY() then return "above" end
			if bottom > page:getAbsoluteY() + page:getHeight() then return "below" end
			return "yes"
		end
	end
	return "none"
end
function PZR_COLUMN()
	local page = getPlayerLoot(0)
	return (page:getAbsoluteX() + page:getWidth() - 16) .. " " .. (page:getAbsoluteY() + page:getHeight() / 2)
end
-- where the player is, which square the game gives it, what the page lists and whether the container is reachable from there
function PZR_DIAG(i)
	local p, t = getSpecificPlayer(0), PZR_TARGETS[i]
	local cur = p:getCurrentSquare()
	local listed = {}
	for _, b in ipairs(getPlayerLoot(0).backpacks) do
		local parent = b.inventory:getParent()
		local sq = parent and parent:getSquare()
		listed[#listed + 1] = b.inventory:getType() .. "@" .. (sq and (sq:getX() .. "," .. sq:getY()) or "-")
	end
	return string.format("player %.2f,%.2f,%d current %s stand %d,%d reach %s page [%s]", p:getX(), p:getY(), p:getZ(),
		cur and (cur:getX() .. "," .. cur:getY() .. "," .. cur:getZ()) or "nil", t.stand:getX(), t.stand:getY(),
		cur and tostring(cur:canReachTo(t.sq)) or "-", table.concat(listed, ";"))
end
function PZR_PICKED(sx, sy)
	local o = IsoObjectPicker.Instance:ContextPick(sx, sy)
	if not o then return "nothing" end
	local sq = o:getSquare()
	local sprite = o.getSpriteName and o:getSpriteName() or "?"
	return (sprite or "?") .. "@" .. (sq and (sq:getX() .. "," .. sq:getY()) or "-")
end
function PZR_COUNT() return #getPlayerLoot(0).backpacks end
function PZR_OPEN_NAME()
	local page = getPlayerLoot(0)
	return tostring(page.backpackChoice) .. ":" .. (page.inventory and page.inventory:getType() or "nil")
end
function PZR_OPEN_IS(i)
	return tostring(getPlayerLoot(0).inventory == PZR_TARGETS[i].box)
end
function PZR_SHOW_FLOOR() getPlayerLoot(0):setNewContainer(ISInventoryPage.GetFloorContainer(0)) end
"##;

/// Games alive at once in this process.
static WORLDS: WorldSlots = WorldSlots::new(1);

/// The events the game's clock fires; an error of one of their listeners is not about a container.
const CLOCK_EVENTS: [&str; 3] = ["EveryDays:", "EveryHours:", "EveryTenMinutes:"];

/// Where the error lists of the three sources stood at one moment.
#[derive(Clone, Copy)]
struct ErrorMarks {
	callbacks: usize,
	listeners: usize,
	frames: usize,
}

struct Game {
	menu: LuaMenu,
	step: u32,
	cache: std::path::PathBuf,
	_world_slot: WorldSlot,
}

impl Game {
	/// The camera the window would run, centred on the played character: the pointer's pick reads it.
	fn camera(&self) -> Option<CameraFrame> {
		let at = self.menu.current_game().and_then(|game| game.player_at())?;
		let offscreen = (SIZE.0 as i32, SIZE.1 as i32);
		let place = FollowedPlace { x: at.x as f32, y: at.y as f32, z: at.level as f32 };
		let centred = centred_offsets(place, at.level as f32, 0.0, offscreen);
		Some(CameraFrame { mode: CameraMode::Stock, offsets: shown_offsets(centred, (0, 0)), pan: (0, 0), zoom: 1.0, offscreen, ..CameraFrame::default() })
	}
	/// Where the point (x, y, height) of the world is drawn on the screen.
	fn drawn_at(&self, (x, y, z): (f64, f64, f64)) -> Option<(f32, f32)> {
		let at = self.menu.current_game().and_then(|game| game.player_at())?;
		let camera = Camera::following(FollowedPosition { x: at.x, y: at.y, level: at.level }, 1.0, SIZE.0, SIZE.1);
		let (px, py) = camera.exact_to_pixels(camera.exact_position(x, y, z));
		Some((px as f32, py as f32))
	}
	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			if let Some(camera) = self.camera() {
				self.menu.share_camera(&camera);
			}
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput { held: HeldDirections::default(), elapsed: ONE_UPDATE, ..PlayInput::default() });
			}
		}
	}
	fn lua(&self, chunk: &str) {
		self.menu.host().lua().exec(chunk, "=container-sweep").expect("the chunk runs");
	}
	fn text(&self, expression: &str) -> String {
		let values = self.menu.host().lua().eval(&format!("return tostring({expression})"), "=container-sweep").expect("runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}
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
	/// How many errors each source has raised so far: the elements' callbacks, the game's listeners (every one counted) and the frame reports.
	fn error_marks(&self) -> ErrorMarks {
		ErrorMarks {
			callbacks: self.menu.callback_errors().len(),
			listeners: self.menu.current_game().map(|game| game.lua_errors_raised()).unwrap_or(0),
			frames: self.menu.event_errors().len(),
		}
	}
	/// What the Lua raised since `marks`, as text, apart from the clock events' errors (a day or an hour passing is not the container's doing: they are told on the terminal). (the listeners' texts are the first ones the game keeps; a count stands for the rest).
	fn errors_since(&self, marks: ErrorMarks) -> Vec<String> {
		let mut found: Vec<String> = self.menu.callback_errors().split_off(marks.callbacks);
		let now = self.error_marks();
		if now.listeners > marks.listeners {
			let kept = self.menu.current_game().map(|game| game.lua_errors().to_vec()).unwrap_or_default();
			let fresh: Vec<String> = kept.into_iter().skip(marks.listeners).collect();
			if fresh.is_empty() {
				found.push(format!("{} listener errors, texts not kept", now.listeners - marks.listeners));
			}
			found.extend(fresh);
		}
		found.extend(self.menu.event_errors().iter().skip(marks.frames).cloned());
		let (clock, own): (Vec<String>, Vec<String>) = found.into_iter().partition(|line| CLOCK_EVENTS.iter().any(|event| line.starts_with(event)));
		for line in clock {
			eprintln!("a clock event raised, not counted: {}", line.lines().next().unwrap_or_default());
		}
		own
	}
	fn press(&mut self, at: (f32, f32)) {
		self.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
		self.frames(2);
		self.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
		self.frames(3);
		self.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
		self.frames(5);
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn started(tall: bool) -> Option<Game> {
	let Ok(install) = oracle_install() else { return None };
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		return None;
	}
	let world_slot = WORLDS.take();
	let cache = std::env::temp_dir().join(format!("pz-container-sweep-{}-{}", std::process::id(), NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game { menu, step: 0, cache, _world_slot: world_slot };
	game.play();
	game.lua(&format!("PZR_PAGE_HEIGHT = {}", if tall { PAGE_HEIGHT.to_string() } else { "nil".to_owned() }));
	game.lua(SWEEP);
	eprintln!("loot page before: {}", game.text("getPlayerLoot(0) and (getPlayerLoot(0):getAbsoluteX() .. ',' .. getPlayerLoot(0):getAbsoluteY() .. ' ' .. getPlayerLoot(0):getWidth() .. 'x' .. getPlayerLoot(0):getHeight() .. ' visible ' .. tostring(getPlayerLoot(0):isVisible()))"));
	game.lua("if not getPlayerLoot(0) then createPlayerData(0) end if ISCharacterInfoWindow.instance then ISCharacterInfoWindow.instance:setVisible(false) end local page = getPlayerLoot(0) page:setVisible(true) page:setPinned() if PZR_PAGE_HEIGHT then page:setHeight(PZR_PAGE_HEIGHT) if page.onResize then page:onResize() end page:setX(0) end");
	eprintln!("loot page after: {}", game.text("getPlayerLoot(0):getAbsoluteX() .. ',' .. getPlayerLoot(0):getAbsoluteY() .. ' ' .. getPlayerLoot(0):getWidth() .. 'x' .. getPlayerLoot(0):getHeight()"));
	Some(game)
}

/// The sweep sees the errors the shipped Lua raises: an element that fails when it is drawn and a listener that fails are both reported.
fn the_sweep_sees_lua_errors(game: &mut Game) {
	let before = game.error_marks();
	game.lua(
		"PZR_BAD = ISPanel:new(5, 5, 20, 20) PZR_BAD.render = function() error('sweep-self-check-render') end PZR_BAD:initialise() PZR_BAD:addToUIManager() \
		 PZR_BAD_LISTENER = function() error('sweep-self-check-listener') end Events.OnTick.Add(PZR_BAD_LISTENER)",
	);
	game.frames(3);
	game.lua("PZR_BAD:removeFromUIManager() Events.OnTick.Remove(PZR_BAD_LISTENER)");
	let raised = game.errors_since(before);
	assert!(raised.iter().any(|line| line.contains("sweep-self-check-render")), "a failing element is not reported: {raised:?}");
	assert!(raised.iter().any(|line| line.contains("sweep-self-check-listener")), "a failing listener is not reported: {raised:?}");
}

/// What the sweep recorded for one container.
#[derive(Debug, Clone)]
struct Outcome {
	kind: String,
	sprite: String,
	room: String,
	building: String,
	at: String,
	diagnosis: String,
	/// What a click on the container's body in the world did: "selected", or what the pointer picked instead.
	world_click: String,
	/// How many entries the page lists where the player stands, the floor included.
	entries: usize,
	listed: bool,
	listed_late: bool,
	opens: bool,
	where_text: String,
	items: Vec<String>,
	raised: Vec<String>,
}

impl Outcome {
	fn failed(&self) -> bool {
		!self.listed || !self.opens || !self.raised.is_empty()
	}
}

/// A building of the map to sweep: where it stands and what its rooms are called.
struct Pick {
	id: BuildingId,
	/// The corners of the squares of the building, inclusive.
	bounds: (i32, i32, i32, i32),
	levels: (i32, i32),
	rooms: Vec<String>,
}

/// The longest side of a building the sweep takes: what one place of the map keeps loaded round the player.
const LONGEST_SIDE: i32 = 44;

fn listed_picks(terrain: &SharedTerrain) -> Vec<Pick> {
	let world = terrain.read();
	let mut seen = std::collections::BTreeSet::new();
	let mut picks = Vec::new();
	for id in world.listed_buildings() {
		if !seen.insert(id) {
			continue;
		}
		let building = world.building(id);
		let bounds = (building.bounds.x, building.bounds.y, building.bounds.x2, building.bounds.y2);
		if bounds.2 - bounds.0 > LONGEST_SIDE || bounds.3 - bounds.1 > LONGEST_SIDE || building.min_level < -1 || building.max_level > 3 {
			continue;
		}
		let rooms: Vec<String> = world.rooms_of_building(id).map(|room| room.name.clone()).collect();
		if rooms.is_empty() {
			continue;
		}
		picks.push(Pick { id, bounds, levels: (building.min_level, building.max_level), rooms });
	}
	picks
}

/// Buildings that bring a room name no earlier pick has, first (so that every room type of the map is swept), then evenly spread ones, `count` in all.
fn pick_buildings(terrain: &SharedTerrain, count: usize, new_names_first: bool) -> Vec<Pick> {
	let mut all = listed_picks(terrain);
	let mut chosen: Vec<Pick> = Vec::new();
	let mut names = std::collections::BTreeSet::new();
	if new_names_first {
		let mut index = 0;
		while index < all.len() && chosen.len() < count {
			if all[index].rooms.iter().any(|name| !names.contains(name)) {
				let pick = all.remove(index);
				names.extend(pick.rooms.iter().cloned());
				chosen.push(pick);
			} else {
				index += 1;
			}
		}
	}
	let wanted = count.saturating_sub(chosen.len());
	let stride = (all.len() / wanted.max(1)).max(1);
	chosen.extend(all.into_iter().step_by(stride).take(wanted));
	chosen
}

/// Loads the squares round a place and waits until they are there.
fn arrive_at(game: &mut Game, (x, y): (i32, i32), z: i32) {
	game.lua(&format!("PZR_STAND({x}, {y}, {z})"));
	for _ in 0..8 {
		game.frames(FRAMES_TO_LOAD);
		if game.text(&format!("getCell():getGridSquare({x}, {y}, {z}) ~= nil")) == "true" {
			break;
		}
	}
	game.frames(FRAMES_TO_LOAD);
}

fn pair(text: &str) -> (f32, f32) {
	let (x, y) = text.split_once(' ').expect("two numbers");
	(x.parse().expect("a number"), y.parse().expect("a number"))
}

/// The room and building of a square of the map, by the map's own room records.
fn room_of(terrain: &SharedTerrain, x: i32, y: i32, z: i32) -> Option<(String, BuildingId)> {
	let world = terrain.read();
	let at = SquarePos::new(x, y, z);
	let room = world.room_at(at)?;
	Some((room.name.clone(), world.building_at(at)?))
}

/// Turns the wheel over the page, as a player does with a long list, until the container of target `i` is the open one; false when it never is. Each notch moves the
/// open container one along the list; the list scrolls to keep the open one in view.
fn open_by_wheel(game: &mut Game, i: usize) -> bool {
	const MOST_NOTCHES: u32 = 40;
	const FRAMES_BETWEEN_NOTCHES: u32 = 40;
	let column = pair(&game.text("PZR_COLUMN()"));
	let mut direction = 1;
	let mut last = game.text("PZR_OPEN_NAME()");
	let mut unchanged = 0;
	for _ in 0..MOST_NOTCHES {
		if game.text(&format!("PZR_OPEN_IS({i})")) == "true" {
			return true;
		}
		game.menu.host().with_input(|input| input.move_pointer(column.0, column.1));
		game.frames(2);
		game.menu.host().with_input(|input| input.turn_wheel(direction));
		game.frames(FRAMES_BETWEEN_NOTCHES);
		let now = game.text("PZR_OPEN_NAME()");
		unchanged = if now == last { unchanged + 1 } else { 0 };
		if unchanged >= 2 {
			direction = -direction;
			unchanged = 0;
		}
		last = now;
	}
	false
}

/// How the player gets to the square beside a container.
#[derive(Clone, Copy, PartialEq)]
enum Arrival {
	/// Put there at once (a teleport).
	Placed,
	/// Walks there by the shipped walk action, as a click or the menu's "Walk to" sends it.
	Walks,
}

/// Updates a walk may take before it counts as one that did not get there.
const WALK_LIMIT: u32 = 900;

/// Walks the player to the stand square of target `i`; false when it did not get there (the player is then put there).
fn walk_to_stand(game: &mut Game, i: usize) -> bool {
	game.lua(&format!("local p = getSpecificPlayer(0) local s = PZR_TARGETS[{i}].stand ISTimedActionQueue.add(ISWalkToTimedAction:new(p, s))"));
	for _ in 0..WALK_LIMIT {
		game.frames(1);
		if game.text("getSpecificPlayer(0):getCharacterActions():size()") == "0" {
			break;
		}
	}
	let arrived = game.text(&format!("(function() local c, s = getSpecificPlayer(0):getCurrentSquare(), PZR_TARGETS[{i}].stand return c ~= nil and c:getX() == s:getX() and c:getY() == s:getY() and c:getZ() == s:getZ() end)()")) == "true";
	if !arrived {
		eprintln!("the walk to target {i} ended at {}", game.text(&format!("PZR_DIAG({i})")));
		game.lua(&format!("ISTimedActionQueue.clear(getSpecificPlayer(0)) PZR_GO({i})"));
	}
	arrived
}

/// The heights above the floor, in levels, of the points of a container's square the pointer is tried on: the body of the furniture.
const BODY_HEIGHTS: [f64; 3] = [0.2, 0.3, 0.4];
/// Updates between the press on a button and the press in the world: longer than the double-click time.
const DOUBLE_CLICK_GAP: u32 = 40;

/// A left click on the body of target `i` in the world, with the loot page showing the floor: "selected" when the page then shows the container, "nothing under the pointer"
/// when no point of the body picks the container's object, else what the click picked or the page showed instead.
fn click_in_world(game: &mut Game, i: usize, (x, y, z): (i32, i32, i32)) -> String {
	game.lua("PZR_SHOW_FLOOR()");
	game.frames(DOUBLE_CLICK_GAP);
	let mut first_pick = String::new();
	let hit = BODY_HEIGHTS.iter().find_map(|&height| {
		let point = game.drawn_at((f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + height))?;
		let picked = game.text(&format!("PZR_PICKED({}, {})", point.0, point.1));
		if first_pick.is_empty() {
			first_pick = picked.clone();
		}
		(picked.ends_with(&format!("@{x},{y}")) && !picked.starts_with("walls_") && !picked.starts_with("fixtures_walls")).then_some(point)
	});
	let Some(point) = hit else { return format!("nothing of it under the pointer; picked {first_pick}") };
	game.press(point);
	if game.text(&format!("PZR_OPEN_IS({i})")) == "true" { "selected".to_owned() } else { format!("picked {first_pick}; page shows {}", game.text("PZR_OPEN_NAME()")) }
}

fn sweep_building(game: &mut Game, terrain: &SharedTerrain, pick: &Pick, arrival: Arrival, clicks_in_world: bool) -> Vec<Outcome> {
	let (x0, y0, x1, y1) = pick.bounds;
	let (z0, z1) = pick.levels;
	let before_fills = game.error_marks();
	arrive_at(game, ((x0 + x1) / 2, (y0 + y1) / 2), z0.max(0));
	let scan = game.text(&format!("PZR_SCAN({}, {}, {}, {}, {z0}, {z1})", x0 - 1, y0 - 1, x1 + 1, y1 + 1));
	eprintln!("building {:?} at {:?} levels {:?} rooms {:?}: targets, boxed in: {scan}", pick.id, pick.bounds, pick.levels, pick.rooms);
	let targets: usize = scan.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
	// listing the squares fills the containers on them (the first listing of a square is the first sight), and the fill's event reaches the shipped listeners
	let fill_errors = game.errors_since(before_fills);
	if !fill_errors.is_empty() {
		eprintln!("FILL ERRORS building {:?}: {fill_errors:?}", pick.id);
	}
	let mut outcomes = Vec::new();
	let mut fill_errors = Some(fill_errors);
	for i in 1..=targets {
		let info = game.text(&format!("PZR_INFO({i})"));
		let cells: Vec<&str> = info.split('|').collect();
		let (sx, sy, sz): (i32, i32, i32) = (cells[2].parse().unwrap_or(0), cells[3].parse().unwrap_or(0), cells[4].parse().unwrap_or(0));
		let Some((room, building)) = room_of(terrain, sx, sy, sz) else { continue };
		if building != pick.id {
			continue;
		}
		let errors_before = game.error_marks();
		game.lua("PZR_SHOW_FLOOR()");
		if arrival == Arrival::Walks {
			if !walk_to_stand(game, i) {
				eprintln!("the walk to the square beside target {i} of building {:?} did not get there", pick.id);
			}
		} else {
			game.lua(&format!("PZR_GO({i})"));
		}
		game.frames(FRAMES_AFTER_ARRIVAL);
		let listed = game.text(&format!("PZR_LISTED({i})")) == "yes";
		let mut listed_late = false;
		let diagnosis = if listed { String::new() } else { game.text(&format!("PZR_DIAG({i})")) };
		if !listed {
			// a step away and back is a change of the player's square: the page's own refresh
			game.lua(&format!("local s = PZR_TARGETS[{i}].stand PZR_STAND(s:getX() + 1, s:getY(), s:getZ())"));
			game.frames(FRAMES_AFTER_ARRIVAL);
			game.lua(&format!("PZR_GO({i})"));
			game.frames(FRAMES_AFTER_ARRIVAL);
			listed_late = game.text(&format!("PZR_LISTED({i})")) == "yes";
		}
		let items_text = game.text(&format!("PZR_ITEMS({i})"));
		let items: Vec<String> = items_text.split_once(':').map(|(_, names)| names.split(',').filter(|n| !n.is_empty()).map(str::to_owned).collect()).unwrap_or_default();
		let opens;
		let where_text;
		if game.text(&format!("PZR_IN_VIEW({i})")) == "yes" {
			let button = game.text(&format!("PZR_BUTTON_OF({i})"));
			game.press(pair(&button));
			opens = game.text(&format!("PZR_OPEN_IS({i})")) == "true";
			where_text = format!("click {button}; {}", game.text(&format!("PZR_WHERE({i})")));
		} else {
			opens = open_by_wheel(game, i);
			where_text = format!("by wheel; {}", game.text(&format!("PZR_WHERE({i})")));
		}
		game.frames(FRAMES_AFTER_ARRIVAL);
		let world_click = if clicks_in_world { click_in_world(game, i, (sx, sy, sz)) } else { String::new() };
		let mut raised = game.errors_since(errors_before);
		raised.extend(fill_errors.take().unwrap_or_default());
		outcomes.push(Outcome {
			kind: cells[0].to_owned(),
			sprite: cells[1].to_owned(),
			room,
			building: format!("{building:?}"),
			at: format!("{sx},{sy},{sz}"),
			diagnosis,
			world_click,
			entries: game.text("PZR_COUNT()").parse().unwrap_or(0),
			listed,
			listed_late,
			opens,
			where_text,
			items,
			raised,
		});
	}
	outcomes
}

/// Failures by cause: container kind, error text, item type inside, lateness.
fn report(outcomes: &[Outcome]) -> usize {
	let buildings: std::collections::BTreeSet<&str> = outcomes.iter().map(|o| o.building.as_str()).collect();
	let rooms: std::collections::BTreeSet<&str> = outcomes.iter().map(|o| o.room.as_str()).collect();
	let kinds: std::collections::BTreeSet<&str> = outcomes.iter().map(|o| o.kind.as_str()).collect();
	eprintln!("containers {}, buildings {}, room kinds {} {rooms:?}, container kinds {} {kinds:?}", outcomes.len(), buildings.len(), rooms.len(), kinds.len());
	let empty = outcomes.iter().filter(|o| o.items.is_empty()).count();
	let item_types: std::collections::BTreeSet<&str> = outcomes.iter().flat_map(|o| o.items.iter().map(String::as_str)).collect();
	eprintln!("containers holding nothing {empty} of {}; item types seen {}", outcomes.len(), item_types.len());
	for height in [240, 360, 480, 720] {
		let fits = (height - 16) / BUTTON_STEP;
		let long: Vec<&Outcome> = outcomes.iter().filter(|o| o.entries > fits).collect();
		let long_buildings: std::collections::BTreeSet<&str> = long.iter().map(|o| o.building.as_str()).collect();
		eprintln!("a page {height} high shows {fits} entries: {} containers in {} of {} buildings stand where the list is longer", long.len(), long_buildings.len(), buildings.len());
	}
	let longest = outcomes.iter().map(|o| o.entries).max().unwrap_or(0);
	eprintln!("the longest list: {longest} entries");
	if outcomes.iter().any(|o| !o.world_click.is_empty()) {
		let mut by_click: BTreeMap<String, usize> = BTreeMap::new();
		for o in outcomes {
			let class = match o.world_click.split_once(';') {
				Some((head, _)) => head.to_owned(),
				None => o.world_click.clone(),
			};
			*by_click.entry(class).or_default() += 1;
		}
		eprintln!("a click on the body of the container in the world: {by_click:?}");
		let mut by_other: BTreeMap<String, usize> = BTreeMap::new();
		for o in outcomes.iter().filter(|o| o.world_click != "selected") {
			let sprite = o.world_click.split("picked ").nth(1).and_then(|rest| rest.split('@').next()).unwrap_or("");
			let family = sprite.rsplit_once('_').map(|(family, _)| family).unwrap_or(sprite);
			*by_other.entry(format!("{} -> {family}", o.kind)).or_default() += 1;
		}
		eprintln!("the clicks that did not select, by container and what was picked: {by_other:#?}");
	}
	let failed: Vec<&Outcome> = outcomes.iter().filter(|o| o.failed()).collect();
	let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
	let mut by_room: BTreeMap<String, usize> = BTreeMap::new();
	let mut by_error: BTreeMap<String, usize> = BTreeMap::new();
	let mut by_item: BTreeMap<String, usize> = BTreeMap::new();
	for o in &failed {
		*by_kind.entry(o.kind.clone()).or_default() += 1;
		*by_room.entry(o.room.clone()).or_default() += 1;
		for line in &o.raised {
			*by_error.entry(line.chars().take(200).collect()).or_default() += 1;
		}
		for item in &o.items {
			*by_item.entry(item.clone()).or_default() += 1;
		}
		eprintln!(
			"FAIL {} {} in {} at {} (building {}): listed {} late {} opens {} [{}] items {} raised {:?} diagnosis: {}",
			o.kind, o.sprite, o.room, o.at, o.building, o.listed, o.listed_late, o.opens, o.where_text, o.items.len(), o.raised, o.diagnosis
		);
	}
	let broken_buildings: std::collections::BTreeSet<&str> = failed.iter().map(|o| o.building.as_str()).collect();
	eprintln!("failed containers {} in {} of {} buildings", failed.len(), broken_buildings.len(), buildings.len());
	eprintln!("by container kind {by_kind:?}\nby room {by_room:?}\nby error {by_error:#?}\nby item type {by_item:?}");
	let late = outcomes.iter().filter(|o| !o.listed && o.listed_late).count();
	eprintln!("not listed on arrival but listed after a step away and back (late refresh): {late}");
	failed.len()
}

fn run_sweep(houses: usize, new_names_first: bool, tall: bool, arrival: Arrival, world_clicks: bool) {
	let Some(mut game) = started(tall) else { return };
	let terrain = game.menu.host().client().sim_host.borrow().upgrade().expect("the simulation host").terrain().expect("the map");
	the_sweep_sees_lua_errors(&mut game);
	let picks = pick_buildings(&terrain, houses, new_names_first);
	let mut outcomes = Vec::new();
	for pick in &picks {
		outcomes.extend(sweep_building(&mut game, &terrain, pick, arrival, world_clicks));
	}
	let failures = report(&outcomes);
	assert!(outcomes.len() > houses, "the sweep found only {} containers in {houses} buildings", outcomes.len());
	assert_eq!(failures, 0, "{failures} containers beside the player are missing from the list, do not open or raised an error");
}

/// Buildings of the reduced sweep, in the suite.
const REDUCED_HOUSES: usize = 6;
/// Buildings of the full sweep: the owner's report was about three of five houses.
const FULL_HOUSES: usize = 80;
/// Buildings of the wide sweep, which looks for failures that are rare.
const WIDE_HOUSES: usize = 400;

// ledger: sim.world.container.list.001
#[test]
fn the_reduced_sweep_lists_and_opens_every_container_of_a_few_houses() {
	run_sweep(REDUCED_HOUSES, false, true, Arrival::Placed, false);
}

// ledger: sim.world.container.list.001, sim.world.container.open.001
#[test]
#[ignore = "the full sweep: tens of buildings of every room type, minutes"]
fn the_full_sweep_lists_and_opens_every_container_of_many_houses() {
	run_sweep(FULL_HOUSES, true, true, Arrival::Placed, false);
}

// ledger: sim.world.container.open.001
#[test]
fn a_page_of_the_default_size_reaches_every_container_of_a_few_houses_by_its_wheel() {
	run_sweep(REDUCED_HOUSES, false, false, Arrival::Placed, false);
}

// ledger: sim.world.container.open.001
#[test]
#[ignore = "fails on purpose until the stock is known: the default page overflows on a long list (QUESTIONS sim.world.container.list.003)"]
fn a_page_of_the_default_size_reaches_every_container_of_many_houses_by_its_wheel() {
	run_sweep(FULL_HOUSES, true, false, Arrival::Placed, false);
}

// ledger: sim.world.container.list.001
#[test]
fn a_player_who_walks_to_each_container_of_a_few_houses_gets_the_list_and_opens_it() {
	run_sweep(REDUCED_HOUSES, false, true, Arrival::Walks, false);
}

// ledger: sim.world.container.list.001, sim.world.container.open.001
#[test]
#[ignore = "the full walk: tens of buildings of every room type, minutes"]
fn a_player_who_walks_to_each_container_of_many_houses_gets_the_list_and_opens_it() {
	run_sweep(FULL_HOUSES, true, true, Arrival::Walks, false);
}

// ledger: sim.world.container.list.001
#[test]
#[ignore = "the wide sweep: hundreds of buildings, ten minutes"]
fn four_hundred_houses_list_and_open_every_container() {
	run_sweep(WIDE_HOUSES, true, true, Arrival::Placed, false);
}

// ledger: sim.world.container.open.001
#[test]
#[ignore = "a click on the body of every container of many houses, minutes"]
fn a_click_on_the_body_of_each_container_of_many_houses_in_the_world() {
	run_sweep(FULL_HOUSES, true, true, Arrival::Placed, true);
}
