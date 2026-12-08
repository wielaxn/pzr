//! A played game of the live melee tests: the menu, the creation screens and the loading screen walked as a player does, the attack button pressed while aiming, the
//! events of the attack recorded with the update they fell in, and zombies placed in a `-debug` game (tasks WPN-7, WPN-8, WPN-8b).
//!
//! Included by the test file as `#[path = "common/melee_game.rs"] mod melee_game;`.
#![allow(dead_code)] // each test file uses part of it

use std::time::Duration;

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::{CameraFacts, PlayInput};

#[path = "world_slots.rs"]
mod world_slots;
use world_slots::{WorldSlot, WorldSlots};

pub const SIZE: (u32, u32) = (1280, 720);
pub const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
pub const LOADING_FRAMES: u32 = 2100;
pub const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
pub const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// More updates than the longest equip of these tests needs.
pub const MOST_UPDATES: u32 = 200;

pub const PRESS_NEXT_CHUNK: &str = r#"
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
pub const START_CHUNK: &str = r#"
local solo = MainScreen.instance.soloScreen
ActiveMods.getById("currentGame"):copyFrom(ActiveMods.getById("default"))
solo:setVisible(true)
solo:onItemClick(solo.panels[1], 0, 0)
solo:clickPlay()
"#;

pub struct Game {
	pub menu: LuaMenu,
	pub step: u32,
	/// The world point the aiming player faces.
	pub aim_point: (f64, f64),
	pub cache: std::path::PathBuf,
	/// Held until the game is dropped; the last field, so the world is freed first.
	pub _world_slot: WorldSlot,
}

impl Game {
	pub fn frames(
		&mut self,
		count: u32,
	) {
		self.frames_aiming(count, false, false);
	}

	/// Runs `count` frames with the aim input held or not, and the attack button pressed in the first of them when `press` is set.
	pub fn frames_aiming(
		&mut self,
		count: u32,
		aiming: bool,
		press: bool,
	) {
		for frame in 0..count {
			self.step += 1;
			let now = f64::from(self.step) * FRAME_MS;
			self.menu.frame(now, SIZE).expect("a frame runs");
			if let Some(game) = self.menu.game() {
				game.step(PlayInput {
					held: HeldDirections::default(),
					elapsed: ONE_UPDATE,
					camera: CameraFacts {
						aiming,
						aim_point: aiming.then_some(self.aim_point),
						attack_held: press && frame == 0,
						zoom: 1.0,
						..CameraFacts::default()
					},
					..PlayInput::default()
				});
			}
		}
	}

	/// Presses the shove key in one frame (it needs no aim input; `aiming` holds the aim input as the frames do) and runs `after` more frames.
	pub fn shove_key(
		&mut self,
		aiming: bool,
		after: u32,
	) {
		self.step += 1;
		let now = f64::from(self.step) * FRAME_MS;
		self.menu.frame(now, SIZE).expect("a frame runs");
		if let Some(game) = self.menu.game() {
			game.step(PlayInput {
				gait: HeldGaitKeys {
					shove_pressed: true,
					..HeldGaitKeys::default()
				},
				elapsed: ONE_UPDATE,
				camera: CameraFacts {
					aiming,
					aim_point: aiming.then_some(self.aim_point),
					zoom: 1.0,
					..CameraFacts::default()
				},
				..PlayInput::default()
			});
		}
		self.frames_aiming(after, aiming, false);
	}

	pub fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=melee-live").expect("the chunk runs");
	}

	pub fn text(
		&self,
		expression: &str,
	) -> String {
		let values = self
			.menu
			.host()
			.lua()
			.eval(&format!("return tostring({expression})"), "=melee-live")
			.unwrap_or_else(|e| panic!("{expression}: {e}"));
		values.into_iter().next().and_then(|value| value.as_text()).expect("a text")
	}

	/// The menu, the creation screens, the build, the loading screen and the click that starts the game.
	pub fn play(&mut self) {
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

/// Games alive at once in this process: three fit in the memory cap of a test run.
pub static WORLDS: WorldSlots = WorldSlots::new(3);

/// Each game has a scratch folder of its own: tests that run side by side must not clear one another's.
pub static NEXT_CACHE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn started() -> Option<Game> {
	started_with(false)
}

/// A game started with `-debug`: it has the zombie testbed, so a zombie can be placed and swung at.
pub fn started_in_debug() -> Option<Game> {
	started_with(true)
}

pub fn started_with(debug: bool) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let world_slot = WORLDS.take();
	let cache = std::env::temp_dir().join(format!(
		"pz-melee-live-{}-{}",
		std::process::id(),
		NEXT_CACHE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
	));
	let _ = std::fs::remove_dir_all(&cache);
	std::fs::create_dir_all(cache.join("Lua")).expect("the cache folder");
	let mut words = vec![
		"pz-client".to_owned(),
		"-nosound".to_owned(),
		format!("-cachedir={}", cache.display()),
	];
	if debug {
		words.push("-debug".to_owned());
	}
	let run = Args::try_parse_from(words).expect("the command line").into_run().expect("the run");
	let options = MenuOptions::from_store(&run.options.client, Some(cache.clone()))
		.with_debug_mode(run.debug_mode);
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut game = Game {
		menu,
		step: 0,
		aim_point: (0.0, 0.0),
		cache,
		_world_slot: world_slot,
	};
	game.play();
	Some(game)
}

/// The recorder every scenario uses: the Lua events of the attack with the update they fell in.
pub const SETUP: &str = r#"
p = getSpecificPlayer(0)
PZR_TICK, PZR_LOG = 0, {}
for _, name in ipairs({"OnWeaponSwing", "OnWeaponSwingHitPoint", "OnPlayerAttackFinished"}) do
	Events[name].Add(function(character, weapon)
		PZR_LOG[#PZR_LOG + 1] = name .. '@' .. PZR_TICK .. ':' .. (weapon and weapon:getFullType() or 'nil')
	end)
end
PZR_BAT, PZR_HAMMER = instanceItem("Base.BaseballBat"), instanceItem("Base.Hammer")
p:getInventory():AddItem(PZR_BAT) p:getInventory():AddItem(PZR_HAMMER)
function PZR_LOG_TEXT() local s = table.concat(PZR_LOG, ' ') PZR_LOG = {} return s end
"#;

/// What one swing did: the updates (counted from the press, 0 the press's own) of each Lua event, and the combat speed the press drew.
#[derive(Debug, Default)]
pub struct Swing {
	pub started: Option<u32>,
	pub hit_point: Option<u32>,
	pub finished: Option<u32>,
	pub weapon: String,
	pub combat_speed: f32,
}

impl Game {
	/// Presses the attack button while aiming and runs until the swing has finished; the events of the Lua with their update.
	pub fn swing(&mut self) -> Swing {
		self.lua("PZR_LOG = {}");
		let mut seen = Swing::default();
		for update in 0..MOST_UPDATES {
			self.lua(&format!("PZR_TICK = {update}"));
			self.frames_aiming(1, true, update == 0);
			for event in self.text("PZR_LOG_TEXT()").split_whitespace() {
				let (name, rest) = event.split_once('@').expect("an event");
				let (at, weapon) = rest.split_once(':').expect("a weapon");
				let at = at.parse().expect("an update");
				seen.weapon = weapon.to_owned();
				match name {
					"OnWeaponSwing" => seen.started = Some(at),
					"OnWeaponSwingHitPoint" => seen.hit_point = Some(at),
					"OnPlayerAttackFinished" => seen.finished = Some(at),
					other => panic!("an event nobody listens for: {other}"),
				}
			}
			if seen.started.is_some() && seen.combat_speed == 0.0 {
				seen.combat_speed = self.combat_speed();
			}
			if seen.finished.is_some() {
				break;
			}
		}
		seen
	}

	/// The swing speed the press set on the player's animation variables.
	pub fn combat_speed(&self) -> f32 {
		let game = self.menu.current_game().expect("the game");
		let player = game.player();
		game.with_world(|world, _| {
			world
				.get::<&pz_animation::AnimationVariables>(player)
				.expect("variables")
				.number("CombatSpeed")
		})
		.expect("the world")
	}

	/// Sets the stance for a swing east: the bat in both hands and the aim point five squares east of the player.
	pub fn ready_the_bat(&mut self) {
		self.ready_weapon("PZR_BAT", true);
	}

	/// Sets the stance for a swing east with the item the Lua expression `item` names in the primary hand (and in the secondary one when `both`), and the aim
	/// point five squares east of the player.
	pub fn ready_weapon(
		&mut self,
		item: &str,
		both: bool,
	) {
		let second = if both {
			item
		} else {
			"nil"
		};
		self.lua(&format!("p:setPrimaryHandItem({item}) p:setSecondaryHandItem({second})"));
		self.frames(2);
		let player = self.menu.current_game().expect("the game").player();
		let position = self
			.menu
			.current_game()
			.expect("the game")
			.with_world(|world, _| {
				*world.get::<&pz_actors::placement::Position>(player).expect("a position")
			})
			.expect("the world");
		self.aim_point = (position.x + 5.0, position.y);
		self.frames_aiming(40, true, false);
	}
}

/// The hit and the reaction of a placed zombie, read from the world.
#[derive(Debug)]
pub struct Reaction {
	pub health: f32,
	pub recent_hits: u32,
	pub state: pz_zombies::FightState,
	pub hit_force: Option<f32>,
}

impl Game {
	/// Places a zombie `east` squares east of the player, looking back at the player, and lets the world make it.
	pub fn place_zombie(
		&mut self,
		east: f64,
		words: &str,
	) -> pz_entities::hecs::Entity {
		let line = format!("place {east} 0 facing=180 health=3 {words}");
		assert!(self.menu.current_game_mut().expect("the game").give_zombie_commands(&line));
		self.frames(10);
		let game = self.menu.current_game().expect("the game");
		let placed = game
			.runner()
			.resources
			.read::<pz_zombie_testbed::ZombiePlacements>()
			.expect("the placements")
			.placed()
			.to_vec();
		*placed.last().expect("the zombie was placed")
	}

	/// How far east of the player the zombie stands.
	pub fn east_of_player(
		&self,
		zombie: pz_entities::hecs::Entity,
	) -> f64 {
		let game = self.menu.current_game().expect("the game");
		let player = game.player();
		game.with_world(|world, _| {
			let at = |entity| {
				world.get::<&pz_actors::placement::Position>(entity).expect("a position").x
			};
			at(zombie) - at(player)
		})
		.expect("the world")
	}

	pub fn reaction(
		&self,
		zombie: pz_entities::hecs::Entity,
	) -> Reaction {
		let game = self.menu.current_game().expect("the game");
		game.with_world(|world, _| {
			let body = world.get::<&pz_zombies::ZombieBody>(zombie).expect("a body");
			Reaction {
				health: body.health,
				recent_hits: body.recent_hits,
				state: world.get::<&pz_zombies::Fight>(zombie).expect("a state").0,
				hit_force: body.last_hit.map(|hit| hit.hit_force),
			}
		})
		.expect("the world")
	}
}
