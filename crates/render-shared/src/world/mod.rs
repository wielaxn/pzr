//! The squares of the world as the map files place them, and what the player sees of them.
//!
//! - [`WorldSource`] loads map folders and tile definitions from an install and makes chunks on demand.
//! - [`vision`] is the field of view: which squares are lit for the player (spec `spec/render/visibility.md` F1).
//! - [`erosion`] dresses the natural ground of level 0 with the exact erosion results (`pz-erosion`), and
//!   [`exterior`] finds the squares that are outdoors and open to the sky for it.
//! - [`lamps`] finds the lit lamps whose second sprite is drawn over the square (lighting.md Li7).
//! - [`levels`] decides which levels and buildings are drawn (visibility.md L1, B1).

mod erosion;
mod exterior;
mod lamps;
mod levels;
mod source;
pub mod vision;

pub use erosion::{ErosionSetup, ErosionSwitches, StartDate};
pub use levels::{LevelPlan, plan_levels};
pub use source::{ObjectSprites, SquareContents, WorldSource};
