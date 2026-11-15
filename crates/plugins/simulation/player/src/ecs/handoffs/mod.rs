//! The values the player's systems hand to each other within one tick (ecs.md 17.2), one to a file. Each is made by one system and read by
//! the systems after it; none survives the tick. One entry for each local player.

pub mod aims;
pub mod fall_reports;
pub mod fence_blocks;
pub mod gaits;
pub mod move_intents;
pub mod step_outcomes;
pub mod vault_starts;
pub mod wall_hits;
pub mod wanted_steps;

pub use aims::{Aim, Aims};
pub use fall_reports::{FallReport, FallReports};
pub use fence_blocks::FenceBlocks;
pub use gaits::Gaits;
pub use move_intents::{MoveIntent, MoveIntents};
pub use step_outcomes::StepOutcomes;
pub use vault_starts::{VaultStart, VaultStarts};
pub use wall_hits::WallHits;
pub use wanted_steps::{WantedStep, WantedSteps};
