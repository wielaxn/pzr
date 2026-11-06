//! Movement and combat through the tick loop and the world's public functions (spec `sim/movement-combat.md`).
//! Expected values come from the spec's examples and from the oracle's case files (cited at each test).

use pz_actors::body_parts::BodyPart;
use pz_actors::movement::MovementQuirks;
use pz_actors::stats::Stat;
use pz_sim::character::CharacterSpec;
use pz_sim::{Phase, SimMode, World, WorldConfig, WorldSetup};

fn server_world(setup: WorldSetup) -> World {
	let config = WorldConfig {
		mode: SimMode::Server,
		seed: 7,
		start_time: Default::default(),
	};
	let mut world = World::with_setup(config, setup);
	world.fix_raw_multiplier(Some(4.5));
	world
}

// Spec V2 examples: a healthy unshod character, endurance full, has walk 0.629 and run 0.5015 once updated.
#[test]
fn the_movement_phase_sets_the_speed_variables_of_every_character_each_tick() {
	let mut world = server_world(WorldSetup::default());
	let first = world.spawn_character(CharacterSpec::default());
	let second = world.spawn_character(CharacterSpec::default());
	world.set_stat(second, Stat::Endurance, 0.2).unwrap();
	world.run_ticks(3);
	let healthy = world.movement(first).unwrap().variables;
	assert!((healthy.walk - 0.629).abs() < 3e-5 && (healthy.run - 0.5015).abs() < 3e-5);
	let worn_out = world.movement(second).unwrap().variables;
	assert!(
		worn_out.walk < healthy.walk,
		"endurance level 3 slows the walk"
	);
}

// Spec V7: the added pain falls by 0.005 times the multiplier at every update; here three ticks at 4.5.
#[test]
fn added_pain_falls_by_a_little_every_tick() {
	let mut world = server_world(WorldSetup::default());
	let character = world.spawn_character(CharacterSpec::default());
	world
		.injuries_mut(character)
		.unwrap()
		.part_mut(BodyPart::UpperLegLeft)
		.additional_pain = 50.0;
	world.run_ticks(3);
	let pain = world
		.injuries(character)
		.unwrap()
		.part(BodyPart::UpperLegLeft)
		.additional_pain;
	assert!((50.0 - pain - 0.0675).abs() < 1e-4, "{pain}");
}

// The kept quirk (V2): with the switch on (the default) a barefoot character with a wounded leg walks faster.
#[test]
fn the_barefoot_wounded_quirk_is_kept_by_default_and_can_be_turned_off() {
	let walk_with = |quirks: MovementQuirks| {
		let mut world = server_world(WorldSetup {
			movement_quirks: quirks,
			..WorldSetup::default()
		});
		let character = world.spawn_character(CharacterSpec::default());
		world
			.injuries_mut(character)
			.unwrap()
			.part_mut(BodyPart::UpperLegLeft)
			.fracture_time = 5.0;
		world.run_ticks(2);
		world.movement(character).unwrap().variables.walk
	};
	let faithful = walk_with(MovementQuirks::default());
	let plain = walk_with(MovementQuirks {
		barefoot_wounded_walks_faster: false,
		..MovementQuirks::default()
	});
	assert!((faithful - 0.74).abs() < 3e-5, "the shoe factor is dropped");
	assert!((plain - 0.629).abs() < 3e-5, "the shoe factor stays");
}

// Compatibility duty (C1): a mod's change of the combat configuration is what the next read sees.
#[test]
fn the_combat_configuration_is_one_live_object_of_the_world() {
	use pz_actors::combat::CombatKey;
	let mut world = server_world(WorldSetup::default());
	assert_eq!(
		world
			.combat_config()
			.get(CombatKey::BaseWeaponDamageMultiplier),
		0.3
	);
	world
		.combat_config_mut()
		.set(CombatKey::BaseWeaponDamageMultiplier, 0.6);
	assert_eq!(
		world
			.combat_config()
			.get(CombatKey::BaseWeaponDamageMultiplier),
		0.6
	);
}

#[test]
fn the_movement_phase_runs_right_after_the_characters_phase() {
	let order: Vec<Phase> = Phase::ALL.to_vec();
	let characters = order.iter().position(|&p| p == Phase::Characters).unwrap();
	assert_eq!(order[characters + 1], Phase::Movement);
}
