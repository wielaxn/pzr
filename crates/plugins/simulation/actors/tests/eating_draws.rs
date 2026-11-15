//! The two draws of eating (spec sim/eating.md): which wild berry and mushroom are poisonous in a world (E7), and which dose a rotten food gives
//! at each bite (E8). Needs the install's item scripts; skipped without them.

mod scenario;

use std::sync::{Arc, OnceLock};

use pz_actors::extra_stats::{ExtraStat, ExtraStats};
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::{CharacterSpec, SimOptions};
use pz_items::environment::ItemEnvironment;
use scenario::install_inputs;

/// The install's item scripts, read once for every world of the tests.
fn scripts() -> Option<Arc<ItemEnvironment>> {
	static SCRIPTS: OnceLock<Option<Arc<ItemEnvironment>>> = OnceLock::new();
	SCRIPTS.get_or_init(|| install_inputs().ok().and_then(|inputs| inputs.item_data)).clone()
}

fn world(seed: u64) -> Option<CharacterHost> {
	let setup = HostSetup {
		options: SimOptions::default(),
		item_data: scripts(),
		..HostSetup::default()
	};
	Some(CharacterHost::new(seed, setup))
}

fn poison_power(
	world: &mut CharacterHost,
	name: &str,
) -> f32 {
	let item = world.instance_item(name).expect("the item exists");
	world.items().item(item).food().expect("a food").poison_power()
}

#[test]
fn exactly_one_generic_berry_and_one_generic_mushroom_are_poisonous_in_each_world() {
	let mut poisonous_berries = std::collections::BTreeSet::new();
	for seed in 0..40 {
		let Some(mut world) = world(seed).filter(|_| scripts().is_some()) else {
			eprintln!("skipped: the install's item scripts are not available");
			return;
		};
		let berries: Vec<f32> =
			(1..=5).map(|n| poison_power(&mut world, &format!("Base.BerryGeneric{n}"))).collect();
		let mushrooms: Vec<f32> = (1..=7)
			.map(|n| poison_power(&mut world, &format!("Base.MushroomGeneric{n}")))
			.collect();
		assert_eq!(berries.iter().filter(|&&power| power == 5.0).count(), 1, "seed {seed}");
		assert_eq!(berries.iter().filter(|&&power| power == 0.0).count(), 4, "seed {seed}");
		assert_eq!(mushrooms.iter().filter(|&&power| power == 10.0).count(), 1, "seed {seed}");
		assert_eq!(mushrooms.iter().filter(|&&power| power == 0.0).count(), 6, "seed {seed}");
		poisonous_berries.insert(berries.iter().position(|&power| power == 5.0));
	}
	assert!(poisonous_berries.len() >= 3, "the poisonous berry differs between worlds");
}

#[test]
fn a_world_keeps_its_poisonous_kinds() {
	let Some(mut world) = world(3).filter(|_| scripts().is_some()) else {
		return;
	};
	let first: Vec<f32> =
		(1..=5).map(|n| poison_power(&mut world, &format!("Base.BerryGeneric{n}"))).collect();
	let again: Vec<f32> =
		(1..=5).map(|n| poison_power(&mut world, &format!("Base.BerryGeneric{n}"))).collect();
	assert_eq!(first, again);
}

/// The share of 3,000 bites of a food one day past its rotten age that gave the heavy dose (poison 8 for a whole apple, 3.2 for the light one).
#[test]
fn a_rotten_apple_gives_the_heavy_dose_one_time_in_three() {
	let Some(mut world) = world(11).filter(|_| scripts().is_some()) else {
		eprintln!("skipped: the install's item scripts are not available");
		return;
	};
	let character = world.spawn_character(CharacterSpec::default());
	let bites = 3000;
	let mut heavy = 0;
	for _ in 0..bites {
		let apple = world.instance_item("Base.Apple").expect("an apple");
		world.items_mut().item_mut(apple).food_mut().expect("a food").set_age(9.0);
		world
			.change_part(character, |extra: &mut ExtraStats| extra.set(ExtraStat::Poison, 0.0))
			.unwrap();
		world.eat(character, apple, 1.0).unwrap();
		let poison = world.part::<ExtraStats>(character).unwrap().get(ExtraStat::Poison);
		assert!((poison - 3.2).abs() < 1e-4 || (poison - 8.0).abs() < 1e-4, "poison {poison}");
		heavy += usize::from(poison > 5.0);
	}
	let share = heavy as f64 / f64::from(bites);
	let deviation = (share - 1.0 / 3.0).abs();
	assert!(
		deviation < 5.0 * (1.0_f64 / 3.0 * 2.0 / 3.0 / f64::from(bites)).sqrt(),
		"heavy share {share}"
	);
}
