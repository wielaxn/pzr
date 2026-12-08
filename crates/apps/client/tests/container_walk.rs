//! The container walk (BUG-CONTAINER-LIST-2, 2026-11-21, after the owner recorded the failure): the same checks as `container_sweep.rs`, but the player WALKS by held keys across
//! squares and rooms in a 2560 by 1440 window with the default loot page, opens several containers in a row, leaves and comes back.
//! (first lines of the sweep, kept for its helpers) The container sweep: the owner found that in real play about three of every five houses hold a container that cannot be
//! opened and is missing from the list beside the inventory. This sweep stands the played character beside every container of the buildings of many
//! places of the real map, with the loot the game fills itself when its squares load (no hand-made furniture), and for each container records whether the
//! shipped inventory page lists it, whether a real click on its button opens it, what the shipped Lua raised, and what lies inside. A failure is grouped
//! by its cause (the error text, the container kind, the item types inside, whether the page was late).
//!
//! The reduced sweeps (a few buildings) run in the suite; the full, the wide and the world-click ones are `-- --ignored`.
use std::time::Duration;

use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::logic::offsets::{FollowedPlace, centred_offsets, shown_offsets};
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_camera::logic::camera::HeldDirections;
use pz_camera::logic::actions::HeldGaitKeys;
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;
use pz_world::{BuildingId, SharedTerrain, SquarePos};

#[path = "common/world_slots.rs"]
mod world_slots;
use world_slots::{WorldSlot, WorldSlots};

const SIZE: (u32, u32) = (2560, 1440);
const FRAME_MS: f64 = 1000.0 / 60.0;
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The height the tall sweep gives the loot page, as a player does by dragging its corner: the buttons of a long list (a kitchen lists ten or more) all fit.
const PAGE_HEIGHT: u32 = 700;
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
	held: HeldDirections,
	gait: HeldGaitKeys,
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
	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			if let Some(camera) = self.camera() {
				self.menu.share_camera(&camera);
			}
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput { held: self.held, gait: self.gait, elapsed: ONE_UPDATE, ..PlayInput::default() });
			}
		}
	}
	/// The keys held while the frames run.
	fn hold(&mut self, held: HeldDirections, gait: HeldGaitKeys) {
		self.held = held;
		self.gait = gait;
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
	/// What the Lua raised since `marks`, as text, apart from the clock events' errors (a day or an hour passing is not the container's doing: they are told on the terminal); the listeners' texts are the first ones the game keeps, a count stands for the rest.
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
	let mut game = Game { held: HeldDirections::default(), gait: HeldGaitKeys::default(), menu, step: 0, cache, _world_slot: world_slot };
	game.play();
	game.lua(&format!("PZR_PAGE_HEIGHT = {}", if tall { PAGE_HEIGHT.to_string() } else { "nil".to_owned() }));
	game.lua(SWEEP);
	eprintln!("loot page before: {}", game.text("getPlayerLoot(0) and (getPlayerLoot(0):getAbsoluteX() .. ',' .. getPlayerLoot(0):getAbsoluteY() .. ' ' .. getPlayerLoot(0):getWidth() .. 'x' .. getPlayerLoot(0):getHeight() .. ' visible ' .. tostring(getPlayerLoot(0):isVisible()))"));
	game.lua("if not getPlayerLoot(0) then createPlayerData(0) end if ISCharacterInfoWindow.instance then ISCharacterInfoWindow.instance:setVisible(false) end local page = getPlayerLoot(0) page:setVisible(true) page:setPinned() if PZR_PAGE_HEIGHT then page:setHeight(PZR_PAGE_HEIGHT) if page.onResize then page:onResize() end page:setX(0) end");
	eprintln!("loot page after: {}", game.text("getPlayerLoot(0):getAbsoluteX() .. ',' .. getPlayerLoot(0):getAbsoluteY() .. ' ' .. getPlayerLoot(0):getWidth() .. 'x' .. getPlayerLoot(0):getHeight()"));
	Some(game)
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

fn simulation_terrain(game: &Game) -> SharedTerrain {
	game.menu.host().client().sim_host.borrow().upgrade().expect("the simulation host").terrain().expect("the map")
}

const WALK_LUA: &str = r##"
-- a walk over free squares from the player's square to x,y,z by steps between squares that are not blocked: "x,y;x,y;..." (the start left out) or "none"
function PZR_PATH(tx, ty, z)
	local p = getSpecificPlayer(0)
	local start = p:getCurrentSquare()
	if not start then return "none" end
	local key = function(x, y) return x .. "," .. y end
	local came, queue, head = { [key(start:getX(), start:getY())] = false }, { { start:getX(), start:getY() } }, 1
	local steps = { {1, 0}, {-1, 0}, {0, 1}, {0, -1} }
	while head <= #queue do
		local cx, cy = queue[head][1], queue[head][2]
		head = head + 1
		if cx == tx and cy == ty then break end
		local here = getCell():getGridSquare(cx, cy, z)
		for _, d in ipairs(steps) do
			local nx, ny = cx + d[1], cy + d[2]
			local k = key(nx, ny)
			local n = getCell():getGridSquare(nx, ny, z)
			if came[k] == nil and n and here and not n:isSolid() and n:TreatAsSolidFloor() and not here:isBlockedTo(n) and math.abs(nx - start:getX()) < 40 and math.abs(ny - start:getY()) < 40 then
				came[k] = key(cx, cy)
				queue[#queue + 1] = { nx, ny }
			end
		end
	end
	if came[key(tx, ty)] == nil then return "none" end
	local out, k = {}, key(tx, ty)
	while came[k] do table.insert(out, 1, k) k = came[k] end
	return table.concat(out, ";")
end
-- the player's square, the page's list and the rule's list (the containers of the objects of the nine squares round the player's square that it can reach)
function PZR_SIG()
	local p = getSpecificPlayer(0)
	local here = p:getCurrentSquare()
	if not here then return "nil||" end
	local page = {}
	for _, b in ipairs(getPlayerLoot(0).backpacks) do
		local parent = b.inventory:getParent()
		local sq = parent and parent:getSquare()
		if sq then page[#page + 1] = b.inventory:getType() .. "@" .. sq:getX() .. "," .. sq:getY() end
	end
	local rule = {}
	for dy = -1, 1 do for dx = -1, 1 do
		local sq = getCell():getGridSquare(here:getX() + dx, here:getY() + dy, here:getZ())
		if sq and (sq == here or here:canReachTo(sq)) then
			local objects = sq:getObjects()
			for i = 0, objects:size() - 1 do
				local o = objects:get(i)
				for n = 0, o:getContainerCount() - 1 do rule[#rule + 1] = o:getContainerByIndex(n):getType() .. "@" .. sq:getX() .. "," .. sq:getY() end
			end
		end
	end end
	return here:getX() .. "," .. here:getY() .. "," .. here:getZ() .. "|" .. table.concat(page, ";") .. "|" .. table.concat(rule, ";") .. "|" .. math.floor(p:getX()) .. "," .. math.floor(p:getY())
end
function PZR_FLOOR(x, y, z)
	local sq = getCell():getGridSquare(x, y, z)
	local o = sq and sq:getObjects():size() > 0 and sq:getObjects():get(0)
	return o and o.getSpriteName and o:getSpriteName() or "?"
end
function PZR_AT_STAND(i)
	local c, s = getSpecificPlayer(0):getCurrentSquare(), PZR_TARGETS[i].stand
	return tostring(c ~= nil and c:getX() == s:getX() and c:getY() == s:getY() and c:getZ() == s:getZ())
end
function PZR_POS() local p = getSpecificPlayer(0) return p:getX() .. " " .. p:getY() end
function PZR_FACING() local p = getSpecificPlayer(0) return tostring(p:getDir()) end
function PZR_OPEN_TYPE() local b = getPlayerLoot(0).inventory local parent = b and b:getParent() local sq = parent and parent:getSquare() return (b and b:getType() or "nil") .. "@" .. (sq and (sq:getX() .. "," .. sq:getY()) or "-") end
"##;

/// What the walk saw go wrong: the page's list was not the rule's for a player that had stood on one square for a while.
#[derive(Debug, Clone)]
struct StaleList {
	frame: u32,
	square: String,
	page: String,
	rule: String,
	open: String,
	facing: String,
	context: String,
	/// The last updates before it: frame, the place of the player, the signature.
	trail: Vec<String>,
	/// How many updates the page stayed wrong on that square (0 while it still is).
	lasted: u32,
	cleared_by: String,
	/// Every tenth update after it was found, for as long as it lasted.
	after: Vec<String>,
}

/// How many updates before a stale list are kept to be told.
const TRAIL_UPDATES: usize = 60;
/// Updates kept after a stale list was found, so that its end is told too.
const TRAIL_AFTER: usize = 260;
/// Updates on one square before the page's list is compared with the rule's.
const SETTLE_UPDATES: u32 = 8;
/// Updates a walk between two squares may take.
const STEP_LIMIT: u32 = 240;
/// How near the middle of a square, in squares, a walker is when it has got there.
const NEAR_CENTRE: f64 = 0.25;

/// Watches the page against the rule at every update of a walk.
struct Watch {
	square: String,
	updates_there: u32,
	reported: bool,
	off_square_updates: u32,
	open_since: Option<(usize, u32)>,
	found: Vec<StaleList>,
	context: String,
	trail: std::collections::VecDeque<String>,
}

impl Watch {
	fn new() -> Watch {
		Watch { square: String::new(), updates_there: 0, reported: false, off_square_updates: 0, open_since: None, found: Vec::new(), context: String::new(), trail: std::collections::VecDeque::new() }
	}
	fn look(&mut self, game: &Game) {
		let signature = game.text("PZR_SIG()");
		self.trail.push_back(format!("f{} pos {} {signature}", game.step, game.text("PZR_POS()")));
		if self.trail.len() > TRAIL_UPDATES {
			self.trail.pop_front();
		}
		let mut parts = signature.split('|');
		let (square, page, rule) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
		let floor_square = parts.next().unwrap_or("");
		let current_xy = square.rsplit_once(',').map(|(xy, _)| xy).unwrap_or("");
		if current_xy == floor_square {
			self.off_square_updates = 0;
		} else {
			self.off_square_updates += 1;
			if self.off_square_updates == SETTLE_UPDATES {
				self.found.push(StaleList {
					frame: game.step,
					square: square.to_owned(),
					page: format!("the player's place is on {floor_square}"),
					rule: String::new(),
					open: game.text("PZR_OPEN_TYPE()"),
					facing: game.text("PZR_FACING()"),
					context: format!("its current square is not the square of its place for {SETTLE_UPDATES} updates; {}", self.context),
					trail: self.trail.iter().cloned().collect(),
					lasted: 0,
					cleared_by: String::new(),
					after: Vec::new(),
				});
			}
		}
		if square != self.square {
			self.square = square.to_owned();
			self.updates_there = 0;
			self.reported = false;
		}
		self.updates_there += 1;
		if self.updates_there >= SETTLE_UPDATES && page != rule && !self.reported {
			self.reported = true;
			self.found.push(StaleList {
				frame: game.step,
				square: square.to_owned(),
				page: page.to_owned(),
				rule: rule.to_owned(),
				open: game.text("PZR_OPEN_TYPE()"),
				facing: game.text("PZR_FACING()"),
				context: self.context.clone(),
				trail: self.trail.iter().cloned().collect(),
				lasted: 0,
				cleared_by: String::new(),
				after: Vec::new(),
			});
			self.open_since = Some((self.found.len() - 1, game.step));
		}
		if let Some((index, since)) = self.open_since {
			if (game.step - since) % 10 == 0 && self.found[index].after.len() < TRAIL_AFTER / 10 {
				let line = self.trail.back().cloned().unwrap_or_default();
				self.found[index].after.push(line);
			}
			let moved = square != self.found[index].square;
			if page == rule || moved {
				self.found[index].lasted = game.step - since;
				self.found[index].cleared_by = if page == rule { "the page caught up".to_owned() } else { "the player left the square".to_owned() };
				self.open_since = None;
			}
		}
	}
}

/// The keys to hold to walk towards a place: the screen direction of the way from the player (the world's east is down-right on the screen, south down-left).
fn keys_towards(dx: f64, dy: f64) -> HeldDirections {
	let (screen_right, screen_down) = (dx - dy, dx + dy);
	let dead = 0.12;
	HeldDirections { right: screen_right > dead, left: screen_right < -dead, down: screen_down > dead, up: screen_down < -dead }
}

fn position(game: &Game) -> (f64, f64) {
	let text = game.text("PZR_POS()");
	let (x, y) = text.split_once(' ').expect("two numbers");
	(x.parse().expect("x"), y.parse().expect("y"))
}

/// Walks to the middle of the square by held keys, one update at a time, looking at the page at each; false when it did not get there.
fn walk_to_square(game: &mut Game, watch: &mut Watch, (sx, sy): (i32, i32), gait: HeldGaitKeys, near: f64) -> bool {
	let target = (f64::from(sx) + 0.5, f64::from(sy) + 0.5);
	for _ in 0..STEP_LIMIT {
		let (px, py) = position(game);
		let (dx, dy) = (target.0 - px, target.1 - py);
		if dx.abs() < near && dy.abs() < near {
			game.hold(HeldDirections::default(), HeldGaitKeys::default());
			return true;
		}
		game.hold(keys_towards(dx, dy), gait);
		game.frames(1);
		watch.look(game);
	}
	game.hold(HeldDirections::default(), HeldGaitKeys::default());
	false
}

/// Walks along the squares of a path; false when a step did not get there.
fn walk_path(game: &mut Game, watch: &mut Watch, path: &str, gait: HeldGaitKeys, near: f64) -> bool {
	for square in path.split(';').filter(|s| !s.is_empty()) {
		let (x, y) = square.split_once(',').expect("two numbers");
		if !walk_to_square(game, watch, (x.parse().expect("x"), y.parse().expect("y")), gait, near) {
			return false;
		}
	}
	true
}

/// Stands still for `updates` updates, looking at the page.
fn stand(game: &mut Game, watch: &mut Watch, updates: u32) {
	for _ in 0..updates {
		game.frames(1);
		watch.look(game);
	}
}

/// One visit to a container in a tour.
#[derive(Debug, Clone)]
struct Visit {
	round: u32,
	number: usize,
	container: String,
	previous: String,
	arrived_by_walking: bool,
	at_stand: bool,
	listed: bool,
	in_view: bool,
	opens: bool,
	list_there: String,
	facing: String,
	raised: Vec<String>,
}

impl Visit {
	fn failed(&self) -> bool {
		!self.raised.is_empty() || (self.at_stand && (!self.listed || (self.in_view && !self.opens)))
	}
}

/// Walks a building's containers in the order given, `rounds` times over (the second round the other way), opening each by a real click on its button and keeping the page
/// open between them.
fn tour(game: &mut Game, terrain: &SharedTerrain, pick: &Pick, gait: HeldGaitKeys, near: f64, rounds: u32) -> (Vec<Visit>, Vec<StaleList>) {
	let (x0, y0, x1, y1) = pick.bounds;
	arrive_at(game, ((x0 + x1) / 2, (y0 + y1) / 2), pick.levels.0.max(0));
	let scan = game.text(&format!("PZR_SCAN({}, {}, {}, {}, {}, {})", x0 - 1, y0 - 1, x1 + 1, y1 + 1, pick.levels.0, pick.levels.1));
	let count: usize = scan.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
	let inside: Vec<usize> = (1..=count)
		.filter(|&i| {
			let info = game.text(&format!("PZR_INFO({i})"));
			let cells: Vec<&str> = info.split('|').collect();
			let at = (cells[2].parse().unwrap_or(0), cells[3].parse().unwrap_or(0), cells[4].parse().unwrap_or(0));
			room_of(terrain, at.0, at.1, at.2).is_some_and(|(_, building)| building == pick.id)
		})
		.collect();
	let mut visits = Vec::new();
	let mut watch = Watch::new();
	let Some(&first) = inside.first() else { return (visits, watch.found) };
	game.lua(&format!("PZR_GO({first})"));
	game.frames(FRAMES_TO_LOAD);
	let mut previous = String::from("start");
	for round in 1..=rounds {
		let order: Vec<usize> = if round % 2 == 1 { inside.clone() } else { inside.iter().rev().copied().collect() };
		for (number, &i) in order.iter().enumerate() {
			let info = game.text(&format!("PZR_INFO({i})"));
			let cells: Vec<&str> = info.split('|').collect();
			let container = format!("{}@{},{}", cells[0], cells[2], cells[3]);
			let (tx, ty, tz) = (cells[5].to_owned(), cells[6].to_owned(), cells[7].to_owned());
			let marks = game.error_marks();
			watch.context = format!("round {round} visit {number} to {container} after {previous}");
			let path = game.text(&format!("PZR_PATH({tx}, {ty}, {tz})"));
			let walked = path != "none" && walk_path(game, &mut watch, &path, gait, near);
			if !walked {
				game.lua(&format!("PZR_GO({i})"));
			}
			stand(game, &mut watch, FRAMES_AFTER_ARRIVAL + 4);
			let listed = game.text(&format!("PZR_LISTED({i})")) == "yes";
			let in_view = game.text(&format!("PZR_IN_VIEW({i})")) == "yes";
			let mut opens = false;
			if listed && in_view {
				let button = game.text(&format!("PZR_BUTTON_OF({i})"));
				game.press(pair(&button));
				opens = game.text(&format!("PZR_OPEN_IS({i})")) == "true";
			}
			visits.push(Visit {
				round,
				number,
				container: container.clone(),
				previous: previous.clone(),
				arrived_by_walking: walked,
				at_stand: game.text(&format!("PZR_AT_STAND({i})")) == "true",
				listed,
				in_view,
				opens,
				list_there: game.text("PZR_SIG()"),
				facing: game.text("PZR_FACING()"),
				raised: game.errors_since(marks),
			});
			previous = container;
		}
	}
	(visits, watch.found)
}

fn report_tour(label: &str, visits: &[Visit], stale: &[StaleList]) -> usize {
	let failed: Vec<&Visit> = visits.iter().filter(|v| v.failed()).collect();
	let walked = visits.iter().filter(|v| v.arrived_by_walking).count();
	eprintln!("{label}: {} visits ({walked} by a walk), {} failed, {} stale lists", visits.len(), failed.len(), stale.len());
	for v in &failed {
		eprintln!("FAIL {label} round {} visit {} {} after {}: listed {} in view {} opens {} facing {} [{}] raised {:?}", v.round, v.number, v.container, v.previous, v.listed, v.in_view, v.opens, v.facing, v.list_there, v.raised);
	}
	for s in stale {
		for line in &s.trail {
			eprintln!("TRAIL {line}");
		}
		for line in &s.after {
			eprintln!("AFTER {line}");
		}
		eprintln!("STALE {label} frame {} on {}: page [{}] rule [{}] open {} facing {} ({}); lasted {} updates before {}", s.frame, s.square, s.page, s.rule, s.open, s.facing, s.context, s.lasted, s.cleared_by);
	}
	failed.len() + stale.len()
}

fn load_walk_helpers(game: &Game) {
	game.lua(WALK_LUA);
}

// ledger: sim.world.container.list.001
#[test]
#[ignore = "fails on purpose until the stock is known: the page leaves a stale list after a quick return to a square (QUESTIONS sim.world.container.list.005); walks real houses by held keys in a 2560 by 1440 window, minutes"]
fn walking_by_keys_through_houses_lists_and_opens_every_container_in_every_round() {
	let Some(mut game) = started(false) else { return };
	load_walk_helpers(&game);
	game.lua(REFRESH_WATCH_LUA);
	game.lua("PZR_WATCH_REFRESH()");
	let terrain = simulation_terrain(&game);
	let mut problems = 0;
	let wanted = std::env::var("PZR_BUILDINGS").ok().and_then(|n| n.parse().ok()).unwrap_or(12);
	let mut picks = pick_buildings(&terrain, wanted, true);
	if let Some(only) = std::env::var("PZR_ONLY_BUILDING").ok().and_then(|id| id.parse::<u32>().ok()) {
		picks.retain(|pick| pick.id.0 >= only);
	}
	let run = HeldGaitKeys { run: true, run_pressed: true, ..HeldGaitKeys::default() };
	let sprint = HeldGaitKeys { sprint: true, sprint_pressed: true, ..HeldGaitKeys::default() };
	let only_config = std::env::var("PZR_CONFIG").ok();
	for (label, gait, near) in [("walk to the middle", HeldGaitKeys::default(), NEAR_CENTRE), ("walk to the edge", HeldGaitKeys::default(), 0.5), ("run to the edge", run, 0.5), ("sprint to the edge", sprint, 0.5)] {
		if only_config.as_deref().is_some_and(|only| only != label) {
			continue;
		}
		for pick in &picks {
			let (visits, stale) = tour(&mut game, &terrain, pick, gait, near, 2);
			problems += report_tour(&format!("{label}, building {:?}", pick.id), &visits, &stale);
		}
	}
	assert_eq!(problems, 0, "{problems} visits or stretches of a walk went wrong");
}

/// Buildings and rounds of the walk in the suite: walks to the middle of the square, as a careful player does.
const WALK_HOUSES_IN_THE_SUITE: usize = 4;

// ledger: sim.world.container.list.001
#[test]
fn a_player_who_walks_by_keys_to_the_middle_of_the_squares_of_a_few_houses_gets_the_list_and_opens_every_container() {
	let Some(mut game) = started(false) else { return };
	load_walk_helpers(&game);
	let terrain = simulation_terrain(&game);
	let mut problems = 0;
	for pick in pick_buildings(&terrain, WALK_HOUSES_IN_THE_SUITE, false) {
		let (visits, stale) = tour(&mut game, &terrain, &pick, HeldGaitKeys::default(), NEAR_CENTRE, 1);
		problems += report_tour(&format!("building {:?}", pick.id), &visits, &stale);
	}
	assert_eq!(problems, 0, "{problems} visits or stretches of a walk went wrong");
}

const REFRESH_WATCH_LUA: &str = r##"
PZR_REFRESHES = {}
function PZR_WATCH_REFRESH()
	local page = getPlayerLoot(0)
	local original = page.refreshBackpacks
	page.refreshBackpacks = function(self, ...)
		PZR_REFRESHES[#PZR_REFRESHES + 1] = getTimestampMs()
		return original(self, ...)
	end
end
function PZR_REFRESH_COUNT() return #PZR_REFRESHES end
function PZR_LAST_REFRESH() return PZR_REFRESHES[#PZR_REFRESHES] or -1 end
"##;

/// The place of the failure the walk found: the shelves at (488, 9319..9321) on the first floor of the building at (484 to 498, 9315 to 9325).
const SHELF_COLUMN: (i32, i32, i32) = (488, 9320, 1);

// ledger: sim.world.container.list.001
#[test]
fn a_step_to_the_next_square_and_back_leaves_the_right_list_once_the_page_has_ticked() {
	let Some(mut game) = started(false) else { return };
	load_walk_helpers(&game);
	game.lua(REFRESH_WATCH_LUA);
	arrive_at(&mut game, (SHELF_COLUMN.0, SHELF_COLUMN.1), SHELF_COLUMN.2);
	game.lua("PZR_WATCH_REFRESH()");
	let (x, y, z) = SHELF_COLUMN;
	let mut wrong = Vec::new();
	for updates_away in 1..=14u32 {
		// settle on the square (x, y), then be on the next square for `updates_away` updates, then come back
		game.lua(&format!("PZR_STAND({x}, {y}, {z})"));
		game.frames(40);
		game.lua(&format!("PZR_STAND({x}, {}, {z})", y - 1));
		game.frames(updates_away);
		game.lua(&format!("PZR_STAND({x}, {y}, {z})"));
		let mut updates_until_right = None;
		for update in 1..=90u32 {
			game.frames(1);
			let signature = game.text("PZR_SIG()");
			let mut parts = signature.split('|');
			let (_, page, rule) = (parts.next(), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
			if page == rule && updates_until_right.is_none() {
				updates_until_right = Some(update);
			}
		}
		eprintln!("away {updates_away} updates: back on the first square, the page was right after {updates_until_right:?} updates");
		let signature = game.text("PZR_SIG()");
		let mut parts = signature.split('|');
		let (_, page, rule) = (parts.next(), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
		eprintln!("away {updates_away} updates: refreshes {} (last at {} ms) page [{page}] rule [{rule}]", game.text("PZR_REFRESH_COUNT()"), game.text("PZR_LAST_REFRESH()"));
		if page != rule {
			wrong.push(updates_away);
		}
	}
	assert!(wrong.is_empty(), "the page kept the list of the other square after a stay of {wrong:?} updates there");
}

// ledger: sim.world.container.list.001
#[test]
#[ignore = "fails on purpose until the stock is known: the page leaves a stale list after a square change and a turn in one tick and a return to the first square (QUESTIONS sim.world.container.list.005)"]
fn a_square_change_that_comes_with_a_change_of_facing_and_is_undone_before_the_next_tick_leaves_the_list_stale() {
	let Some(mut game) = started(false) else { return };
	load_walk_helpers(&game);
	let (x, y, z) = SHELF_COLUMN;
	arrive_at(&mut game, (x, y), z);
	game.lua("PZR_UPDATES = {} local page = getPlayerLoot(0) local original = page.update page.update = function(self, ...) PZR_UPDATES[#PZR_UPDATES + 1] = getTimestampMs() return original(self, ...) end");
	let keys = [
		("no key", HeldDirections::default()),
		("up", HeldDirections { up: true, ..HeldDirections::default() }),
		("down", HeldDirections { down: true, ..HeldDirections::default() }),
		("left", HeldDirections { left: true, ..HeldDirections::default() }),
		("right", HeldDirections { right: true, ..HeldDirections::default() }),
	];
	let ticks = |game: &Game| -> usize { game.text("#PZR_UPDATES").parse().unwrap_or(0) };
	let mut rows = Vec::new();
	for (label, held) in keys {
		for delay in 0..6u32 {
			game.lua(&format!("PZR_STAND({x}, {y}, {z})"));
			game.frames(40);
			// the page's tick has just run: begin
			let seen = ticks(&game);
			while ticks(&game) == seen {
				game.frames(1);
			}
			game.frames(delay);
			// to the next square, with a key held for one update (the player turns), before the next tick
			game.lua(&format!("PZR_STAND({x}, {}, {z})", y - 1));
			game.hold(held, HeldGaitKeys::default());
			game.frames(1);
			game.hold(HeldDirections::default(), HeldGaitKeys::default());
			let dir_then = game.text("getSpecificPlayer(0):getDir()");
			let seen = ticks(&game);
			while ticks(&game) == seen {
				game.frames(1);
			}
			let changed_dir = game.text("getPlayerLoot(0).lastDir");
			game.lua(&format!("PZR_STAND({x}, {y}, {z})"));
			let mut right_after = None;
			for update in 1..=120u32 {
				game.frames(1);
				let signature = game.text("PZR_SIG()");
				let mut parts = signature.split('|');
				let (_, page, rule) = (parts.next(), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
				if page == rule {
					right_after = Some(update);
					break;
				}
			}
			let at_the_end = game.text("getSpecificPlayer(0):getCurrentSquare():getX() .. ',' .. getSpecificPlayer(0):getCurrentSquare():getY() .. ' page.lastSquare ' .. getPlayerLoot(0).lastSquare:getX() .. ',' .. getPlayerLoot(0).lastSquare:getY()");
			rows.push((label, delay, dir_then, format!("{changed_dir}, the player on {at_the_end}"), right_after));
		}
	}
	for (label, delay, dir_then, last_dir, right_after) in &rows {
		eprintln!("key {label}, {delay} updates after a tick: facing {dir_then}, page.lastDir {last_dir}: the page was right again after {right_after:?} updates");
	}
	let stale = rows.iter().filter(|row| row.4.is_none()).count();
	assert_eq!(stale, 0, "{stale} of {} tries left the list wrong for 120 updates", rows.len());
}

