//! The loot window beside the furniture the owner could not open (BUG-CONTAINER-LIST, 2026-11-17): shelves standing side by side, shelves of one picture
//! and a dresser next to a bed, at squares of the real map. The shipped inventory page lists the containers of the squares round the player by itself
//! (spec/sim/world-containers.md WC4 to WC6), a real click on each container's button opens it, and a real click on the container in the world selects it.
//! The page equals the rule of the spec on every square of a block of the map that has a container beside it.
use std::time::Duration;

use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::logic::camera::HeldDirections;
use pz_camera::logic::offsets::{FollowedPlace, centred_offsets, shown_offsets};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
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

const PROBE: &str = r##"
function PZR_STAND(x, y)
	local p = getSpecificPlayer(0)
	p:setX(x + 0.5) p:setY(y + 0.5)
end
-- what the page lists now, as TYPE@x,y of the parent object, in its order
function PZR_PAGE()
	local out = {}
	for _, b in ipairs(getPlayerLoot(0).backpacks) do
		local parent = b.inventory:getParent()
		local sq = parent and parent:getSquare()
		out[#out + 1] = b.inventory:getType() .. "@" .. (sq and (sq:getX() .. "," .. sq:getY()) or "-")
	end
	return table.concat(out, ";")
end
-- the screen place of the middle of the button of the container of the object on the square x,y (the first one of that type), or "none"
function PZR_BUTTON(x, y, kind)
	for _, b in ipairs(getPlayerLoot(0).backpacks) do
		local parent = b.inventory:getParent()
		local sq = parent and parent:getSquare()
		if sq and sq:getX() == x and sq:getY() == y and b.inventory:getType() == kind then
			return (b:getAbsoluteX() + b:getWidth() / 2) .. " " .. (b:getAbsoluteY() + b:getHeight() / 2)
		end
	end
	return "none"
end
function PZR_SELECTED()
	local box = getPlayerLoot(0).inventory
	local parent = box and box:getParent()
	local sq = parent and parent:getSquare()
	return (box and box:getType() or "nil") .. "@" .. (sq and (sq:getX() .. "," .. sq:getY()) or "-")
end
PZR_CLICKED = "none"
Events.OnObjectLeftMouseButtonUp.Add(function(obj, x, y)
	PZR_CLICKED = (obj and obj.getSpriteName and (obj:getSpriteName() .. "@" .. obj:getSquare():getX() .. "," .. obj:getSquare():getY())) or tostring(obj)
end)
function PZR_ELEMENTS_AT(sx, sy)
	local out = {}
	local ui = UIManager.getUI()
	for i = 0, ui:size() - 1 do
		local e = ui:get(i)
		if e:isVisible() and sx >= e:getAbsoluteX() and sx <= e:getAbsoluteX() + e:getWidth() and sy >= e:getAbsoluteY() and sy <= e:getAbsoluteY() + e:getHeight() then
			out[#out + 1] = tostring(e.Type or e:getClass()) .. "@" .. e:getAbsoluteX() .. "," .. e:getAbsoluteY() .. "," .. e:getWidth() .. "," .. e:getHeight()
		end
	end
	return table.concat(out, " | ")
end
function PZR_SHOW_FLOOR() getPlayerLoot(0):setNewContainer(ISInventoryPage.GetFloorContainer(0)) end
function PZR_PICKED(sx, sy)
	local o = IsoObjectPicker.Instance:ContextPick(sx, sy)
	if not o then return "nothing" end
	return (o:getSpriteName() or "?") .. "@" .. o:getSquare():getX() .. "," .. o:getSquare():getY()
end
-- the rule of the spec (WC4 to WC6) for the player where it stands: the containers of the objects of the squares round it that it can reach
function PZR_RULE()
	local here = getSpecificPlayer(0):getCurrentSquare()
	local out = {}
	for dy = -1, 1 do for dx = -1, 1 do
		local sq = getCell():getGridSquare(here:getX() + dx, here:getY() + dy, here:getZ())
		if sq and (sq == here or here:canReachTo(sq)) then
			local objects = sq:getObjects()
			for i = 0, objects:size() - 1 do
				local o = objects:get(i)
				for n = 0, o:getContainerCount() - 1 do
					out[#out + 1] = o:getContainerByIndex(n):getType() .. "@" .. sq:getX() .. "," .. sq:getY()
				end
			end
		end
	end end
	return out
end
-- the page against the rule on every free square of the block that has a container within one square: the squares that differ
function PZR_SURVEY(x0, y0, x1, y1)
	local p = getSpecificPlayer(0)
	local report, checked = {}, 0
	for y = y0, y1 do for x = x0, x1 do
		local sq = getCell():getGridSquare(x, y, 0)
		if sq and not sq:isSolid() and sq:TreatAsSolidFloor() then
			local near = false
			for dy = -1, 1 do for dx = -1, 1 do
				local n = getCell():getGridSquare(x + dx, y + dy, 0)
				if n then local os = n:getObjects() for i = 0, os:size() - 1 do if os:get(i):getContainerCount() > 0 then near = true end end end
			end end
			if near then
				checked = checked + 1
				p:setX(x + 0.5) p:setY(y + 0.5)
				getPlayerLoot(0):refreshBackpacks()
				local want = table.concat(PZR_RULE(), ";")
				local got = {}
				for _, b in ipairs(getPlayerLoot(0).backpacks) do
					local parent = b.inventory:getParent()
					local psq = parent and parent:getSquare()
					if psq then got[#got + 1] = b.inventory:getType() .. "@" .. psq:getX() .. "," .. psq:getY() end
				end
				if want ~= table.concat(got, ";") then report[#report + 1] = x .. "," .. y .. " rule[" .. want .. "] page[" .. table.concat(got, ";") .. "]" end
			end
		end
	end end
	return checked .. " checked, " .. #report .. " differ " .. table.concat(report, " | ")
end
"##;


static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

struct Game {
	menu: LuaMenu,
	step: u32,
	cache: std::path::PathBuf,
}

impl Game {
	fn camera(&self) -> CameraFrame {
		let at = self.menu.current_game().and_then(|game| game.player_at()).expect("the player has a place");
		let offscreen = (SIZE.0 as i32, SIZE.1 as i32);
		let place = FollowedPlace { x: at.x as f32, y: at.y as f32, z: at.level as f32 };
		let centred = centred_offsets(place, at.level as f32, 0.0, offscreen);
		CameraFrame { mode: CameraMode::Stock, offsets: shown_offsets(centred, (0, 0)), pan: (0, 0), zoom: 1.0, offscreen, ..CameraFrame::default() }
	}
	fn drawn_at(&self, (x, y, z): (f64, f64, f64)) -> (f32, f32) {
		let at = self.menu.current_game().and_then(|game| game.player_at()).expect("the player has a place");
		let camera = Camera::following(FollowedPosition { x: at.x, y: at.y, level: at.level }, 1.0, SIZE.0, SIZE.1);
		let (px, py) = camera.exact_to_pixels(camera.exact_position(x, y, z));
		(px as f32, py as f32)
	}
	fn frames(&mut self, count: u32) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			if self.menu.current_game().and_then(|game| game.player_at()).is_some() {
				let camera = self.camera();
				self.menu.share_camera(&camera);
			}
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput { held: HeldDirections::default(), elapsed: ONE_UPDATE, ..PlayInput::default() });
			}
		}
	}
	fn lua(&self, chunk: &str) {
		self.menu.host().lua().exec(chunk, "=container-list").expect("the chunk runs");
	}
	fn text(&self, expression: &str) -> String {
		let values = self.menu.host().lua().eval(&format!("return tostring({expression})"), "=container-list").expect("runs");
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
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started() -> Option<Game> {
	let Ok(install) = oracle_install() else { return None };
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		return None;
	}
	let cache = std::env::temp_dir().join(format!("pz-container-list-{}-{}", std::process::id(), NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game { menu, step: 0, cache };
	game.play();
	Some(game)
}

/// One place of the map: the squares of the containers the page must list when the player stands on `stand`, as `TYPE@x,y`.
struct Place {
	what: &'static str,
	stand: (i32, i32),
	listed: &'static [&'static str],
}

/// Shelves side by side (two pictures, one picture twice, metal ones, one above the other), two shelves on one square, a dresser beside a bed. The stand
/// squares are the free squares in front of the furniture; the listed containers are the ones of the objects within a step that no wall piece separates
/// from the stand square.
const PLACES: &[Place] = &[
	Place { what: "two shelves side by side", stand: (10680, 9877), listed: &["shelves@10680,9876", "shelves@10681,9876"] },
	Place { what: "two shelves of one picture side by side", stand: (10653, 9390), listed: &["shelves@10653,9389", "shelves@10654,9389"] },
	Place { what: "the same two from the other square", stand: (10654, 9390), listed: &["shelves@10653,9389", "shelves@10654,9389"] },
	Place { what: "two more of one picture", stand: (10656, 9375), listed: &["desk@10655,9374", "shelves@10656,9376", "shelves@10657,9376"] },
	Place { what: "two metal shelves side by side", stand: (10686, 9821), listed: &["metal_shelves@10686,9820", "metal_shelves@10687,9820"] },
	Place { what: "two shelves one above the other", stand: (10695, 9701), listed: &["shelves@10694,9701", "shelves@10694,9702"] },
	Place { what: "two shelves on one square", stand: (10725, 9881), listed: &["shelves@10725,9880", "shelves@10725,9880"] },
	Place { what: "a dresser next to a bed", stand: (10675, 9771), listed: &["dresser@10675,9770"] },
	Place { what: "another dresser next to a bed", stand: (10697, 9380), listed: &["dresser@10697,9379"] },
	Place { what: "a third dresser next to a bed", stand: (10697, 9795), listed: &["dresser@10696,9795"] },
];

fn started_with_the_pages() -> Option<Game> {
	let game = started()?;
	game.lua(PROBE);
	game.lua("if not getPlayerLoot(0) then createPlayerData(0) end if ISCharacterInfoWindow.instance then ISCharacterInfoWindow.instance:setVisible(false) end local page = getPlayerLoot(0) page:setVisible(true) page:setPinned()");
	Some(game)
}

fn stand_at(game: &mut Game, (x, y): (i32, i32)) {
	game.lua(&format!("PZR_STAND({x}, {y})"));
	// the player's first move puts the chunk window round it, and the page notices the new square by itself
	for _ in 0..12 {
		game.frames(30);
		if game.text(&format!("getCell():getGridSquare({x}, {y}, 0) ~= nil and getCell():getGridSquare({x}, {y}, 0):getObjects():size() > 1")) == "true" {
			break;
		}
	}
	game.frames(30);
	// the page refreshes itself when the player's square changes: with the squares round it loaded, a step to the next square and back is such a change
	game.lua(&format!("PZR_STAND({}, {})", x + 1, y));
	game.frames(30);
	game.lua(&format!("PZR_STAND({x}, {y})"));
	game.frames(30);
}

/// The place a text names: `x y`.
fn pair(text: &str) -> (f32, f32) {
	let (x, y) = text.split_once(' ').expect("two numbers");
	(x.parse().expect("a number"), y.parse().expect("a number"))
}

fn press(game: &mut Game, at: (f32, f32)) {
	game.menu.host().with_input(|input| input.move_pointer(at.0, at.1));
	game.frames(2);
	game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
	game.frames(3);
	game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
	game.frames(5);
}

// ledger: sim.world.container.list.001
#[test]
fn the_shipped_page_lists_the_shelves_and_dressers_beside_the_player_and_each_button_opens_its_container() {
	let Some(mut game) = started_with_the_pages() else { return };
	let mut wrong = Vec::new();
	for place in PLACES {
		stand_at(&mut game, place.stand);
		let page = game.text("PZR_PAGE()");
		let mut listed: Vec<&str> = page.split(';').filter(|entry| !entry.starts_with("floor")).collect();
		let mut expected: Vec<&str> = place.listed.to_vec();
		listed.sort_unstable();
		expected.sort_unstable();
		if listed != expected {
			wrong.push(format!("{} (stand {:?}): the page lists {page}, expected {:?}", place.what, place.stand, place.listed));
			continue;
		}
		for container in place.listed {
			let (kind, square) = container.split_once('@').expect("a place");
			let (x, y) = square.split_once(',').expect("two numbers");
			game.lua("PZR_SHOW_FLOOR()");
			game.frames(3);
			let button = game.text(&format!("PZR_BUTTON({x}, {y}, '{kind}')"));
			if button == "none" {
				wrong.push(format!("{}: no button for {container}", place.what));
				continue;
			}
			press(&mut game, pair(&button));
			let selected = game.text("PZR_SELECTED()");
			if selected != *container {
				wrong.push(format!("{}: the button of {container} selected {selected}", place.what));
			}
		}
	}
	assert!(wrong.is_empty(), "{} places differ:\n{}", wrong.len(), wrong.join("\n"));
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// Updates between two clicks at one place: longer than the double-click time.
const DOUBLE_CLICK_GAP: u32 = 60;

/// The heights above the floor, in levels, of the points of a container's square the pointer is put on: the body of the furniture.
const BODY_HEIGHTS: [f64; 3] = [0.2, 0.3, 0.4];

// ledger: sim.world.container.open.001
#[test]
fn a_click_on_the_shelves_and_the_dressers_beside_the_player_selects_their_container() {
	let Some(mut game) = started_with_the_pages() else { return };
	let mut wrong = Vec::new();
	for place in PLACES {
		stand_at(&mut game, place.stand);
		for container in place.listed.iter().filter(|container| !container.starts_with("desk")) {
			let (_, square) = container.split_once('@').expect("a place");
			let (x, y) = square.split_once(',').expect("two numbers");
			let (x, y): (i32, i32) = (x.parse().expect("x"), y.parse().expect("y"));
			game.lua("PZR_SHOW_FLOOR()");
			// a second press within the double-click time at the same place is a double click, which opens nothing (WC12)
			game.frames(DOUBLE_CLICK_GAP);
			let hit = BODY_HEIGHTS.iter().find_map(|&height| {
				let point = game.drawn_at((f64::from(x) + 0.5, f64::from(y) + 0.5, height));
				let picked = game.text(&format!("PZR_PICKED({}, {})", point.0, point.1));
				(picked.starts_with("furniture") && picked.ends_with(&format!("@{x},{y}"))).then_some(point)
			});
			let Some(point) = hit else {
				wrong.push(format!("{}: nothing of {container} is under the pointer on its body", place.what));
				continue;
			};
			game.lua("PZR_CLICKED = 'none'");
			press(&mut game, point);
			let selected = game.text("PZR_SELECTED()");
			if selected != *container {
				wrong.push(format!("{}: a click on {container} at {point:?} selected {selected}; the click event got {}; interface there: {}", place.what, game.text("PZR_CLICKED"), game.text(&format!("PZR_ELEMENTS_AT({}, {})", point.0, point.1))));
			}
		}
	}
	assert!(wrong.is_empty(), "{} clicks differ:\n{}", wrong.len(), wrong.join("\n"));
	assert!(game.menu.callback_errors().is_empty(), "{:?}", game.menu.callback_errors());
}

/// A block of the map near the start, two blocks of houses and shops: 40 by 40 squares each.
const BLOCKS: [(i32, i32); 4] = [(10640, 9370), (10680, 9370), (10675, 9760), (10675, 9840)];

// ledger: sim.world.container.list.001
#[test]
fn the_page_lists_what_the_rule_gives_on_every_free_square_beside_a_container_of_four_blocks() {
	let Some(mut game) = started_with_the_pages() else { return };
	for (x0, y0) in BLOCKS {
		stand_at(&mut game, (x0 + 10, y0 + 10));
		let report = game.text(&format!("PZR_SURVEY({x0}, {y0}, {}, {})", x0 + 40, y0 + 40));
		eprintln!("block {x0},{y0}: {report}");
		assert!(report.contains(" 0 differ"), "block {x0},{y0}: {report}");
		let checked: u32 = report.split_whitespace().next().and_then(|count| count.parse().ok()).expect("a count");
		assert!(checked > 50, "block {x0},{y0}: only {checked} squares had a container beside them");
	}
}



