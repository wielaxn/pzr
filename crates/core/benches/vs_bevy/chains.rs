//! Chains of systems for bevy: system `l` of a chain runs after system `l - 1`, the order a handoff gives ours. The same shapes as
//! `scheduler/fusion.rs`: independent chains of spinning systems, or the same work as one system per chain.

use bevy_ecs::prelude::{IntoScheduleConfigs, SystemSet, World};

use crate::schedule_set::{Bevy, BevyApp};
use crate::synthetic::spin;

/// The set of the system at one place of one chain.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
struct Link(u32, u32);

pub fn chain_app(
	chains: u32,
	links: u32,
	iterations: u64,
	merged: bool,
	executor: Bevy,
) -> BevyApp {
	let mut app = BevyApp::new(World::new(), 1, executor);
	for chain in 0..chains {
		if merged {
			app.schedules[0].add_systems(move || (0..links).for_each(|_| spin(iterations)));
			continue;
		}
		for link in 0..links {
			let config = (move || spin(iterations)).in_set(Link(chain, link));
			app.schedules[0].add_systems(match link {
				0 => config,
				_ => config.after(Link(chain, link - 1)),
			});
		}
	}
	app.initialize();
	app.tick();
	app
}
