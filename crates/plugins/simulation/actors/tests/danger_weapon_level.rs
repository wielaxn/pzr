//! The weapon level a victim reads in a zombie's landing and the front no-wound share it gives (spec player-danger DG4, P1.2): a bat reads the
//! perk level minus 1, a firearm reads 0 at every Aiming level. The items are the install's own scripts; the test is skipped without them.

use pz_actors::body_health::danger_options::DangerOptions;
use pz_actors::body_health::new_wound::Healer;
use pz_actors::body_parts::Injuries;
use pz_actors::ecs::calls::combat::Fighter;
use pz_actors::ecs::calls::danger::weapon_level_in_hand;
use pz_actors::moodles::Moodles;
use pz_actors::perks::Perk;
use pz_actors::zombie_attack::defence::BodyDefense;
use pz_actors::zombie_attack::landing::{LandingContext, LandingOutcome, resolve_landing};
use pz_actors::zombie_attack::side::AttackSide;
use pz_actors::{Inventory, Skills};
use pz_core::WorldRng;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};

const DRAWS: u32 = 6_000;
const SIGMAS: f64 = 5.0;

/// The weapon level a victim with `perk` at `level` reads for the item `name` in the primary hand.
fn level_in_hand(scripts: &ItemEnvironment, name: &str, perk: Perk, level: u8) -> Option<u8> {
	let mut items = ItemStore::default();
	let inventory = items.add_character_inventory();
	let item = scripts.make_item(&mut items, name).expect("a script");
	items.set_hand(inventory, Hand::Primary, Some(item));
	let mut skills = Skills::new(Default::default());
	skills.set_level_debug(perk, level);
	let moodles = Moodles::new();
	let fighter = Fighter {
		skills: &skills,
		moodles: &moodles,
		inventory: Inventory {
			container: inventory,
		},
	};
	weapon_level_in_hand(&items, &fighter)
}

/// The share of 6,000 frontal landings of one zombie on a naked victim reading `weapon_level` that wound nothing.
fn front_no_wound_share(weapon_level: Option<u8>, seed: u64) -> f64 {
	let context = LandingContext {
		side: AttackSide::Front,
		attackers: 1,
		weapon_level,
		thick_skinned: false,
		thin_skinned: false,
		healer: Healer::Ordinary,
		zombie_inactive: false,
		zombie_can_bite: true,
		zombie_is_crawler: false,
		drag_down: false,
		options: DangerOptions::default(),
		defense: BodyDefense::naked(),
	};
	let mut rng = WorldRng::from_seed(seed);
	let none = (0..DRAWS)
		.filter(|_| {
			!matches!(
				resolve_landing(&mut Injuries::new(), &context, &mut rng),
				LandingOutcome::Wounded { .. }
			)
		})
		.count();
	none as f64 / f64::from(DRAWS)
}

fn within_five_sigma(share: f64, model: f64) -> bool {
	let sigma = (model * (1.0 - model) / f64::from(DRAWS)).sqrt();
	(share - model).abs() <= SIGMAS * sigma
}

// ledger: sim.danger.wound.roll.001
// spec DG4, P1.2: a bat at perk 0, 3, 5 and 10 reads weapon level 0, 2, 4, 9 (A = 10, 15, 17, 21) and wounds nothing in front at 0.110, 0.160,
// 0.180 and 0.220 of the landings (5 sigma at 6,000); the stock read 0.109, 0.157, 0.174, 0.210.
#[test]
fn a_bat_in_hand_lowers_the_front_no_wound_share_by_the_perk_level_minus_one() {
	let Ok(install) = pz_probe_kit::config::oracle_install() else {
		eprintln!("skipped: no install configured");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the install's item scripts");
	for (perk, level, model) in [(0, 0, 0.110), (3, 2, 0.160), (5, 4, 0.180), (10, 9, 0.220)] {
		let read = level_in_hand(&scripts, "Base.BaseballBat", Perk::Blunt, perk);
		assert_eq!(read, Some(level), "bat at perk {perk}");
		let share = front_no_wound_share(read, 700 + u64::from(perk));
		assert!(
			within_five_sigma(share, model),
			"perk {perk}: {share} against {model}"
		);
	}
}

// ledger: sim.danger.wound.roll.001
// spec P1.2: a pistol reads weapon level 0 and modifier -5 at every Aiming level, so a frontal landing wounds nothing in 0.110 of the cases at
// Aiming 0 and at Aiming 10, even with a high Blunt skill.
#[test]
fn a_firearm_reads_level_zero_at_every_aiming_level() {
	let Ok(install) = pz_probe_kit::config::oracle_install() else {
		eprintln!("skipped: no install configured");
		return;
	};
	let scripts = ItemEnvironment::load_install(&install).expect("the install's item scripts");
	for aiming in [0, 10] {
		let read = level_in_hand(&scripts, "Base.Pistol", Perk::Aiming, aiming);
		assert_eq!(read, Some(0), "pistol at Aiming {aiming}");
		let share = front_no_wound_share(read, 710 + u64::from(aiming));
		assert!(within_five_sigma(share, 0.110), "Aiming {aiming}: {share}");
	}
	assert_eq!(
		level_in_hand(&scripts, "Base.Pistol", Perk::Blunt, 10),
		Some(0)
	);
}
