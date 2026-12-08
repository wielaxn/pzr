//! A scheduled game whose player holds a melee weapon and aims east, with characters to swing at (tasks WPN-7 and WPN-8).

#![allow(dead_code)]

use std::sync::{Arc, OnceLock};

use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::logic::held_hands::{HandsHeld, RANGED_WEAPON_VARIABLE, WEAPON_VARIABLE};
use pz_actors::logic::stats::BodyStats;
use pz_actors::logic::stats::Stat;
use pz_actors::looks::install_world::AppearanceWorld;
use pz_actors::placement::{Facing, Position};
use pz_actors::{
	AttackReport, AttackReports, BareHandsWeapon, CharacterVariables, HitReport, Inventory,
	MeleeDelay, MeleeTarget, NoiseMade, NoisesMade, WeaponHits, ZombieDressing,
};
use pz_animation::{ActionMachine, AnimationVariables};
use pz_core::local_config::oracle_install;
use pz_core::rng::WorldRng;
use pz_entities::hecs::Entity;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};
use pz_lua_api::LuaHost;
use pz_player::{PlayerAim, PlayerKeys, PlayerSpeedSource};

use pz_world::fake::FlatWorld;

use super::player_game::{Game, game_facing, game_in_world};

/// Updates the game settles for after the weapon is put in the hands.
pub const SETTLE_UPDATES: usize = 40;
/// More updates than the longest swing needs.
pub const MOST_UPDATES: usize = 400;

/// A settled game whose player holds `primary` (in both hands when `both`) and aims east.
pub fn game_holding(
	primary: &str,
	both: bool,
) -> Option<Game> {
	ready_game(Some(primary), both)
}

/// A settled game whose player holds nothing and aims east.
pub fn game_bare_handed() -> Option<Game> {
	ready_game(None, false)
}

/// A settled game in a world of your own whose player holds `primary` (in both hands when `both`) and faces `facing` radians (east 0, south a quarter turn).
pub fn game_holding_in_world(
	world: FlatWorld,
	facing: f64,
	primary: &str,
	both: bool,
) -> Option<Game> {
	let game = game_in_world(PlayerSpeedSource::ClipTravel, facing, world, |_| {})?;
	ready_game_of(game, Some(primary), both, facing)
}

fn ready_game(
	primary: Option<&str>,
	both: bool,
) -> Option<Game> {
	let facing = 0.0;
	ready_game_of(game_facing(PlayerSpeedSource::ClipTravel, facing)?, primary, both, facing)
}

fn ready_game_of(
	mut game: Game,
	primary: Option<&str>,
	both: bool,
	facing: f64,
) -> Option<Game> {
	let scripts = ItemEnvironment::load_install(&oracle_install().ok()?).ok()?;
	game.runner.resources.write::<BareHandsWeapon>().expect("the bare-hands weapon").0 =
		scripts.weapon_script("Base.BareHands");
	let inventory =
		game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let weapon = {
		let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
		let item = primary.map(|text| scripts.make_item(&mut items, text).expect("a script"));
		items.set_hand(inventory, Hand::Primary, item);
		items.set_hand(inventory, Hand::Secondary, item.filter(|_| both));
		HandsHeld::of_inventory(&items, inventory).weapon_type(&items)
	};
	let mut script = CharacterVariables::default();
	script.set_text(WEAPON_VARIABLE, weapon.map_or("", |kind| kind.as_text()));
	script.set_flag(RANGED_WEAPON_VARIABLE, weapon.is_some_and(|kind| kind.is_ranged()));
	game.runner.world.insert_one(game.player, script).expect("the script variables");
	let (east, south) = game.place();
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: true,
		armed: true,
		point: Some((east + 5.0 * facing.cos(), south + 5.0 * facing.sin())),
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	Some(game)
}

pub fn variables(game: &Game) -> AnimationVariables {
	(*game.runner.world.get::<&AnimationVariables>(game.player).expect("variables")).clone()
}

/// The state of the machine and its child states, as one list.
pub fn states(game: &Game) -> Vec<String> {
	let machine = game.runner.world.get::<&ActionMachine>(game.player).expect("machine");
	std::iter::once(machine.0.current.clone()).chain(machine.0.children.iter().cloned()).collect()
}

/// Holds the attack button down; [`let_go`] releases it.
pub fn press(game: &mut Game) {
	game.runner.resources.write::<PlayerKeys>().expect("the keys").attack_held = true;
}

/// Lets go of the attack button.
pub fn let_go(game: &mut Game) {
	game.runner.resources.write::<PlayerKeys>().expect("the keys").attack_held = false;
}

/// Presses the shove key.
pub fn press_shove(game: &mut Game) {
	game.runner.resources.write::<PlayerKeys>().expect("the keys").shove_presses += 1;
}

pub fn reports(game: &Game) -> Vec<AttackReport> {
	game.runner.resources.read::<AttackReports>().expect("the reports").0.clone()
}

pub fn melee_delay(game: &Game) -> f32 {
	game.runner.resources.read::<MeleeDelay>().expect("the delay").0
}

/// A character standing `distance` squares east of the player, `degrees` off the aim, looking back at the player: the swings of the game can hit it.
pub fn place_target(
	game: &mut Game,
	distance: f64,
	degrees: f64,
	posture: TargetPosture,
) -> Entity {
	let facing = std::f64::consts::PI + degrees.to_radians();
	place_target_looking(game, (distance, degrees), posture, (facing, true))
}

/// Like [`place_target`], for a character that looks along `facing` (radians) and chases the player or not (`has_target`).
pub fn place_target_looking(
	game: &mut Game,
	(distance, degrees): (f64, f64),
	posture: TargetPosture,
	(facing, has_target): (f64, bool),
) -> Entity {
	let (east, south) = game.place();
	let angle = degrees.to_radians();
	game.runner.world.spawn((
		Position {
			x: east + distance * angle.cos(),
			y: south + distance * angle.sin(),
			level: 0,
		},
		Facing(facing),
		MeleeTarget {
			posture,
			recent_hits: 0,
			health: f32::MAX,
			has_target,
		},
	))
}

/// Sets the health a character has before the next hit.
pub fn set_health(
	game: &mut Game,
	target: Entity,
	health: f32,
) {
	game.runner.world.get::<&mut MeleeTarget>(target).expect("a target").health = health;
}

/// Takes the hits the swings posted so far.
pub fn take_hits(game: &mut Game) -> Vec<HitReport> {
	std::mem::take(&mut game.runner.resources.write::<WeaponHits>().expect("the hits").0)
}

/// Takes the noises the swings made so far.
pub fn take_noises(game: &mut Game) -> Vec<NoiseMade> {
	std::mem::take(&mut game.runner.resources.write::<NoisesMade>().expect("the noises").0)
}

/// The player's endurance.
pub fn endurance(game: &Game) -> f32 {
	game.runner
		.world
		.get::<&BodyStats>(game.player)
		.expect("the body statistics")
		.get(Stat::Endurance)
}

/// Sets the player's endurance, so that no swing finds the moodle of a tired swinger.
pub fn rest(game: &mut Game) {
	game.runner
		.world
		.get::<&mut BodyStats>(game.player)
		.expect("the body statistics")
		.set(Stat::Endurance, 1.0);
}

/// What one swing did.
#[derive(Debug, Default, Clone)]
pub struct Swing {
	pub started: bool,
	pub hit_point: Option<usize>,
	/// How many collision moments the swing reported (one a swing).
	pub hit_points: usize,
	/// The attack kind the press chose, the critical flag, the floor flag and the shove flag of the press.
	pub attack_type: String,
	pub critical: bool,
	pub on_floor: bool,
	pub shoves: bool,
	/// The stomp flag of the press.
	pub stomps: bool,
	pub combat_speed: f32,
	/// The nodes playing at the collision moment.
	pub nodes: String,
	pub hits: Vec<HitReport>,
	/// The noises the swing made, and the player's endurance right after the collision moment (a swing starts at 1).
	pub noises: Vec<NoiseMade>,
	pub endurance_at_hit: f32,
	/// The player's endurance one update before the collision moment.
	pub endurance_before_hit: f32,
	/// Every attack report the swing made, in order.
	pub reports: Vec<AttackReport>,
}

/// What the swing's `Struck` report says: (killed, trains Strength, experience, bare hands).
#[derive(Debug)]
pub struct StruckFacts {
	pub killed: bool,
	pub trains_strength: bool,
	pub experience: bool,
	pub bare_hands: bool,
	pub damage_number: f32,
	pub maintenance: Option<f32>,
}

pub fn struck_of(seen: &Swing) -> Option<StruckFacts> {
	seen.reports.iter().find_map(|report| match report {
		AttackReport::Struck {
			killed,
			trains_strength,
			experience,
			bare_hands,
			damage_number,
			maintenance,
			..
		} => Some(StruckFacts {
			killed: *killed,
			trains_strength: *trains_strength,
			experience: *experience,
			bare_hands: *bare_hands,
			damage_number: *damage_number,
			maintenance: *maintenance,
		}),
		_ => None,
	})
}

/// Presses the attack button once and runs until the swing has ended, then waits for the melee delay to run out.
pub fn swing(game: &mut Game) -> Swing {
	attack_with(game, press)
}

/// Presses the shove key once and runs until the shove or stomp has ended, then waits for the melee delay to run out.
pub fn shove(game: &mut Game) -> Swing {
	attack_with(game, press_shove)
}

fn attack_with(
	game: &mut Game,
	pressing: fn(&mut Game),
) -> Swing {
	rest(game);
	take_hits(game);
	take_noises(game);
	pressing(game);
	let mut seen = Swing::default();
	let mut was_playing = false;
	let mut previous_endurance = endurance(game);
	for update in 0..MOST_UPDATES {
		game.tick();
		let_go(game);
		let before_this_update = std::mem::replace(&mut previous_endurance, endurance(game));
		let now = variables(game);
		seen.reports.extend(reports(game));
		if reports(game).iter().any(|report| matches!(report, AttackReport::Started { .. })) {
			seen.started = true;
			seen.combat_speed = now.number("CombatSpeed");
			seen.critical = now.flag("CriticalHit");
			seen.on_floor = now.flag("AimFloorAnim");
			seen.shoves = now.flag("bDoShove");
			seen.stomps = now.flag("bDoStomp");
			seen.attack_type = now.text("AttackType");
		}
		if reports(game).iter().any(|report| matches!(report, AttackReport::HitPoint { .. })) {
			seen.hit_point.get_or_insert(update);
			seen.hit_points += 1;
			seen.nodes = game.nodes();
			seen.endurance_at_hit = previous_endurance;
			seen.endurance_before_hit = before_this_update;
		}
		seen.hits.extend(take_hits(game));
		seen.noises.extend(take_noises(game));
		if now.flag("AttackAnim") || now.flag("ShoveAnim") || now.flag("StompAnim") {
			was_playing = true;
		} else if was_playing || (!seen.started && update > 4) {
			break;
		}
	}
	let mut waited = 0;
	while melee_delay(game) > 0.0 || variables(game).flag("initiateAttack") {
		game.tick();
		seen.hits.extend(take_hits(game));
		seen.noises.extend(take_noises(game));
		waited += 1;
		if waited > 120 {
			break;
		}
	}
	seen
}

/// What dresses a zombie: the install's clothing files and the body locations and default clothing the shipped Lua builds. Made once for the test program;
/// `None` (with a message) without an install.
pub fn zombie_dressing() -> Option<&'static ZombieDressing> {
	static DRESSING: OnceLock<Option<ZombieDressing>> = OnceLock::new();
	DRESSING
		.get_or_init(|| {
			let install =
				oracle_install().ok().filter(|path| path.join("media/lua/shared").is_dir())?;
			let lua = LuaHost::boot(&install, None).ok()?;
			let locations = lua.body_locations().human()?.clone();
			Some(ZombieDressing::new(
				Arc::new(AppearanceWorld::load(&install).ok()?),
				locations,
				lua.default_clothing(),
			))
		})
		.as_ref()
}

/// The outfit of the zombies the stock's probes swung at.
pub const GENERIC_OUTFIT: &str = "Generic01";

/// The world seed the test zombies' clothes are drawn under.
const CLOTHES_SEED: u64 = 0x2026_1122;

/// Dresses the character in a fresh zombie's clothes of `outfit` (male, the draw of number `serial`): the garments and the holes of a zombie made just now.
pub fn dress_target(
	game: &mut Game,
	target: Entity,
	outfit: &str,
	serial: u64,
) {
	let dressing = zombie_dressing().expect("the zombie dressing");
	let clothes =
		dressing.dress_outfit(outfit, false, &mut WorldRng::for_stream(CLOTHES_SEED, serial));
	game.runner.world.insert_one(target, clothes).expect("the target exists");
}
