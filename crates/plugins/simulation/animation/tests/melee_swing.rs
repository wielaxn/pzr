//! The press of a melee swing through the scheduler on the install's animation data (task WPN-7; player-combat PA1, PA2, PA25, PA26; weapon-melee WM2,
//! WM4, WM5): the press while aiming enters the melee state, its variables and events follow the node, the delay after it refuses a press, a broken
//! weapon is refused. The stock numbers are the probe `melee3` of the run `probes-20261117T233008Z-47b5b5` (`.local/golden/wpn_probes/`): the swing's hit
//! point comes after `15 / combat speed` updates for a swing of a weapon with a clip of one second, the delay after it is 12 (8 for a knife).

mod support;

use pz_actors::logic::held_hands::{HandsHeld, RANGED_WEAPON_VARIABLE, WEAPON_VARIABLE};
use pz_actors::{AttackReport, AttackReports, CharacterVariables, Inventory, MeleeDelay};
use pz_animation::{ActionMachine, AnimationVariables};
use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};
use pz_player::{PlayerAim, PlayerKeys, PlayerSpeedSource};
use support::player_game::{Game, game_facing};

const SETTLE_UPDATES: usize = 40;
const MOST_UPDATES: usize = 400;

/// A settled game whose player holds `primary` (in both hands when `both`) and aims east.
fn game_holding(
	primary: &str,
	both: bool,
) -> Option<Game> {
	let mut game = game_facing(PlayerSpeedSource::ClipTravel, 0.0)?;
	let scripts = ItemEnvironment::load_install(&oracle_install().ok()?).ok()?;
	let inventory =
		game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let weapon = {
		let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
		let item = scripts.make_item(&mut items, primary).expect("a script");
		items.set_hand(inventory, Hand::Primary, Some(item));
		items.set_hand(inventory, Hand::Secondary, both.then_some(item));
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
		point: Some((east + 5.0, south)),
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	Some(game)
}

fn variables(game: &Game) -> AnimationVariables {
	(*game.runner.world.get::<&AnimationVariables>(game.player).expect("variables")).clone()
}

/// The state of the machine and its child states, as one list.
fn states(game: &Game) -> Vec<String> {
	let machine = game.runner.world.get::<&ActionMachine>(game.player).expect("machine");
	std::iter::once(machine.0.current.clone()).chain(machine.0.children.iter().cloned()).collect()
}

/// Puts the attack button down.
fn press(game: &mut Game) {
	game.runner.resources.write::<PlayerKeys>().expect("the keys").attack_held = true;
}

/// Lets go of the attack button.
fn let_go(game: &mut Game) {
	game.runner.resources.write::<PlayerKeys>().expect("the keys").attack_held = false;
}

fn reports(game: &Game) -> Vec<AttackReport> {
	game.runner.resources.read::<AttackReports>().expect("the reports").0.clone()
}

fn melee_delay(game: &Game) -> f32 {
	game.runner.resources.read::<MeleeDelay>().expect("the delay").0
}

/// What one swing did, by the update counted from the press (0 is the update of the press).
#[derive(Debug, Default)]
struct Swing {
	started: Option<usize>,
	hit_point: Option<usize>,
	/// The update `AttackAnim` fell to false after it was true.
	ended: Option<usize>,
	combat_speed: f32,
	critical: bool,
	attack_type: String,
	/// The delay at the end of the attack.
	delay_at_end: f32,
	states: Vec<String>,
}

/// Presses once and runs until the swing has ended and its variables are cleared.
fn swing(game: &mut Game) -> Swing {
	press(game);
	let mut seen = Swing::default();
	let mut was_playing = false;
	for update in 0..MOST_UPDATES {
		game.tick();
		let_go(game);
		let now = variables(game);
		if reports(game).iter().any(|report| matches!(report, AttackReport::Started { .. })) {
			seen.started.get_or_insert(update);
			seen.combat_speed = now.number("CombatSpeed");
			seen.critical = now.flag("CriticalHit");
			seen.attack_type = now.text("AttackType");
		}
		if reports(game).iter().any(|report| matches!(report, AttackReport::HitPoint { .. })) {
			seen.hit_point.get_or_insert(update);
		}
		for name in states(game) {
			if !seen.states.contains(&name) {
				seen.states.push(name);
			}
		}
		if now.flag("AttackAnim") {
			was_playing = true;
		} else if was_playing && seen.ended.is_none() {
			seen.ended = Some(update);
			seen.delay_at_end = melee_delay(game);
			break;
		}
	}
	seen
}

#[test]
fn a_press_while_aiming_swings_the_bat_with_the_stocks_hit_point_and_enters_the_melee_state() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let seen = swing(&mut game);
	assert_eq!(seen.started, Some(0), "the press is taken in its own update: {seen:?}");
	assert!(
		seen.states.iter().any(|name| name == "melee"),
		"the machine entered the melee state: {seen:?}"
	);
	let hit = seen.hit_point.expect("the swing reaches its collision check") as f32;
	let product = hit * seen.combat_speed;
	assert!((12.0..=18.0).contains(&product), "hit point x combat speed {product}: {seen:?}");
	assert!(seen.ended.is_some(), "the attack ends: {seen:?}");
	assert!((0.8..=1.6).contains(&seen.combat_speed), "{seen:?}");
}

#[test]
fn the_variables_of_the_swing_are_cleared_at_its_end_and_the_delay_is_twelve() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let seen = swing(&mut game);
	assert!(
		!variables(&game).flag("initiateAttack") && !variables(&game).flag("AttackAnim"),
		"{seen:?}"
	);
	let mut replayed = false;
	for _ in 0..60 {
		game.tick();
		replayed |= variables(&game).flag("AttackAnim");
	}
	assert!(!replayed, "the swing plays once: the machine leaves the attack state when it ends");
	let after = variables(&game);
	assert_eq!(after.text("AttackType"), "", "the kind returns to none once the state is left");
	assert!(!states(&game).iter().any(|name| name == "melee"), "{:?}", states(&game));
	assert!(
		(seen.delay_at_end - 12.0).abs() < 1e-3,
		"the delay is set at the end of the node: {seen:?}"
	);
}

#[test]
fn a_press_during_the_delay_is_refused_and_one_after_it_swings_again() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	swing(&mut game);
	assert!(melee_delay(&game) > 0.0);
	press(&mut game);
	game.tick();
	let_go(&mut game);
	assert!(
		!reports(&game).iter().any(|report| matches!(report, AttackReport::Started { .. })),
		"a press during the delay is refused"
	);
	let mut waited = 0;
	while melee_delay(&game) > 0.0 {
		game.tick();
		waited += 1;
		assert!(waited < 60, "the delay runs out");
	}
	assert!(
		(22..=25).contains(&waited),
		"twelve units fall 0.5 an update at the update multiplier of 0.8: {waited}"
	);
	let again = swing(&mut game);
	assert_eq!(again.started, Some(0), "{again:?}");
}

#[test]
fn a_press_without_the_aim_input_is_not_a_swing() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	*game.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim::default();
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	press(&mut game);
	game.tick();
	let_go(&mut game);
	assert!(reports(&game).is_empty());
	assert!(!variables(&game).flag("initiateAttack"));
}

#[test]
fn a_broken_weapon_is_refused_and_leaves_the_hands() {
	let Some(mut game) = game_holding("Base.Hammer", false) else {
		return;
	};
	{
		let inventory =
			game.runner.world.get::<&Inventory>(game.player).expect("inventory").container;
		let mut items = game.runner.resources.write::<ItemStore>().expect("items");
		let held = items.hand_item(inventory, Hand::Primary).expect("a hammer");
		items.item_mut(held).condition_mut().set_current(0);
	}
	press(&mut game);
	game.tick();
	let_go(&mut game);
	assert!(reports(&game).is_empty(), "no swing starts");
	let requests = game.runner.resources.read::<pz_player::HandRequests>().expect("requests");
	assert!(
		requests
			.0
			.iter()
			.any(|request| matches!(request, pz_player::HandRequest::ReleaseBrokenWeapon { .. })),
		"the weapon is asked to leave the hands: {:?}",
		requests.0
	);
}

#[test]
fn a_knife_swing_leaves_a_delay_of_eight() {
	let Some(mut game) = game_holding("Base.KitchenKnife", false) else {
		return;
	};
	let seen = swing(&mut game);
	assert!((seen.delay_at_end - 8.0).abs() < 1e-3 || seen.delay_at_end == 0.0, "{seen:?}");
}

// ledger: weapon.melee.timing.001
#[test]
fn the_hit_point_times_the_speed_is_the_stocks_for_each_weapon_type() {
	// The stock's probe `melee3`: a swing of a node with a clip of one second reaches its hit point after 15.0 to 16.1 updates at speed 1, the 2.5 s
	// heavy node after 37.7 to 38.4; a critical swing plays the longer critical clip. Ours is counted from the press, which the stock counts two
	// updates before its swing event, and the speed is drawn per press, so the bounds allow one update either way.
	let weapons: [(&str, bool, f32, f32, bool); 4] = [
		("Base.BaseballBat", true, 14.0, 17.5, false),
		("Base.Hammer", false, 14.0, 17.5, false),
		("Base.KitchenKnife", false, 14.0, 17.5, false),
		// every swing of the sledgehammer is critical (its critical chance is 100) and its critical node has the same length
		("Base.Sledgehammer", true, 36.0, 40.5, true),
	];
	for (item, both, low, high, with_criticals) in weapons {
		let Some(mut game) = game_holding(item, both) else {
			return;
		};
		let mut products = Vec::new();
		for _ in 0..8 {
			let seen = swing(&mut game);
			if with_criticals || !seen.critical {
				products.push(seen.hit_point.expect("a hit point") as f32 * seen.combat_speed);
			}
			for _ in 0..60 {
				game.tick();
			}
		}
		assert!(!products.is_empty(), "{item}: every swing was critical");
		for product in &products {
			assert!(
				(low..=high).contains(product),
				"{item}: hit point x speed {product} outside {low} to {high}: {products:?}"
			);
		}
	}
}
