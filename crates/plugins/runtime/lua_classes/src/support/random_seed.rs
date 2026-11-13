//! The seed of the Lua host's random generator: the one behind `ZombRand`, the world's seed box and the start point and outfit draws.
//!
//! A normal start seeds it from the clock, so each launch draws another world seed, start point and outfit. Tests and harnesses pin it with
//! the number `extra-random-seed` (or use [`FIXED_RANDOM_SEED`], which the library's own starts keep).

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use pz_settings::NumberDecl;

/// The name of the number that pins the seed (`--set number.extra-random-seed=N`, the `[numbers]` table of the settings file).
pub const RANDOM_SEED: &str = "extra-random-seed";

/// The seed of a library start (a test, a probe, a harness that runs in this process): any fixed start will do, the Java generators cannot be
/// pinned (spec oracle-capabilities O2).
pub const FIXED_RANDOM_SEED: u64 = 0x5eed_c0ff_ee00_0001;

/// The value of the number that leaves the seed to the clock.
const FROM_CLOCK: f64 = 0.0;

/// The largest seed the number can carry: the numbers are doubles, so a whole value up to 2^53 - 1 is exact.
const LARGEST_PINNED_SEED: f64 = 9_007_199_254_740_991.0;

/// The seed settings, as the host declares them to the registry.
pub const RANDOM_SEED_NUMBERS: &[NumberDecl] = &[NumberDecl {
	name: RANDOM_SEED,
	default: FROM_CLOCK,
	range: (FROM_CLOCK, LARGEST_PINNED_SEED),
	description: "The seed of the Lua host's random generator (world seed, start point, outfit and the other draws of the host): 0 takes it from the clock at each launch (the original draws another each time), any other whole number pins it, so a test or a harness plays the same start again.",
}];

/// The seed a run starts its host with: the pinned one when the settings carry a number, else one from the clock.
pub fn random_seed_from(numbers: &BTreeMap<String, f64>) -> u64 {
	// pzr:ext D357 the host's random seed can be pinned by a setting, where the original draws a new one at each launch; from the clock by default
	match pinned_seed(numbers) {
		Some(seed) => seed,
		None => clock_seed(),
	}
}

/// The seed the settings pin, none when they leave it to the clock.
fn pinned_seed(numbers: &BTreeMap<String, f64>) -> Option<u64> {
	let wanted = numbers.get(RANDOM_SEED).copied().unwrap_or(FROM_CLOCK);
	let seed = wanted.clamp(FROM_CLOCK, LARGEST_PINNED_SEED).round() as u64;
	(seed != 0).then_some(seed)
}

/// A seed from the clock: the nanoseconds since the epoch, never zero.
fn clock_seed() -> u64 {
	let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
	(now.as_nanos() as u64).max(1)
}

#[cfg(test)]
mod tests {
	use pz_settings::{Registry, load_declared_numbers};

	use super::*;

	fn seed_of(pairs: &[&str]) -> u64 {
		let registry =
			Registry::new(&[]).expect("an empty registry").with_numbers(&[RANDOM_SEED_NUMBERS]);
		let numbers = load_declared_numbers(&registry, None, pairs).expect("numbers");
		random_seed_from(&numbers)
	}

	#[test]
	fn a_pinned_seed_is_the_number() {
		assert_eq!(seed_of(&["number.extra-random-seed=12345"]), 12345);
		assert_eq!(seed_of(&["number.extra-random-seed=9007199254740991"]), 9_007_199_254_740_991);
	}

	#[test]
	fn without_a_pin_the_seed_comes_from_the_clock() {
		let first = seed_of(&[]);
		std::thread::sleep(std::time::Duration::from_millis(2));
		let second = seed_of(&["number.extra-random-seed=0"]);
		assert_ne!(first, 0);
		assert_ne!(first, second);
	}
}
