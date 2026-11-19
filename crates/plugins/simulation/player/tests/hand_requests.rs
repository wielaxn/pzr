//! What the player's movement asks of the hands (spec weapon-equip WE12, WE16): a landing harder than a light one asks for the items of both hands to be
//! dropped, and a weapon at condition 0 in the primary hand is let go of while the player aims. The landing rule is measured on the stock (a fall from
//! 1.6 and 2.6 levels dropped both hands, from 0.4 to 1.45 levels none: 28 falls); the broken weapon's release is measured (ledger `weapon.equip.leave.001`: the stock took a bat in both hands, a hammer and a
//! loaded pistol at condition 0 out of the hands within 20 updates of the aim key held, before any press).

mod support;

use support::{PlayerApp, floor_with};

use pz_actors::Inventory;
use pz_actors::placement::Position;
use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};
use pz_player::{HandDropCause, HandRequest, HandRequests, PlayerAim};

const START: (f64, f64) = (30.5, 30.5);
const TICKS_TO_LAND: usize = 240;

fn app() -> PlayerApp {
	PlayerApp::new(floor_with(&[]), START).at_rate(60.0)
}

/// The requests the app's ticks made so far, taken out.
fn requests(app: &mut PlayerApp) -> Vec<HandRequest> {
	std::mem::take(&mut app.runner.resources.write::<HandRequests>().expect("the requests").0)
}

/// Lets the player fall from `levels` above the floor and ticks long enough for the landing.
fn fall_from(
	app: &mut PlayerApp,
	levels: i32,
) {
	fall_from_height(app, f64::from(levels));
}

/// The same from a height in levels that need not be whole.
fn fall_from_height(
	app: &mut PlayerApp,
	height: f64,
) {
	let level = height.floor();
	app.runner.world.get::<&mut Position>(app.player).expect("a position").level = level as i32;
	app.runner.world.get::<&mut pz_player::Height>(app.player).expect("a height").above_level = height - level;
	for _ in 0..TICKS_TO_LAND {
		app.tick();
	}
	assert_eq!(app.level(), 0, "the player landed");
	let height = app.runner.world.get::<&pz_player::Height>(app.player).expect("a height");
	assert!(height.fall.is_none() && height.above_level == 0.0, "the player stands on the floor");
}

#[test]
fn a_hard_landing_asks_to_drop_the_hands() {
	let mut app = app();
	fall_from(&mut app, 2);
	assert_eq!(
		requests(&mut app),
		vec![HandRequest::DropHands {
			player: app.player,
			cause: HandDropCause::HardLanding
		}]
	);
}

/// The heights of the stock's probe: both hands dropped from 1.6 and 2.6, none from 0.4, 1.0, 1.15, 1.3 and 1.45.
#[test]
fn the_fall_drops_the_hands_from_1_6_levels_and_not_from_1_45() {
	for height in [0.4, 1.0, 1.15, 1.3, 1.45] {
		let mut app = app();
		fall_from_height(&mut app, height);
		assert_eq!(requests(&mut app), vec![], "a fall from {height} levels");
	}
	for height in [1.6, 2.6] {
		let mut app = app();
		fall_from_height(&mut app, height);
		assert_eq!(
			requests(&mut app),
			vec![HandRequest::DropHands {
				player: app.player,
				cause: HandDropCause::HardLanding
			}],
			"a fall from {height} levels"
		);
	}
}

#[test]
fn a_light_landing_asks_nothing() {
	let mut app = app();
	fall_from(&mut app, 1);
	assert_eq!(requests(&mut app), vec![]);
}

/// Gives the player the install's item `name` in the primary hand at condition `condition`; none when the install is not on this machine.
fn armed_with(
	app: &mut PlayerApp,
	name: &str,
	condition: i32,
) -> Option<()> {
	let install = oracle_install().ok()?;
	let scripts = ItemEnvironment::load_install(&install).ok()?;
	let inventory = app.runner.world.get::<&Inventory>(app.player).ok()?.container;
	let mut items = app.runner.resources.write::<ItemStore>()?;
	let weapon = scripts.make_item(&mut items, name).ok()?;
	items.item_mut(weapon).condition_mut().set_current(condition);
	items.set_hand(inventory, Hand::Primary, Some(weapon));
	Some(())
}

fn aim(app: &mut PlayerApp) {
	*app.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: true,
		..PlayerAim::default()
	};
}

#[test]
fn aiming_with_a_weapon_at_condition_0_asks_to_let_go_of_it() {
	let mut app = app();
	if armed_with(&mut app, "Base.Hammer", 0).is_none() {
		println!("SKIP: no install on this machine");
		return;
	}
	app.tick();
	assert_eq!(requests(&mut app), vec![], "nothing is asked before the aim key is held");
	aim(&mut app);
	app.tick();
	assert_eq!(
		requests(&mut app),
		vec![HandRequest::ReleaseBrokenWeapon {
			player: app.player
		}]
	);
}

#[test]
fn aiming_with_a_weapon_that_has_condition_asks_nothing() {
	let mut app = app();
	if armed_with(&mut app, "Base.Hammer", 5).is_none() {
		println!("SKIP: no install on this machine");
		return;
	}
	aim(&mut app);
	app.tick();
	assert_eq!(requests(&mut app), vec![]);
}

#[test]
fn aiming_with_a_broken_item_that_is_no_weapon_asks_nothing() {
	let mut app = app();
	if armed_with(&mut app, "Base.Apple", 0).is_none() {
		println!("SKIP: no install on this machine");
		return;
	}
	aim(&mut app);
	app.tick();
	assert_eq!(requests(&mut app), vec![]);
}
