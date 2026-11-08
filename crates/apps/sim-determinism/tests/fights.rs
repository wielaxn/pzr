//! The fight on the scheduler gives one state, whatever the executor, thread count, fusion, order or search workers: zombies that reach
//! three players lunge, attack, are hit, knocked down and killed, wound the players, eat one that is down, and break a window and a
//! door (ecs.md, the fight section).

use pz_sim_determinism::fight_scene::{self, FightCensus, HASH_EVERY};
use pz_sim_determinism::variation::{self, Variation};

/// Ticks of a run: enough for the zombies of the ring to arrive and for 167 thumps to break the door.
const TICKS: u64 = 900;
/// How many times the reference run is repeated.
const REPEATS: usize = 3;

fn first_difference(
	reference: &[u64],
	other: &[u64],
) -> Option<u64> {
	let at = reference.iter().zip(other).position(|(a, b)| a != b)?;
	Some((at as u64 + 1) * HASH_EVERY)
}

#[test]
fn every_way_of_running_the_fight_gives_the_state_of_the_serial_run() {
	let reference = fight_scene::hashes(&Variation::REFERENCE, TICKS);
	assert!(reference.windows(2).any(|pair| pair[0] != pair[1]), "the scene never changes");
	for repeat in 1..REPEATS {
		let again = fight_scene::hashes(&Variation::REFERENCE, TICKS);
		assert_eq!(reference, again, "repeat {repeat} of the serial run differs from the first");
	}
	let mut failures = Vec::new();
	for other in variation::all() {
		let hashes = fight_scene::hashes(&other, TICKS);
		if hashes != reference {
			failures.push(format!(
				"{}: first difference at tick {:?}",
				other.name,
				first_difference(&reference, &hashes)
			));
		}
	}
	assert!(failures.is_empty(), "state differs from the serial run:\n{}", failures.join("\n"));
	println!(
		"final fight hash {:016x} over {} variations and {} repeats",
		reference[reference.len() - 1],
		variation::all().len(),
		REPEATS
	);
}

#[test]
fn the_scene_fights() {
	let scene = fight_scene::play(&Variation::REFERENCE, TICKS, |_, _| {});
	let census = FightCensus::of(&scene.runner);
	println!("{census:#?}");
	assert_eq!(census.zombies, 60);
	assert!(census.lunging_or_attacking > 0, "no zombie fights at the end");
	assert!(census.dead > 0, "no zombie died");
	assert!(census.eating > 0, "no zombie eats the player that is down");
	assert!(census.wounded_parts > 0, "no wound landed");
	assert!(census.events > 100, "few events: {}", census.events);
	assert!(census.window_health.is_some_and(|health| health <= 0), "the window held: {census:?}");
	assert!(census.door_removed, "the door held");
}
