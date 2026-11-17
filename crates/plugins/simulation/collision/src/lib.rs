//! The collision of characters against the squares and against each other (spec `sim/player-collision.md`), shared by everything that
//! walks.
//!
//! - [`types`]: the plain data, one to a file: [`Cell`], [`Side`], [`Blocker`], [`CollidedSides`], [`Axis`], [`StepOutcome`], [`Body`],
//!   [`WallHitInputs`], and the [`CollisionView`] trait, which is all the rules read of the world (the edge across two squares and
//!   whether a square can be entered).
//! - [`logic`]: the pure rules. Which square a position is on (PK16), the move between two squares with the diagonal 2 x 2 rule (PK2,
//!   PK5), whether the objects of a square stop a character entering it (OB1, OB2), the step with the feeler, the axis cancel and the sliding (PK1, PK3, PK4), the pushing apart of characters (PK10, PK11) and
//!   the sprint fall at a wall (PK8).
//! - [`ecs`]: the [`Collided`] component and [`TerrainCollision`], the [`CollisionView`] over the world's squares on
//!   one level.
//!
//! The crate has no plugin and no system: the plugin that moves a character (the player's) owns the systems and calls these rules.

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::components::Collided;
pub use ecs::terrain_collision::TerrainCollision;
pub use logic::cells::cell_of;
pub use logic::clearance::keep_clear_of_walls;
pub use logic::floor::{FLOOR_SEARCH_DEPTH, floor_is_natural, floor_is_sand, floor_under, stairs_on};
pub use logic::move_test::blocked_move;
pub use logic::stairs::{STAIRS_STEP_FACTOR, slowed_on_stairs, stairs_height};
pub use logic::stairs_exit::step_level;
pub use logic::step::{FEELER_LENGTH, resolve_step};
pub use logic::vault::{FenceBlock, fence_block};
pub use logic::wall_hit::wall_fall;
pub use types::{
	Axis, Blocker, Body, Cell, CollidedSides, CollisionView, FarSquare, Side, StepOutcome,
	WallHitInputs,
};
