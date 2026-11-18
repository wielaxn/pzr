//! The object under the pointer at every zoom of the camera, in a live game over the real map (spec/render/camera.md K10, Z9, P2; sim/world-interaction.md WI31,
//! WI34): the host is given the camera the window runs (the offsets of the follow and of a pan, the reported zoom), and a container, a door, a window and a floor item
//! are picked at the screen point the renderer's own projection draws them at. The expected point comes from `pz_render_shared::projection::Camera`, not from
//! the interface's conversion, so a host that answers for a camera of another zoom picks the wrong object here.

use std::time::Duration;

use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::logic::camera::HeldDirections;
use pz_camera::logic::offsets::{FollowedPlace, centred_offsets, shown_offsets};
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The zoom levels of the built-in list, the fractions a window wider than at load reports (Z9) and one between two levels on its way.
const ZOOMS: [f32; 13] = [2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5, 0.25, 0.6667, 0.8333, 1.37];
/// Heights above the floor, in levels, of the points of the container's square the pointer is put on.
const CONTAINER_HEIGHTS: [f64; 3] = [0.2, 0.3, 0.4];
/// A pan the aim puts on the picture, in units.
const PAN: (i32, i32) = (96, -64);
/// A pixel of tolerance for the place of a screen point the two projections give: the picture's offsets are cut to whole units.
const PIXEL: f32 = 1.5;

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

/// The objects the trials pick: the nearest container, window and door of the player's building and a floor item.
const SETUP_LUA: &str = r#"
function PZR_STAND(x, y)
	local p = getSpecificPlayer(0)
	p:setX(x) p:setY(y)
end
local function find(test)
	local p = getSpecificPlayer(0)
	local px, py = math.floor(p:getX()), math.floor(p:getY())
	for r = 0, 12 do
		for dx = -r, r do
			for dy = -r, r do
				if math.max(math.abs(dx), math.abs(dy)) == r then
					local sq = getCell():getGridSquare(px + dx, py + dy, 0)
					if sq then
						local objects = sq:getObjects()
						for i = 0, objects:size() - 1 do
							if test(objects:get(i)) then return objects:get(i) end
						end
					end
				end
			end
		end
	end
end
function PZR_FIND_BOX() return find(function(o) return o:getContainerCount() > 0 and (o:getContainer():getType() == 'fridge' or o:getContainer():getType() == 'counter' or o:getContainer():getType() == 'wardrobe') end) end
function PZR_FIND_WINDOW() return find(function(o) return instanceof(o, 'IsoWindow') end) end
function PZR_DOOR()
	local objs = getCell():getGridSquare(10722, 10275, 0):getObjects()
	for i = 0, objs:size() - 1 do
		if instanceof(objs:get(i), "IsoDoor") then return objs:get(i) end
	end
end
function PZR_PICKED(sx, sy)
	local o = IsoObjectPicker.Instance:ContextPick(sx, sy)
	if not o then return 'nothing' end
	local kind = instanceof(o, 'IsoWindow') and 'window' or instanceof(o, 'IsoDoor') and 'door' or (o:getContainerCount() > 0 and 'container') or 'other'
	return kind .. ' ' .. o:getSquare():getX() .. ',' .. o:getSquare():getY()
end
function PZR_PICKED_DOOR(sx, sy)
	local o = IsoObjectPicker.Instance:PickDoor(sx, sy, true)
	return o and instanceof(o, 'IsoDoor') and 'door' or 'nothing'
end
function PZR_FLOOR_ITEM()
	local sq = getCell():getGridSquare(10719, 10282, 0)
	for i = sq:getWorldObjects():size() - 1, 0, -1 do sq:getWorldObjects():get(i):removeFromWorld() end
	sq:AddWorldInventoryItem('Base.Nails', 0.5, 0.5, 0)
	return sq:getWorldObjects():get(0)
end
"#;

struct Game {
	menu: LuaMenu,
	step: u32,
	cache: std::path::PathBuf,
	/// The reported zoom and the pan the camera is shared with.
	zoom: f32,
	pan: (i32, i32),
}

impl Game {
	/// The camera the window would publish for the character's place: the follow of F1 with the pan, at the reported zoom.
	fn camera(&self) -> CameraFrame {
		let at = self.menu.current_game().and_then(|game| game.player_at()).expect("the player has a place");
		let offscreen = ((SIZE.0 as f32 * self.zoom) as i32, (SIZE.1 as f32 * self.zoom) as i32);
		let place = FollowedPlace {
			x: at.x as f32,
			y: at.y as f32,
			z: at.level as f32,
		};
		let centred = centred_offsets(place, at.level as f32, 0.0, offscreen);
		CameraFrame {
			mode: CameraMode::Stock,
			offsets: shown_offsets(centred, self.pan),
			pan: self.pan,
			zoom: self.zoom,
			offscreen,
			..CameraFrame::default()
		}
	}

	fn frames(
		&mut self,
		count: u32,
	) {
		for _ in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			if self.menu.current_game().and_then(|game| game.player_at()).is_some() {
				let camera = self.camera();
				self.menu.share_camera(&camera);
			}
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
		self.menu.host().lua().exec(chunk, "=pick-zoom").expect("the chunk runs");
	}

	fn text(
		&self,
		expression: &str,
	) -> String {
		let values =
			self.menu.host().lua().eval(&format!("return tostring({expression})"), "=pick-zoom").expect("the expression runs");
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	fn number(
		&self,
		expression: &str,
	) -> f32 {
		self.text(expression).parse().expect("a number")
	}

	/// Where the renderer's projection draws the point of the map `(x, y)` at height `z` in levels, in window pixels, for the player where it stands.
	fn drawn_at(
		&self,
		(x, y, z): (f64, f64, f64),
	) -> (f32, f32) {
		let at = self.menu.current_game().and_then(|game| game.player_at()).expect("the player has a place");
		let camera = Camera::following(
			FollowedPosition {
				x: at.x,
				y: at.y,
				level: at.level,
			},
			f64::from(self.zoom),
			SIZE.0,
			SIZE.1,
		);
		// the pan moves the picture by units, which the following camera has not got: the same units are taken off the offsets
		let (across, down) = camera.exact_position(x, y, z);
		let exact = (across - f64::from(self.pan.0), down - f64::from(self.pan.1));
		let (px, py) = camera.exact_to_pixels(exact);
		(px as f32, py as f32)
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

	fn set_view(
		&mut self,
		zoom: f32,
		pan: (i32, i32),
	) {
		self.zoom = zoom;
		self.pan = pan;
		self.frames(3);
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
	let cache = std::env::temp_dir().join(format!("pz-pick-zoom-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let run = Args::try_parse_from(["pz-client".to_owned(), format!("-cachedir={}", cache.display())])
		.expect("the command line")
		.into_run()
		.expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone())).with_debug_mode(run.debug_mode);
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		cache,
		zoom: 1.0,
		pan: (0, 0),
	};
	game.play();
	game.lua(SETUP_LUA);
	Some(game)
}

/// The square and kind a pick names, from the Lua's text.
fn picked(
	game: &Game,
	point: (f32, f32),
) -> String {
	game.text(&format!("PZR_PICKED({}, {})", point.0, point.1))
}

#[test]
fn the_pointer_picks_the_container_door_window_and_floor_item_it_is_over_at_every_zoom() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("PZR_STAND(10722.5, 10274.5)");
	game.frames(90);
	game.lua("PZR_DOOR():setLocked(false) if PZR_DOOR():IsOpen() then PZR_DOOR():ToggleDoorSilent() end");
	game.lua("PZR_BOX = PZR_FIND_BOX() PZR_WINDOW = PZR_FIND_WINDOW()");
	let box_at = game.text("PZR_BOX:getSquare():getX() .. ',' .. PZR_BOX:getSquare():getY()");
	let window_at = game.text("PZR_WINDOW and (PZR_WINDOW:getSquare():getX() .. ',' .. PZR_WINDOW:getSquare():getY()) or 'none'");
	let window_north = game.text("PZR_WINDOW and tostring(PZR_WINDOW:getNorth())");
	eprintln!("container at {box_at}, window at {window_at} (north {window_north})");
	assert_ne!(window_at, "none", "a window lies near the start");
	let (bx, by) = square_of(&box_at);
	let (wx, wy) = square_of(&window_at);
	let mut failures = Vec::new();
	for pan in [(0, 0), PAN] {
		for zoom in ZOOMS {
			game.set_view(zoom, pan);
			let level = game.number("getSpecificPlayer(0):getZ()");
			// the body of the container: the lower part of its square's middle, where no object of a neighbour square draws
			for height in CONTAINER_HEIGHTS {
				let container = game.drawn_at((f64::from(bx) + 0.5, f64::from(by) + 0.5, f64::from(level) + height));
				let got = picked(&game, container);
				if !got.ends_with(&format!("{bx},{by}")) || !got.starts_with("container") {
					failures.push(format!("zoom {zoom} pan {pan:?}: container at {container:?} (height {height}): picked {got}, expected container {bx},{by}"));
				}
			}
			// the door's square centre, as the existing picker test uses
			let door = game.drawn_at((10722.5, 10275.0, f64::from(level) + 0.5));
			let door_pick = game.text(&format!("PZR_PICKED_DOOR({}, {})", door.0, door.1));
			if door_pick != "door" {
				failures.push(format!("zoom {zoom} pan {pan:?}: door at {door:?}: PickDoor answered {door_pick}"));
			}
			let (edge_x, edge_y) = if window_north == "true" {
				(f64::from(wx) + 0.5, f64::from(wy))
			} else {
				(f64::from(wx), f64::from(wy) + 0.5)
			};
			let window = game.drawn_at((edge_x, edge_y, f64::from(level) + 0.5));
			let window_pick = picked(&game, window);
			if !window_pick.starts_with("window") {
				failures.push(format!("zoom {zoom} pan {pan:?}: window at {window:?}: picked {window_pick}"));
			}
			// the screen point of a floor item is where the renderer draws it
			game.lua("PZR_ITEM = PZR_FLOOR_ITEM()");
			game.frames(2);
			let item = game.drawn_at((10719.5, 10282.5, f64::from(level)));
			let (item_x, item_y) = (game.number("PZR_ITEM:getScreenPosX(0)"), game.number("PZR_ITEM:getScreenPosY(0)"));
			if (item_x - item.0).abs() > PIXEL || (item_y - item.1).abs() > PIXEL {
				failures.push(format!("zoom {zoom} pan {pan:?}: floor item drawn at {item:?}, the host says ({item_x}, {item_y})"));
			}
		}
	}
	for line in &failures {
		eprintln!("{line}");
	}
	assert!(failures.is_empty(), "{} picks of {} are wrong, the first: {:?}", failures.len(), ZOOMS.len() * 2 * (CONTAINER_HEIGHTS.len() + 3), failures.first());
}

#[test]
fn the_zoom_and_the_camera_offsets_the_lua_reads_are_the_cameras() {
	let Some(mut game) = started() else {
		return;
	};
	game.frames(30);
	for zoom in ZOOMS {
		game.set_view(zoom, PAN);
		let camera = game.camera();
		assert!((game.number("getCore():getZoom(0)") - zoom).abs() < 1e-4, "getZoom at {zoom}");
		assert_eq!(game.number("getCameraOffX()"), camera.offsets.0 as f32, "getCameraOffX at {zoom}");
		assert_eq!(game.number("getCameraOffY()"), camera.offsets.1 as f32, "getCameraOffY at {zoom}");
		assert_eq!(game.number("IsoCamera.getOffX()"), camera.offsets.0 as f32, "IsoCamera.getOffX at {zoom}");
		assert_eq!(game.number("IsoCamera.getRightClickOffX()"), PAN.0 as f32, "the pan across at {zoom}");
		assert_eq!(game.number("IsoCamera.getRightClickOffY()"), PAN.1 as f32, "the pan down at {zoom}");
	}
}

/// A real left click on the container and on the window at each zoom raises no Lua error (the clicks of the picks reach the shipped handlers).
#[test]
fn left_clicks_on_the_container_and_the_window_at_each_zoom_raise_no_lua_error() {
	let Some(mut game) = started() else {
		return;
	};
	game.lua("PZR_STAND(10722.5, 10274.5)");
	game.frames(90);
	game.lua("PZR_BOX = PZR_FIND_BOX() PZR_WINDOW = PZR_FIND_WINDOW()");
	let (bx, by) = square_of(&game.text("PZR_BOX:getSquare():getX() .. ',' .. PZR_BOX:getSquare():getY()"));
	let (wx, wy) = square_of(&game.text("PZR_WINDOW:getSquare():getX() .. ',' .. PZR_WINDOW:getSquare():getY()"));
	for zoom in [2.5_f32, 1.0, 0.25] {
		game.set_view(zoom, (0, 0));
		for target in [(f64::from(bx) + 0.5, f64::from(by) + 0.5, 0.3), (f64::from(wx) + 0.5, f64::from(wy), 0.5)] {
			let point = game.drawn_at(target);
			game.menu.host().with_input(|input| input.move_pointer(point.0, point.1));
			game.frames(2);
			game.menu.host().with_input(|input| input.press_button(LEFT_BUTTON));
			game.frames(3);
			game.menu.host().with_input(|input| input.release_button(LEFT_BUTTON));
			game.frames(5);
			let errors = game.menu.callback_errors();
			assert!(errors.is_empty(), "zoom {zoom}, click at {point:?}: {errors:?}");
		}
	}
}

fn square_of(text: &str) -> (i32, i32) {
	let (x, y) = text.split_once(',').expect("two numbers");
	(x.parse().expect("a number"), y.parse().expect("a number"))
}
