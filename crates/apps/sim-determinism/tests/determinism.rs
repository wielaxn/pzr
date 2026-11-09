//! The whole simulation on the scheduler gives one state, whatever the executor, thread count, fusion, order or search workers.

use pz_actors::placement::Position;
use pz_entities::hecs::With;
use pz_sim_determinism::census::Census;
use pz_sim_determinism::run::{self, HASH_EVERY};
use pz_sim_determinism::scene::Scene;
use pz_sim_determinism::state_hash::{PartHashes, hash_of};
use pz_sim_determinism::variation::{self, Variation};
use pz_stages::SimStage;
use pz_zombies::ZombieStats;

/// Ticks of a run.
const TICKS: u64 = 300;
/// How many times the reference run is repeated.
const REPEATS: usize = 3;

/// The hashes of a run, one per `HASH_EVERY` ticks.
fn run_hashes(variation: &Variation) -> Vec<u64> {
	run::part_hashes(variation, TICKS, |_| {}).iter().map(PartHashes::combined).collect()
}

/// Builds the scene and runs the script for all the ticks, handing back the app.
fn run_scene(variation: &Variation) -> Scene {
	run_scene_for(variation, TICKS)
}

fn run_scene_for(
	variation: &Variation,
	ticks: u64,
) -> Scene {
	run::play(variation, ticks, |_| {}, |_, _| {})
}

fn first_difference(
	reference: &[u64],
	other: &[u64],
) -> Option<u64> {
	let at = reference.iter().zip(other).position(|(a, b)| a != b)?;
	Some((at as u64 + 1) * HASH_EVERY)
}

#[test]
fn every_way_of_running_the_scene_gives_the_state_of_the_serial_run() {
	let reference = run_hashes(&Variation::REFERENCE);
	assert!(reference.windows(2).any(|pair| pair[0] != pair[1]), "the scene never changes");
	for repeat in 1..REPEATS {
		let again = run_hashes(&Variation::REFERENCE);
		assert_eq!(reference, again, "repeat {repeat} of the serial run differs from the first");
	}
	let mut failures = Vec::new();
	for other in variation::all() {
		let hashes = run_hashes(&other);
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
		"final hash {:016x} over {} variations and {} repeats",
		reference[reference.len() - 1],
		variation::all().len(),
		REPEATS
	);
}

#[test]
fn the_scene_uses_every_plugin() {
	let scene = run_scene(&Variation::REFERENCE);
	let census = Census::of(&scene.runner);
	println!("{census:#?}");
	assert!(
		census.zombies > 3 * 90 + 20,
		"the population made no zombies besides the horde: {}",
		census.zombies
	);
	assert!(census.zombies_walking > 0, "no zombie walks");
	assert_eq!(census.viewers, 3);
	assert!(census.promoted_objects > 0, "no scripted edit reached a door");
	assert!(census.loaded_chunks > 0);
	assert!(census.route_requests_made > 0, "no route was asked for");
	assert!(census.seen_memory_text_len > 100, "the players saw nothing");
}

#[test]
fn the_plans_leave_systems_side_by_side_for_the_pool_to_run() {
	let scene = Scene::new(&Variation::REFERENCE)
		.unwrap_or_else(|why| panic!("the scene did not build: {why:?}"));
	let widest = SimStage::ALL
		.iter()
		.filter_map(|&stage| scene.runner.plan(stage))
		.map(|plan| plan.tasks.widest_wave())
		.max();
	assert!(
		widest.is_some_and(|width| width > 1),
		"no stage has two chains to run at once: {widest:?}"
	);
}

#[test]
fn the_hash_notices_the_smallest_change() {
	let scene = run_scene_for(&Variation::REFERENCE, 20);
	let before = hash_of(&scene.runner);
	assert_eq!(before, hash_of(&scene.runner), "hashing twice differs");
	let mut query = scene.runner.world.query::<With<&mut Position, &ZombieStats>>();
	let place = query.iter().next().expect("a zombie");
	place.x = f64::from_bits(place.x.to_bits() + 1);
	drop(query);
	assert_ne!(before, hash_of(&scene.runner), "one bit of one position did not change the hash");
}

/// The player plugin's player, held by keys in the script, walks: it ends the run well away from where it started (the sneak, run and
/// sprint legs of the script included), and the state hash above covers its place.
#[test]
fn the_key_driven_player_walks() {
	let scene = run_scene(&Variation::REFERENCE);
	let place = scene.runner.world.get::<&Position>(scene.cast.walker).expect("the walker's place");
	let (x, y) = pz_sim_determinism::scene::PLAYER_STARTS[0];
	let from = (f64::from(x + 3) + 0.5, f64::from(y + 2) + 0.5);
	let travelled = (place.x - from.0).hypot(place.y - from.1);
	println!("the walker is {travelled:.2} squares from where it started");
	assert!(place.x != from.0 || place.y != from.1);
	assert!(travelled > 1.0, "{travelled}");
}
