//! The squares of the world as the map files place them, and what the player sees of them.
//!
//! - [`WorldSource`] loads map folders and tile definitions from an install and makes chunks on demand.
//! - [`vision`] is the field of view: which squares are lit for the player (spec `spec/render/visibility.md` F1).
//! - [`levels`] decides which levels and buildings are drawn (visibility.md L1, B1).

mod levels;
mod source;
pub mod vision;

pub use levels::{LevelPlan, plan_levels};
pub use source::{ObjectSprites, SquareContents, WorldSource};
