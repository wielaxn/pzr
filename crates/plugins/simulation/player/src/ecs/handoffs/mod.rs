//! The values the player's systems hand to each other within one tick (ecs.md 17.2), one to a file. Each is made by one system and read by
//! the systems after it; none survives the tick. One entry for each local player.

pub mod aims;
pub mod gaits;
pub mod move_intents;
pub mod step_outcomes;
pub mod wanted_steps;

pub use aims::{Aim, Aims};
pub use gaits::Gaits;
pub use move_intents::{MoveIntent, MoveIntents};
pub use step_outcomes::StepOutcomes;
pub use wanted_steps::{WantedStep, WantedSteps};
