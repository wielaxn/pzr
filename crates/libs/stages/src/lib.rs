//! The stages of one simulation tick, in the order a tick runs them.
//!
//! The order is the phase order (`Phase::ALL`), so the plugins see the same sequence of rules and
//! the same random-stream keys. Changing it changes behaviour and needs a note in the roadmap. `Vision` is the one stage the old
//! tree had no phase for (its vision crate was only called); it comes last, so no earlier stream key moves. `Audio` follows it for the same
//! reason: the simulation never calls the audio crate, the client did, once per frame after the update. `Net` is last for the same
//! reason: the network loop runs beside the simulation, never inside a phase. `Animation` (2026-11-08) runs after the movement and the
//! behaviour of the characters, before `Vision`: it turns the variables they set into clips, root motion and events that the vision, audio and net
//! stages read in the same tick. It is placed by what it reads, and its stream key is the next number after the others, so no existing key moves.

use pz_core::WorldRng;
use pz_entities::Stage;

pub mod frame;
pub mod plugin_support;

pub use frame::FrameStage;
pub use plugin_support::insert_unless_present;

/// One stage of a tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SimStage {
	/// The game clock moves by this update's share.
	Clock,
	/// Time of day, seasons, weather and temperature.
	Climate,
	/// Squares, chunks and the objects on them.
	World,
	/// Light propagation and per-square light.
	Light,
	/// Route answers that are due are handed back.
	Nav,
	/// Items, containers and inventories.
	Items,
	/// Body statistics, moodles and carrying capacity.
	Characters,
	/// Speed variables and injury decay.
	Movement,
	/// Zombie behaviour, perception and population.
	Zombies,
	/// Animals and their care.
	Animals,
	/// Vehicles, parts and physics.
	Vehicles,
	/// Action states, animation nodes, clip time, root motion and animation events of every animated actor, after what sets their variables.
	Animation,
	/// What each viewer sees, after everything has moved this tick.
	Vision,
	/// The sounds the tick asked for, the listeners and the sound backend's step, after everything the sounds depend on.
	Audio,
	/// What the clients sent is handled, and what the tick changed is built into the packets they are sent, after everything else.
	Net,
}

/// How many stages a tick has.
pub const STAGE_COUNT: usize = 15;

impl SimStage {
	/// Every stage, in the order a tick runs them.
	pub const ALL: [SimStage; STAGE_COUNT] = [
		SimStage::Clock,
		SimStage::Climate,
		SimStage::World,
		SimStage::Light,
		SimStage::Nav,
		SimStage::Items,
		SimStage::Characters,
		SimStage::Movement,
		SimStage::Zombies,
		SimStage::Animals,
		SimStage::Vehicles,
		SimStage::Animation,
		SimStage::Vision,
		SimStage::Audio,
		SimStage::Net,
	];

	/// Position of this stage in [`SimStage::ALL`].
	pub const fn index(self) -> usize {
		self as usize
	}

	/// The number that keeps this stage's random streams apart from the other stages' (the stream key).
	pub const fn stream_key(self) -> u64 {
		match self {
			// The stages added after the first eleven keep the keys they had before `Animation` was placed in the middle.
			SimStage::Vision => 12,
			SimStage::Audio => 13,
			SimStage::Net => 14,
			SimStage::Animation => 15,
			other => 1 + other.index() as u64,
		}
	}
}

impl Stage for SimStage {
	fn index(self) -> usize {
		SimStage::index(self)
	}
}

/// The age of the world in hours, as the climate plugin will keep it; until then the host sets it. Rules that depend on how long an
/// area was away read it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WorldAgeHours(pub f64);

/// The seed a world was made with; every stage derives its random streams from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSeedNumber(pub u64);

impl WorldSeedNumber {
	/// The seed of the random streams of `stage` in tick `tick`: one per tick and stage, so that neighbouring ticks and stages give
	/// unrelated streams. A system derives one stream per thing it draws for from this seed (`WorldRng::for_stream`).
	pub fn phase_seed(
		self,
		tick: u64,
		stage: SimStage,
	) -> u64 {
		let tick_seed = derive_seed(self.0, tick);
		derive_seed(tick_seed, stage.stream_key())
	}
}

fn derive_seed(
	seed: u64,
	number: u64,
) -> u64 {
	WorldRng::for_stream(seed, number).next_u64()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn indices_follow_the_order_of_all() {
		for (index, stage) in SimStage::ALL.iter().enumerate() {
			assert_eq!(SimStage::index(*stage), index);
			assert_eq!(Stage::index(*stage), index);
		}
	}

	#[test]
	fn phase_seeds_differ_by_tick_and_stage() {
		let seed = WorldSeedNumber(7);
		assert_ne!(seed.phase_seed(1, SimStage::Zombies), seed.phase_seed(2, SimStage::Zombies));
		assert_ne!(seed.phase_seed(1, SimStage::Zombies), seed.phase_seed(1, SimStage::Nav));
	}

	#[test]
	fn the_animation_stage_runs_before_vision_and_moves_no_stream_key() {
		assert!(SimStage::Vehicles.index() < SimStage::Animation.index());
		assert!(SimStage::Animation.index() < SimStage::Vision.index());
		assert_eq!(SimStage::Vision.stream_key(), 12);
		assert_eq!(SimStage::Audio.stream_key(), 13);
		assert_eq!(SimStage::Net.stream_key(), 14);
		assert_eq!(SimStage::Animation.stream_key(), 15);
		let mut keys: Vec<u64> = SimStage::ALL.iter().map(|stage| stage.stream_key()).collect();
		keys.sort_unstable();
		keys.dedup();
		assert_eq!(keys.len(), STAGE_COUNT, "every stage has a key of its own");
	}

	#[test]
	fn stream_keys_start_at_one() {
		assert_eq!(SimStage::Clock.stream_key(), 1);
		assert_eq!(SimStage::Zombies.stream_key(), 9);
	}
}
