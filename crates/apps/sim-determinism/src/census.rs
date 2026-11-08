//! A count of what the run did, so that a test can tell a scene that exercises every plugin from one that only sits there.

use pz_entities::Runner;
use pz_entities::hecs::With;
use pz_nav::PathTickets;
use pz_vision::SeenMemory;
use pz_vision::ecs::components::viewer::Viewer;
use pz_world::Terrain;
use pz_world::ecs::components::WorldObject;
use pz_zombies::{Mind, Phase, ZombieStats};

/// What a scene holds and has done.
#[derive(Debug, Default)]
pub struct Census {
	pub zombies: usize,
	pub zombies_walking: usize,
	pub viewers: usize,
	pub promoted_objects: usize,
	pub loaded_chunks: usize,
	pub route_requests_made: u64,
	pub seen_memory_text_len: usize,
}

impl Census {
	/// Counts the app as it stands.
	pub fn of(runner: &Runner) -> Census {
		let zombies = runner.world.query::<With<&Mind, &ZombieStats>>().iter().count();
		let zombies_walking = runner
			.world
			.query::<With<&Mind, &ZombieStats>>()
			.iter()
			.filter(|mind| mind.phase == Phase::Walking)
			.count();
		let terrain = runner.resources.read::<Terrain>().expect("terrain");
		let seen = runner.resources.read::<SeenMemory>().expect("seen memory");
		Census {
			zombies,
			zombies_walking,
			viewers: runner.world.query::<&Viewer>().iter().count(),
			promoted_objects: runner.world.query::<&WorldObject>().iter().count(),
			loaded_chunks: terrain.view().loaded_chunks().count(),
			route_requests_made: runner
				.handoff_stats_of::<PathTickets>()
				.map_or(0, |stats| stats.produced),
			seen_memory_text_len: format!("{:?}", *seen).len(),
		}
	}
}
