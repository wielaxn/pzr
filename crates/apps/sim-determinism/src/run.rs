//! Running the scene with its script: the loop the determinism tests and the mod tests share.

use pz_entities::{App, Chaos, Runner};

use crate::scene::{Scene, SceneError};
use crate::script::Script;
use crate::state_hash::PartHashes;
use crate::variation::{CHAOS_SEED, Variation};

/// The hash is taken every this many ticks, so a difference is found near the tick where it begins.
pub const HASH_EVERY: u64 = 10;

/// Builds the scene (with the plugins `mods` adds) and runs the script for `ticks` ticks, the way `variation` says. `observe` is called
/// after every tick with the tick's number. Hands back the scene as it stands at the end.
pub fn play(
	variation: &Variation,
	ticks: u64,
	mods: impl FnOnce(&mut App),
	mut observe: impl FnMut(&Runner, u64),
) -> Scene {
	let mut scene = match Scene::with_mods(variation, mods) {
		Ok(scene) => scene,
		Err(SceneError::NoInstall(why)) => {
			panic!("the determinism run needs the local install: {why}")
		}
		Err(SceneError::World(why)) => panic!("the world did not build: {why}"),
		Err(SceneError::Plan(why)) => panic!("the plugins do not plan: {why:?}"),
	};
	let mut script = Script::new();
	let mut chaos = Chaos::new(CHAOS_SEED);
	for tick in 0..ticks {
		script.before_tick(&mut scene.runner, &scene.cast, tick);
		variation.tick(&mut scene.runner, &mut chaos);
		observe(&scene.runner, tick);
	}
	scene
}

/// The parts of the state hash of a run, one entry per `HASH_EVERY` ticks.
pub fn part_hashes(
	variation: &Variation,
	ticks: u64,
	mods: impl FnOnce(&mut App),
) -> Vec<PartHashes> {
	let mut hashes = Vec::new();
	play(variation, ticks, mods, |runner, tick| {
		if (tick + 1) % HASH_EVERY == 0 {
			hashes.push(PartHashes::of(runner));
		}
	});
	hashes
}
