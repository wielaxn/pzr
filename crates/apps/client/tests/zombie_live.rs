//! The zombie testbed in the live game (tasks ZOMBIE-TESTBED-LIVE, DEBUG-POPULATION): a game started with `-debug` is the normal game with the debug tools on; its
//! population is the sandbox option's, and these tests set the option to none for an empty field. A tester's command places an inert zombie near the player, the
//! zombie is in the list of bodies the window draws with the pose of its simulated animation, and a debug hit makes it stagger, fall, lie and die. A game
//! started without `-debug` takes no such command.

use std::time::Duration;

use pz_actors::combat::zombie_armour::ArmourRules;
use pz_actors::{ZombieClothes, ZombieKind};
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
use pz_actors::body_health::body_state::BodyHealth;
use pz_actors::body_parts::Injuries;
use pz_actors::combat::zombie_wound::ZombieWoundKind;
use pz_zombies::logic::population::options::NO_ZOMBIES_LEVEL;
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

	/// The number a chunk returns.
	fn number(
		&self,
		chunk: &str,
	) -> f64 {
		match self.menu.host().lua().eval(chunk, "=zombie-live").expect("the chunk runs").first() {
			Some(pz_lua::Value::Number(number)) => *number,
			other => panic!("a number was expected: {other:?}"),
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
	let mut options = MenuOptions::from_store(&run.options.client, Some(cache.clone()))
		.with_debug_mode(run.debug_mode);
	// the sandbox option `Zombies` at none: the field is empty but for what a test places
	options.new_game_zombies = Some(NO_ZOMBIES_LEVEL);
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
/// on a zombie skin, in the idle pose its animation made; the sandbox option leaves no population.
#[test]
fn a_placed_zombie_is_simulated_and_in_the_draw_list() {
	let Some(mut game) = started(true) else {
		return;
	};
	assert_eq!(game.zombie_count(), 0, "the sandbox option at none leaves no zombie population");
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

// ledger: weapon.melee.roll.armour.001
// spec weapon-melee WM8a, clothing-outfits O3 to O9: the simulation draws a zombie's garments once and the window draws what was drawn: the garments of the
// record are the outfit's draws (differing from zombie to zombie), a `worn=` list overrides them, and the record is what the swing's armour reads.
#[test]
fn a_zombie_wears_the_garments_the_simulation_drew_and_a_worn_list_overrides_them() {
	let Some(mut game) = started(true) else {
		return;
	};
	assert!(game.commands("place 3 0 health=2 outfit=Generic01"));
	assert!(game.commands("place 3 1 health=2 outfit=Generic01"));
	assert!(game.commands("place 3 2 health=2 worn=Base.Jumper_VNeck,Base.Jacket_WhiteTINT"));
	game.frames(10);
	let placed = game.placed();
	assert_eq!(placed.len(), 3);
	let clothes = |game: &Game, zombie| {
		game.game()
			.with_world(|world, _| (*world.get::<&ZombieClothes>(zombie).expect("clothes")).clone())
			.expect("the world")
	};
	let outfit: Vec<ZombieClothes> = placed[..2].iter().map(|zombie| clothes(&game, *zombie)).collect();
	for clothes in &outfit {
		let types = clothes.worn.types();
		assert!(types.len() >= 3, "the default pants, shoes and a top at least: {types:?}");
		assert_eq!(clothes.armour.garment_count(), types.len());
	}
	let pinned = clothes(&game, placed[2]);
	assert_eq!(pinned.worn.types(), ["Base.Jumper_VNeck", "Base.Jacket_WhiteTINT"]);
	// a jacket over a jumper at the upper arm (part 4): 0.45, or 0.9 when a hole took the jacket there, or 1 with both holed
	let factor = pinned.armour.factor_at(4, &ArmourRules::STOCK);
	assert!([0.45, 0.9, 1.0].iter().any(|expected| (factor - expected).abs() < 1e-4), "{factor}");
	let bodies = game.game().other_bodies().expect("a debug game lists its zombies");
	assert!(bodies.iter().all(|body| body.look.is_some()), "every zombie is drawn from its record");
	// a zombie with an outfit and no clothes (one the population made) is dressed by the zombies stage
	let undressed = placed[0];
	game.menu.current_game_mut().expect("a game is played").with_runner(|runner| {
		runner.world.remove_one::<ZombieClothes>(undressed).expect("it had clothes");
	});
	game.frames(5);
	assert!(clothes(&game, undressed).worn.types().len() >= 3, "the stage dressed it");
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
/// lands 33 updates later; the landing wounds the played character (or the roll or the clothes stop it), and once a wound is made `getBodyDamage():getHealth()` reads below
/// 100 with the wound on one part, of the kind drawn. A wall-less open room: nothing stops the bite.
// ledger: sim.danger.wound.roll.001, sim.danger.landing.damage.001
#[test]
fn an_active_zombie_attacks_the_player_and_the_bite_lands_33_updates_later_and_wounds_it() {
	let Some(mut game) = started(true) else {
		return;
	};
	let player = game.game().player();
	assert!(game.commands("place -3 0 health=3 active speed=fast"));
	game.frames(10);
	let zombie = game.placed()[0];
	let mut attack_began = None;
	let mut range = None;
	let mut bite_after = None;
	let mut wound = None;
	for update in 0..(30 * UPDATES_PER_SECOND) {
		game.frames(1);
		if let FightState::Attacking { since, .. } = game.fight(zombie)
			&& attack_began.is_none()
		{
			attack_began = Some((update, since));
			let at = game.game().player_at().expect("a place");
			let zombie_at = game
				.game()
				.with_world(|world, _| *world.get::<&Position>(zombie).expect("a place"))
				.expect("the world");
			range = Some((zombie_at.x - at.x).hypot(zombie_at.y - at.y));
		}
		let events: Vec<FightEvent> =
			game.game().runner().resources.read::<FightEvents>().expect("events").events().to_vec();
		if let Some((began, _)) = attack_began {
			let landed = events
				.iter()
				.any(|event| matches!(event, FightEvent::BiteLanded { victim, .. } if *victim == player));
			if landed && bite_after.is_none() {
				bite_after = Some(update - began);
			}
		}
		wound = wound.or_else(|| {
			events.iter().find_map(|event| match event {
				FightEvent::WoundMade { victim, part, kind } if *victim == player => Some((*part, *kind)),
				_ => None,
			})
		});
		if wound.is_some() {
			break;
		}
	}
	let range = range.unwrap_or_else(|| {
		panic!("the zombie never attacked: player {:?}, fight {:?}", game.game().player_at(), game.fight(zombie))
	});
	assert!((range - 0.683).abs() < 0.05, "it attacked from {range} squares");
	assert_eq!(bite_after, Some(BITE_UPDATES), "the first bite landed 33 updates after the attack began");
	let (part, kind) = wound.expect("a landed bite wounded the player within 30 seconds");
	let (health, injury) = game
		.game()
		.with_world(|world, _| {
			let injuries = world.get::<&Injuries>(player).expect("injuries");
			(world.get::<&BodyHealth>(player).expect("a body").overall, *injuries.part(part))
		})
		.expect("the world");
	assert!(health < 100.0, "the body's health after the wound: {health}");
	let (time, bleeds) = match kind {
		ZombieWoundKind::Scratch => (injury.scratch_time, false),
		ZombieWoundKind::Laceration => (injury.cut_time, true),
		ZombieWoundKind::Bite => (injury.bite_time, true),
	};
	assert!(time > 0.0 && injury.health < 100.0, "{part:?} {kind:?}: {injury:?}");
	assert_eq!(injury.bleeding_time > 0.0, bleeds, "{part:?} {kind:?} bleeding {}", injury.bleeding_time);
	assert!(
		match kind {
			ZombieWoundKind::Scratch => (7.0..=15.0).contains(&time),
			ZombieWoundKind::Laceration => (10.0..=20.0).contains(&time),
			ZombieWoundKind::Bite => (50.0..=80.0).contains(&time),
		},
		"the healing time of W1: {time}"
	);
	let read = game
		.menu
		.host()
		.lua()
		.eval("return getPlayer():getBodyDamage():getHealth()", "=zombie-live")
		.expect("the chunk runs");
	let pz_lua::Value::Number(lua_health) = read[0] else {
		panic!("a number was expected: {read:?}");
	};
	assert!(lua_health < 100.0, "the Lua read of the health: {lua_health}");
}

/// A character in god mode (set by the Lua call in a debug game) takes the bite's reaction and no wound, however many bites land (spec zombie-crowd CR6).
// ledger: zombie.attack.dragdown.001
#[test]
fn a_character_in_god_mode_is_bitten_and_not_wounded() {
	let Some(mut game) = started(true) else {
		return;
	};
	game.lua("getPlayer():setGodMod(true)");
	let read = game
		.menu
		.host()
		.lua()
		.eval("return getPlayer():isGodMod()", "=zombie-live")
		.expect("the chunk runs");
	assert!(matches!(read[0], pz_lua::Value::Bool(true)), "{read:?}");
	let player = game.game().player();
	assert!(game.commands("place -3 0 health=3 active speed=fast"));
	let mut bites = 0;
	for _ in 0..(10 * UPDATES_PER_SECOND) {
		game.frames(1);
		bites += game
			.game()
			.runner()
			.resources
			.read::<FightEvents>()
			.expect("events")
			.events()
			.iter()
			.filter(|event| matches!(event, FightEvent::BiteHarmless { victim, .. } if *victim == player))
			.count();
	}
	assert!(bites >= 2, "the zombie bit the player {bites} times");
	let health = game
		.game()
		.with_world(|world, _| world.get::<&BodyHealth>(player).expect("a body").overall)
		.expect("the world");
	assert_eq!(health, 100.0, "no wound: {health}");
}

/// A player at health 1 that holds a bat and an axe is bitten by a placed active zombie: it dies, the hands are emptied onto its square (two items on the
/// floor), the dead moodle shows, and one body of a player lies on the square with the other items of the inventory (spec player-death PE3 to PE6).
// ledger: sim.danger.death.chain.001, sim.player.death.hands.001, sim.player.death.body.001, ui.searchmode.switch.001
#[test]
fn a_player_at_health_one_dies_of_a_bite_and_leaves_a_body_with_its_items() {
	let Some(mut game) = started(true) else {
		return;
	};
	let player = game.game().player();
	game.lua(
		"local p = getPlayer() local inv = p:getInventory() \
		 p:setPrimaryHandItem(inv:AddItem('Base.BaseballBat')) p:setSecondaryHandItem(inv:AddItem('Base.Axe')) \
		 inv:AddItem('Base.Hammer') inv:AddItem('Base.Screwdriver') \
		 zl_carried = inv:getItems():size() zl_order = '' \
		 Events.OnCharacterDeath.Add(function(c) zl_order = zl_order .. 'C' .. (c:getPrimaryHandItem() and 'full' or 'empty') end) \
		 Events.OnPlayerDeath.Add(function(c) zl_order = zl_order .. 'P' .. (c:getPrimaryHandItem() and 'full' or 'empty') end) \
		 Events.OnDeadBodySpawn.Add(function(b) zl_order = zl_order .. 'B' end)",
	);
	let carried = game.number("return zl_carried");
	game.menu.current_game_mut().expect("a game is played").with_runner(|runner| {
		let mut injuries = runner.world.get::<&mut Injuries>(player).expect("injuries");
		injuries.reduce_general_health(99.0);
		let mut body = runner.world.get::<&mut BodyHealth>(player).expect("a body");
		body.overall = injuries.overall_health();
	});
	assert!(game.commands("place -3 0 health=3 active speed=fast"));
	let mut died = false;
	for _ in 0..(40 * UPDATES_PER_SECOND) {
		game.frames(1);
		died = game
			.game()
			.with_world(|world, _| world.get::<&BodyHealth>(player).expect("a body").death.dead)
			.expect("the world");
		if died && game.number("return getPlayer():isOnDeathDone() and 1 or 0") == 1.0 {
			break;
		}
	}
	assert!(died, "the player at health 1 died of the bites");
	game.frames(1);
	game.lua(
		"local p = getPlayer() local sq = p:getSquare() \
		 zl_dead = p:isDead() and 1 or 0 zl_hand = (p:getPrimaryHandItem() == nil and p:getSecondaryHandItem() == nil) and 1 or 0 \
		 zl_floor = sq:getWorldObjects():size() zl_bodies = sq:getStaticMovingObjects():size() \
		 local body = sq:getStaticMovingObjects():get(0) \
		 zl_body_items = body:getContainer():getItems():size() zl_is_player = body:isPlayer() and 1 or 0 zl_zombie = body:isZombie() and 1 or 0 \
		 zl_reanimate = body:getReanimateTime() zl_left = p:getInventory():getItems():size() \
		 zl_dead_moodle = p:getMoodles():getMoodleLevel(MoodleType.DEAD)",
	);
	// PE3: the character-death event fires first with the hands still full, then the hands are emptied, then the player-death event; the body follows.
	let order = game.menu.host().lua().eval("return zl_order", "=zombie-live").expect("the chunk runs");
	assert!(matches!(order.first(), Some(v) if v.as_text().as_deref() == Some("CfullPemptyB")), "{order:?}");
	assert_eq!(game.number("return zl_dead"), 1.0);
	assert_eq!(game.number("return zl_hand"), 1.0, "both hands are empty");
	assert_eq!(game.number("return zl_floor"), 2.0, "the bat and the axe lie on the floor square");
	assert_eq!(game.number("return zl_bodies"), 1.0);
	assert_eq!(game.number("return zl_is_player"), 1.0);
	assert_eq!(game.number("return zl_zombie"), 0.0);
	assert_eq!(game.number("return zl_body_items"), carried - 2.0, "the other items are in the body");
	assert_eq!(game.number("return zl_left"), 0.0, "the character is left with an empty inventory");
	assert!(game.number("return zl_reanimate") >= -1.0);
	assert_eq!(game.number("return zl_dead_moodle"), 4.0);
	// the shipped Lua's own listeners of the death event ran without a raise (the search manager asks the engine's search mode for its switch)
	let raised: Vec<String> = game.game().lua_errors().to_vec();
	assert!(raised.is_empty(), "the death event raised: {raised:?}");
}

/// The game screen's root list has the four moodle panels, the first player's last; the first panel follows the played body: a panic statistic above 30 shows the
/// Panic moodle, food sickness at 60 the Sick moodle in the stock's order (Sick before Panic), and the kill shows Dead alone (spec body-and-moodles BM1, BM7, BM8).
// ledger: ui.body.moodle.layout.001, ui.body.moodle.levels.001
#[test]
fn the_moodle_panel_follows_the_played_body() {
	use pz_lua_api::MoodleKind;
	let Some(mut game) = started(true) else {
		return;
	};
	let roots = game.number(
		"local n = 0 local roots = UIManager.getUI() for i = 0, roots:size() - 1 do \
		 if roots:get(i) == UIManager.getMoodleUI(0) or roots:get(i) == UIManager.getMoodleUI(1) or roots:get(i) == UIManager.getMoodleUI(2) \
		 or roots:get(i) == UIManager.getMoodleUI(3) then n = n + 1 end end return n",
	);
	assert_eq!(roots, 4.0, "the four panels are in the root list");
	game.lua(
		"local stats = getPlayer():getStats() stats:set(CharacterStat.PANIC, 40) stats:set(CharacterStat.FOOD_SICKNESS, 60)",
	);
	game.frames(UPDATES_PER_SECOND);
	let order = |game: &Game| -> Vec<MoodleKind> {
		let client = game.menu.host().client();
		let first = client.moodle_panels.borrow()[0];
		client.moodle_panel_states.borrow().get(&first).map(|panel| panel.order.clone()).unwrap_or_default()
	};
	assert_eq!(order(&game), vec![MoodleKind::Sick, MoodleKind::Panic]);
	game.lua("getPlayer():Kill(nil)");
	game.frames(UPDATES_PER_SECOND);
	assert_eq!(order(&game), vec![MoodleKind::Dead]);
}

/// A health panel made for the player answers the damage text of the player's overall body health, from "OK" at 100 to "Deceased" at 0 (spec widgets-java V5: the
/// measured strings above 90, 80, 70, 60, 50, 40, 20, 10 and 0).
// ledger: ui.body.health.bar.001
#[test]
fn the_health_panels_damage_text_follows_the_players_body() {
	let Some(mut game) = started(true) else {
		return;
	};
	game.lua("zl_panel = NewHealthPanel.new(0, 0, getPlayer())");
	let text = |game: &Game| -> String {
		let values = game
			.menu
			.host()
			.lua()
			.eval("return zl_panel:getDamageStatusString()", "=zombie-live")
			.expect("the chunk runs");
		values.first().and_then(pz_lua::Value::as_text).expect("a text").to_string()
	};
	let player = game.game().player();
	let mut lose = |game: &mut Game, points: f64| {
		game.menu.current_game_mut().expect("a game is played").with_runner(|runner| {
			let mut injuries = runner.world.get::<&mut Injuries>(player).expect("injuries");
			injuries.reduce_general_health(points);
			let mut body = runner.world.get::<&mut BodyHealth>(player).expect("a body");
			body.overall = injuries.overall_health();
		});
	};
	assert_eq!(text(&game), "OK");
	for (points, wanted) in [
		(5.0, "Slight damage"),
		(10.0, "Very Minor damage"),
		(30.0, "Severe damage"),
		(40.0, "Highly Critical damage"),
		(5.0, "Terminal damage"),
		(50.0, "Deceased"),
	] {
		lose(&mut game, points);
		assert_eq!(text(&game), wanted, "after losing {points}");
	}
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

/// Without `-debug` a tester's command is not taken and the game has no zombie placed by one; the zombies it lists for the picture are the population's, and
/// the sandbox option here is none.
#[test]
fn a_game_without_debug_takes_no_zombie_commands() {
	let Some(mut game) = started(false) else {
		return;
	};
	assert!(!game.commands("place 3 0"));
	game.frames(UPDATES_PER_SECOND);
	assert!(game.game().other_bodies().is_some_and(|bodies| bodies.is_empty()));
}
