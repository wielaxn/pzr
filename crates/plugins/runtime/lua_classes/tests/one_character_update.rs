//! `player:update()` for one character among several: only that character's body moves, and every handle stays valid.

use pz_actors::CharacterSpec;
use pz_actors::headless::{CharacterHost, HostSetup};
use pz_actors::logic::stats::Stat;
use pz_lua_classes::sim_api::WorldCalls;

const EXAMPLE_RAW_MULTIPLIER: f64 = 4.5;

#[test]
fn updating_one_character_leaves_the_others_alone() {
	let mut host = CharacterHost::new(1, HostSetup::default());
	host.fix_raw_multiplier(Some(EXAMPLE_RAW_MULTIPLIER));
	let first = host.spawn_character(CharacterSpec::default());
	let second = host.spawn_character(CharacterSpec::default());

	host.update_one(first).expect("the character is in the world");

	assert!(host.stat(first, Stat::Hunger).unwrap() > 0.0);
	assert_eq!(host.stat(second, Stat::Hunger).unwrap(), 0.0);
}

#[test]
fn the_character_keeps_its_entity_and_its_inventory_after_the_update() {
	let mut host = CharacterHost::new(1, HostSetup::default());
	let first = host.spawn_character(CharacterSpec::default());
	let second = host.spawn_character(CharacterSpec::default());
	let inventory = host.inventory_of(first).unwrap();

	host.update_one(first).unwrap();
	host.update_one(second).unwrap();

	assert_eq!(host.inventory_of(first).unwrap(), inventory);
	assert!(host.runner.world.contains(first));
	assert!(host.runner.world.contains(second));
}

#[test]
fn a_character_that_is_not_in_the_world_is_an_error() {
	let mut host = CharacterHost::new(1, HostSetup::default());
	let gone = host.spawn_character(CharacterSpec::default());
	host.runner.world.despawn(gone).unwrap();
	assert!(host.update_one(gone).is_err());
}
