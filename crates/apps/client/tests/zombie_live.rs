//! The zombie testbed in the live game (task ZOMBIE-TESTBED-LIVE): a game started with `-debug` runs the zombie rules without a population, a tester's command
//! places an inert zombie near the player, the zombie is in the list of bodies the window draws with the pose of its simulated animation, and a debug hit makes it
//! stagger, fall, lie and die. A game started without `-debug` has none of it.

use std::time::Duration;

use pz_actors::ZombieKind;
use pz_actors::placement::Position;
use pz_animation::AnimationPose;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_lua_api::Screen;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::{Play, PlayInput};
use pz_zombie_testbed::ZombiePlacements;
use pz_actors::body_parts::Injuries;
use pz_zombies::{Fight, FightEvent, FightEvents, FightState, Inert, ZombieBody};

const SIZE: (u32, u32) = (1280, 720);
const FRAME_MS: f64 = 1000.0 / 60.0;
/// Frames of the loading screen until a new game's prompt is due: 33 seconds of the intro and a margin.
const LOADING_FRAMES: u32 = 2100;
const LEFT_BUTTON: usize = 0;
/// One update of the game's fixed rate (60 a second), a hair over so that every frame runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
const UPDATES_PER_SECOND: u32 = 60;
/// The update the bite lands at after the attack starts (ZC-RUN-1).
const BITE_UPDATES: u32 = 33;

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
static NEXT_CACHE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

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

	/// Runs `count` frames with the player holding the directions in `held`.
	fn frames_walking(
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

	fn lua(
		&self,
		chunk: &str,
	) {
		self.menu.host().lua().exec(chunk, "=zombie-live").expect("the chunk runs");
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

	fn game(&self) -> &pz_client::play::client_game::ClientGame {
		self.menu.current_game().expect("a game is played")
	}

	/// The zombies the game's world holds: every entity of the zombie kind.
	fn zombie_count(&self) -> usize {
		self.game()
			.with_world(|world, _| world.query::<&ZombieKind>().iter().count())
			.expect("the world")
	}

	fn placed(&self) -> Vec<pz_entities::hecs::Entity> {
		self.game()
			.runner()
			.resources
			.read::<ZombiePlacements>()
			.expect("the queue")
			.placed()
			.to_vec()
	}

	fn fight(
		&self,
		zombie: pz_entities::hecs::Entity,
	) -> FightState {
		self.game()
			.with_world(|world, _| world.get::<&Fight>(zombie).expect("a fight state").0)
			.expect("the world")
	}

	fn health(
		&self,
		zombie: pz_entities::hecs::Entity,
	) -> f32 {
		self.game()
			.with_world(|world, _| world.get::<&ZombieBody>(zombie).expect("a body").health)
			.expect("the world")
	}

	fn commands(
		&mut self,
		text: &str,
	) -> bool {
		self.menu.current_game_mut().expect("a game is played").give_zombie_commands(text)
	}
}

impl Drop for Game {
	fn drop(&mut self) {
		let _ = std::fs::remove_dir_all(&self.cache);
	}
}

fn started(debug: bool) -> Option<Game> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return None;
	}
	let cache = std::env::temp_dir().join(format!(
		"pz-zombie-live-{}-{}",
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
		cache,
	};
	game.play();
	Some(game)
}

/// A zombie placed three squares east of the player is in the game's world and in the list of bodies the window draws: inert, with a health, in its outfit and
/// on a zombie skin, in the idle pose its animation made; the game has no population.
#[test]
fn a_placed_zombie_is_simulated_and_in_the_draw_list() {
	let Some(mut game) = started(true) else {
		return;
	};
	assert_eq!(game.zombie_count(), 0, "a debug game has no zombie population");
	assert_eq!(game.game().other_bodies().map(|bodies| bodies.len()), Some(0));
	let player_at = game.game().player_at().expect("the player has a place");
	assert!(game.commands("place 3 0 health=2 outfit=Generic01"));
	game.frames(10);
	let zombies = game.placed();
	assert_eq!(zombies.len(), 1, "the zombie was made in the next update");
	let zombie = zombies[0];
	let (at, inert, animated) = game
		.game()
		.with_world(|world, _| {
			(
				*world.get::<&Position>(zombie).expect("a place"),
				world.get::<&Inert>(zombie).is_ok(),
				world.get::<&AnimationPose>(zombie).is_ok_and(|pose| pose.0.is_some()),
			)
		})
		.expect("the world");
	assert!(inert && animated, "inert {inert}, animated {animated}");
	assert!(
		(at.x - (player_at.x + 3.0)).abs() < 0.05 && (at.y - player_at.y).abs() < 0.05,
		"{at:?} beside {player_at:?}"
	);
	assert_eq!(game.health(zombie), 2.0);
	assert_eq!(game.fight(zombie), FightState::Free);
	let bodies = game.game().other_bodies().expect("a debug game lists its zombies");
	assert_eq!(bodies.len(), 1);
	assert!(bodies[0].look.is_some(), "the zombie is dressed");
	assert!(bodies[0].pose.is_some(), "the zombie has its simulated pose");
	assert!((bodies[0].place.x - at.x).abs() < 1e-9);
	// left alone for a while it stays where it is and idle: inert, no senses, though the player stands three squares away
	game.frames(5 * UPDATES_PER_SECOND);
	assert_eq!(game.fight(zombie), FightState::Free);
	let still = game
		.game()
		.with_world(|world, _| *world.get::<&Position>(zombie).expect("a place"))
		.expect("the world");
	assert!((still.x - at.x).abs() < 0.01 && (still.y - at.y).abs() < 0.01, "{still:?}");
}

/// An active zombie placed three squares west of the player, facing the player, sees the player, walks to it at its gait speed with the walk nodes of the animation in
/// its pose, and, told `noattack`, stands in contact without attacking. A zombie placed without `active` stays where it is.
#[test]
fn an_active_zombie_with_noattack_walks_to_the_player_and_does_not_attack() {
	let Some(mut game) = started(true) else {
		return;
	};
	let player_at = game.game().player_at().expect("the player has a place");
	assert!(game.commands("place -3 0 health=3 active noattack speed=fast"));
	assert!(game.commands("place 0 3 health=3"));
	game.frames(10);
	let (walker, still) = (game.placed()[0], game.placed()[1]);
	let place_of = |game: &Game, zombie| {
		game.game()
			.with_world(|world, _| *world.get::<&Position>(zombie).expect("a place"))
			.expect("the world")
	};
	let (start, inert_start) = (place_of(&game, walker), place_of(&game, still));
	let mut poses = std::collections::BTreeSet::new();
	let mut states = std::collections::BTreeSet::new();
	for _ in 0..(12 * UPDATES_PER_SECOND) {
		game.frames(1);
		let body = game.game().other_bodies().expect("a list").remove(0);
		poses.insert(format!("{:?}", body.pose.map(|pose| pose.local.to_vec())));
		states.insert(format!("{:?}", game.fight(walker).reported_name()));
	}
	let (now, player) = (place_of(&game, walker), game.game().player_at().expect("a place"));
	let apart = (now.x - player.x).hypot(now.y - player.y);
	assert!(
		now.x > start.x + 1.0,
		"it walked toward the player: {start:?} to {now:?} ({player_at:?})"
	);
	assert!((0.5..0.9).contains(&apart), "it stands in contact: {apart}");
	assert!(poses.len() > 30, "its pose changed as it walked: {} poses", poses.len());
	assert!(!states.contains("Some(\"attack\")"), "it never attacks: {states:?}");
	assert_eq!(place_of(&game, still), inert_start, "the zombie placed without `active` stays");
}

/// An active zombie placed three squares west of the player attacks it: it lunges to the measured range (0.683 squares for a shambler), its attack starts, and the bite
/// lands 33 updates later as an event; the played character has no damage path yet (TR-5), so its wounds are as they were. A wall-less open room: nothing stops the bite.
#[test]
fn an_active_zombie_attacks_the_player_and_the_bite_lands_33_updates_later_with_the_player_unhurt() {
	let Some(mut game) = started(true) else {
		return;
	};
	let player = game.game().player();
	let injuries_before = game
		.game()
		.with_world(|world, _| world.get::<&Injuries>(player).ok().map(|injuries| (*injuries).clone()))
		.expect("the world");
	assert!(injuries_before.is_some(), "the played character has injuries to compare");
	assert!(game.commands("place -3 0 health=3 active speed=fast"));
	game.frames(10);
	let zombie = game.placed()[0];
	let mut attack_began = None;
	let mut range = None;
	let mut bite_after = None;
	for update in 0..(20 * UPDATES_PER_SECOND) {
		game.frames(1);
		if let FightState::Attacking { since, .. } = game.fight(zombie) {
			if attack_began.is_none() {
				attack_began = Some((update, since));
				let at = game.game().player_at().expect("a place");
				let zombie_at = game
					.game()
					.with_world(|world, _| *world.get::<&Position>(zombie).expect("a place"))
					.expect("the world");
				range = Some((zombie_at.x - at.x).hypot(zombie_at.y - at.y));
			}
		}
		if let Some((began, _)) = attack_began {
			let landed = game
				.game()
				.runner()
				.resources
				.read::<FightEvents>()
				.expect("events")
				.events()
				.iter()
				.any(|event| matches!(event, FightEvent::BiteLanded { victim, .. } if *victim == player));
			if landed && bite_after.is_none() {
				bite_after = Some(update - began);
			}
		}
		if bite_after.is_some() {
			break;
		}
	}
	let range = range.unwrap_or_else(|| {
		let report = game
			.game()
			.with_world(|world, _| {
				let mind = world.get::<&pz_zombies::Mind>(zombie).map(|mind| (mind.goal, mind.phase)).ok();
				let place = *world.get::<&Position>(zombie).expect("a place");
				let held = world.get::<&pz_zombies::HeldDown>(player).is_ok();
				(mind, place, held)
			})
			.expect("the world");
		panic!("the zombie never attacked: {report:?}, player {:?}, fight {:?}", game.game().player_at(), game.fight(zombie));
	});
	assert!((range - 0.683).abs() < 0.05, "it attacked from {range} squares");
	assert_eq!(bite_after, Some(BITE_UPDATES), "the bite landed 33 updates after the attack began");
	let injuries_after = game
		.game()
		.with_world(|world, _| world.get::<&Injuries>(player).ok().map(|injuries| (*injuries).clone()))
		.expect("the world");
	assert_eq!(injuries_after, injuries_before, "the player has no damage path yet: nothing changed");
}

/// The player's footsteps are noise in the live game: active zombies standing behind the walking player, looking away, respond to the sound (they go to a spot
/// near it), and none responds to a standing player.
#[test]
fn a_walking_player_is_heard_by_active_zombies_that_look_away() {
	let Some(mut game) = started(true) else {
		return;
	};
	for place in [
		"-1 -0.5 facing=180",
		"-1 0.5 facing=180",
		"-1.5 0 facing=180",
		"-1 -1 facing=180",
		"-1 1 facing=180",
		"-2 0 facing=180",
	] {
		assert!(game.commands(&format!("place {place} health=3 active")));
	}
	game.frames(2 * UPDATES_PER_SECOND);
	let goals = |game: &Game| -> Vec<pz_zombies::Goal> {
		game.placed()
			.iter()
			.map(|zombie| {
				game.game()
					.with_world(|world, _| {
						world.get::<&pz_zombies::Mind>(*zombie).expect("a mind").goal
					})
					.expect("the world")
			})
			.collect()
	};
	// (a zombie behind a standing player may still see it: about one in nine does, outside its cone; none hears it)
	assert!(
		goals(&game).iter().all(|goal| !matches!(goal, pz_zombies::Goal::Spot { .. })),
		"nothing is heard while the player stands: {:?}",
		goals(&game)
	);
	let right = HeldDirections {
		right: true,
		..HeldDirections::default()
	};
	game.frames_walking(3 * UPDATES_PER_SECOND, right);
	let heard =
		goals(&game).iter().filter(|goal| matches!(goal, pz_zombies::Goal::Spot { .. })).count();
	assert!(heard >= 1, "a zombie heard the footsteps: {:?}", goals(&game));
}

/// A debug hit staggers the zombie and takes the health the spec's rule takes; a knocking hit makes it fall, lie and get up; hits that empty the health kill it
/// and it stays on the ground; taking the zombies away empties the draw list.
#[test]
fn a_debug_hit_makes_the_zombie_stagger_fall_and_die_and_clear_takes_it_away() {
	let Some(mut game) = started(true) else {
		return;
	};
	assert!(game.commands("place 2 0 health=3"));
	game.frames(5);
	let zombie = game.placed()[0];
	let idle_pose = game.game().other_bodies().expect("a list")[0].pose.clone();
	assert!(game.commands("hit 0 damage=1"));
	game.frames(5);
	assert!(
		matches!(game.fight(zombie), FightState::StaggeredBack { .. }),
		"{:?}",
		game.fight(zombie)
	);
	let lost = 3.0 - game.health(zombie);
	assert!((lost - 0.0675).abs() < 1e-5, "the first hit takes 0.0675: {lost}");
	let staggering_pose = game.game().other_bodies().expect("a list")[0].pose.clone();
	assert_ne!(idle_pose, staggering_pose, "the stagger is a different pose from the idle");
	game.frames(2 * UPDATES_PER_SECOND);
	assert_eq!(game.fight(zombie), FightState::Free, "the stagger is over");
	assert!(game.commands("hit 0 down"));
	game.frames(UPDATES_PER_SECOND);
	assert!(
		matches!(game.fight(zombie), FightState::Falling { .. } | FightState::Lying { .. }),
		"{:?}",
		game.fight(zombie)
	);
	game.frames(8 * UPDATES_PER_SECOND);
	assert_eq!(game.fight(zombie), FightState::Free, "the zombie got up");
	assert!(game.commands("hit all damage=100"));
	game.frames(UPDATES_PER_SECOND);
	assert_eq!(game.fight(zombie), FightState::Dead);
	assert_eq!(game.health(zombie), 0.0);
	assert_eq!(
		game.game().other_bodies().expect("a list").len(),
		1,
		"the dead zombie lies in the world and is drawn"
	);
	assert!(game.commands("clear"));
	game.frames(5);
	assert_eq!(game.zombie_count(), 0);
	assert_eq!(game.game().other_bodies().expect("a list").len(), 0);
}

/// A standing zombie is solid like a body: the player standing in it is pushed apart from it by the separation of characters (player-collision PK11,
/// PK14), to about the sum of their widths.
#[test]
fn a_zombie_pushes_the_player_apart_like_a_body() {
	let Some(mut game) = started(true) else {
		return;
	};
	assert!(game.commands("place 0.2 0 health=3"));
	game.frames(UPDATES_PER_SECOND);
	let zombie = game.placed()[0];
	let player = game.game().player_at().expect("the player has a place");
	let at = game
		.game()
		.with_world(|world, _| *world.get::<&Position>(zombie).expect("a place"))
		.expect("the world");
	let apart = (at.x - player.x).hypot(at.y - player.y);
	assert!((0.45..0.6).contains(&apart), "settled at the sum of the widths 0.54: {apart}");
}

/// Without `-debug` the game has no zombie testbed: a command is not taken and no body is listed.
#[test]
fn a_game_without_debug_has_no_zombie_targets() {
	let Some(mut game) = started(false) else {
		return;
	};
	assert!(!game.commands("place 3 0"));
	assert!(game.game().other_bodies().is_none());
}
