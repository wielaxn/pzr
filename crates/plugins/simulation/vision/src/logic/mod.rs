//! The vision rules, with their tests.

pub mod block;
pub mod client;
pub mod cone;
pub mod field;
pub mod lazy;
pub mod line;
pub mod look;
pub mod memory;
pub mod objects;
pub mod refresh;
pub mod server;
pub mod step;
pub mod tunables;
pub mod viewer;

pub use block::{SightBlock, SightSquares};
pub use client::{DEFAULT_VIEW_RADIUS_SQUARES, view_field};
pub use cone::{
	ConeState, ViewShape, cone_cosine_threshold, effective_fatigue, near_circle_radius,
	target_cone_degrees, target_darkness,
};
pub use field::{SightField, could_see_field, could_see_field_on};
pub use lazy::{LazyBlock, LazySight};
pub use line::{
	LineOptions, LineWalk, MOST_LEVELS_APART, line_between, line_between_levels, line_clear,
};
pub use look::{LookInputs, ViewHistory, ViewMoment};
pub use memory::{ChunkSeen, SeenChange, SeenKey, SeenMemory};
pub use refresh::FlagTimer;
pub use objects::{EdgeEffect, EdgeObject, EdgeObjectKind, SightSquare};
pub use server::{ServerSight, ServerSightUpdate};
pub use step::{DiagonalTest, EdgePassage, LineResult, StepRules, level_step_blocked};
pub use tunables::{CircleTunables, ConeTunables, LookTunables, ServerTunables, VisionTunables};
pub use viewer::{LookDirection, VehicleSeat, ViewPoint, ViewerState, ViewerTraits, WornGear};
