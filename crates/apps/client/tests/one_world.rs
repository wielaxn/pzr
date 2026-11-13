//! One world per game: from the menu's Play to the window's scene thread a game builds the map of its world once, the simulation holds it, and
//! what the simulation changes in it (a door opened) is what the scene thread reads. The test runs alone in its process, so the count of world
//! builds is this game's.

use std::time::Duration;

use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_client::play::door_request::doors_near;
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_shared::rules::RenderRules;
use pz_render_window::logic::renderer_kind::RendererKind;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::{Play, PlayInput};
use pz_render_window::scene_thread::{SceneMessage, SceneStart, SceneThread};
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::{ObjectState, SharedTerrain, SquarePos, StateChange, Terrain, builds_made};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The longest the scene thread may take to load.
const LOAD_TIMEOUT: Duration = Duration::from_secs(120);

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
		self.menu.host().lua().exec(chunk, "=one-world").expect("the chunk runs");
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
	let cache = std::env::temp_dir().join(format!("pz-one-world-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let words = ["pz-client".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	Some(Game {
		menu,
		step: 0,
		cache,
	})
}

/// The scene thread of a window, started on the game's own world: the way the window's world layer starts it.
fn scene_thread_over(
	install: &std::path::Path,
	world: SharedTerrain,
) -> SceneThread {
	SceneThread::start(SceneStart {
		install: install.to_path_buf(),
		rules: RenderRules::FAITHFUL,
		light_fps: 60,
		view_cone_opacity: 100,
		renderer: RendererKind::Vanilla,
		check_exact: false,
		whole_canvases: false,
		canvas_memory: Default::default(),
		world: Some(world),
	})
}

fn door_is_open(
	world: &SharedTerrain,
	pos: SquarePos,
	index: usize,
) -> bool {
	let view = world.read();
	let object = view.square(pos).and_then(|square| square.object(index)).expect("the door");
	matches!(view.object_state(object), ObjectState::Door(door) if door.open)
}

#[test]
fn a_game_from_the_menu_builds_one_world_and_the_scene_thread_reads_the_simulations() {
	let Some(mut game) = started() else {
		return;
	};
	let install = oracle_install().expect("the install");
	game.play();
	assert_eq!(builds_made(), 1, "the loading screen's build is the only build of the game");
	let world = game.menu.current_game().expect("a game runs").scene_world().expect("a world");
	let scene = scene_thread_over(&install, world.clone());
	let loaded = scene.wait_for_message(LOAD_TIMEOUT);
	assert!(matches!(loaded, Some(SceneMessage::Loaded(_))), "the scene thread loads its packs");
	assert_eq!(builds_made(), 1, "the scene thread reads the game's world and builds none");
	let place = game.menu.current_game().expect("a game").player_at().expect("a player");
	let start = SquarePos::new(place.x.floor() as i32, place.y.floor() as i32, 0);
	let doors = doors_near(&*world.read(), start);
	assert!(!doors.is_empty(), "doors near the start square");
	assert!(
		doors.iter().all(|&(pos, index)| !door_is_open(&world, pos, index)),
		"the doors start shut"
	);
	{
		let current = game.menu.current_game().expect("a game");
		let mut requests = current.runner().resources.write::<StateRequests>().expect("requests");
		requests.0.extend(doors.iter().map(|&(pos, index)| StateRequest {
			pos,
			index,
			change: StateChange::Open {
				keys: Vec::new(),
			},
		}));
	}
	game.frames(3);
	assert!(
		doors.iter().all(|&(pos, index)| door_is_open(&world, pos, index)),
		"the scene thread's handle reads the doors the simulation opened"
	);
	let terrain =
		game.menu.current_game().expect("a game").runner().resources.read::<Terrain>().is_some();
	assert!(terrain, "the simulation still holds the terrain");
	drop(scene);
}
