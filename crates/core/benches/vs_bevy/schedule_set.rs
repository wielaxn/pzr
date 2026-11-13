//! A bevy world with one `Schedule` per stage, and how it is run: the counterpart of `Runner`.

use bevy_ecs::prelude::{Schedule, World};
use bevy_ecs::schedule::{MultiThreadedExecutor, ScheduleLabel, SingleThreadedExecutor};

/// The label of the schedule of one stage.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct StageLabel(pub usize);

/// Which of bevy's executors runs the schedules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bevy {
	/// One thread, systems in the order the graph gives.
	SingleThreaded,
	/// The worker pool (its size is fixed by the process: see `main`).
	MultiThreaded,
}

/// The stages of one tick, in order, with the world they run on.
pub struct BevyApp {
	pub world: World,
	pub schedules: Vec<Schedule>,
}

impl BevyApp {
	/// An app of `stages` schedules with no systems.
	pub fn new(
		world: World,
		stages: usize,
		executor: Bevy,
	) -> Self {
		let schedules = (0..stages)
			.map(|stage| {
				let mut schedule = Schedule::new(StageLabel(stage));
				match executor {
					Bevy::SingleThreaded => schedule.set_executor(SingleThreadedExecutor::new()),
					Bevy::MultiThreaded => schedule.set_executor(MultiThreadedExecutor::new()),
				};
				schedule
			})
			.collect();
		Self {
			world,
			schedules,
		}
	}

	/// Builds the graph of every schedule (what the first run does, so that the first timed tick is an ordinary one).
	pub fn initialize(&mut self) {
		for schedule in &mut self.schedules {
			schedule.initialize(&mut self.world).expect("the schedule is valid");
		}
	}

	pub fn tick(&mut self) {
		for schedule in &mut self.schedules {
			schedule.run(&mut self.world);
		}
	}
}
