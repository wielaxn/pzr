//! Vision: what a viewer can see. One shared implementation for fog of war, the cut-away flags, the server's player visibility
//! and (later) zombie senses; render only draws from its output (owner decision 2026-11-04, `docs/design/vision.md`).
//!
//! - [`line_clear`] and [`line_between`]: the line of sight between two squares on a level, with how it passes windows and doors
//!   (spec `spec/render/vision.md` V1 to V3, V10 to V13, V23 to V24).
//! - [`SightBlock`]: the squares of an area read from the [`WorldView`](pz_world::WorldView) once; the rules work on it.
//! - [`SightField`] and [`could_see_field`]: could-see and can-see per square for one viewer on one level (V5 to V7).
//! - [`LazySight`] and [`LazyBlock`]: the same flags, worked out only for the squares asked about, over squares read when a line first
//!   steps on them; for a caller that asks about a few hundred squares of a large area.
//! - [`ViewerState`], [`ConeState`], [`ViewShape`]: the viewer's state, the cone value with its smoothing and the near circle
//!   (V15 to V19, V26, V27).
//! - [`SeenMemory`]: the seen squares per player, level and chunk (V20).
//! - [`ClientVision`]: one frame of the client's vision for each local player.
//! - [`ServerSight`]: the dedicated server's could-see block per player (`spec/sim/vision.md` S2).
//! - [`VisionTunables`]: the constants, with their spec source.
//!
//! Every per-player value is keyed by a [`LocalPlayerId`](pz_core::LocalPlayerId). The brightness of the viewer's square comes in
//! as a parameter of [`ViewerState`]; this crate does not depend on the light crate.

mod block;
mod client;
mod cone;
mod field;
mod lazy;
mod line;
mod memory;
mod objects;
mod server;
mod step;
mod tunables;
mod viewer;

pub use block::{SightBlock, SightSquares};
pub use client::{ClientVision, DEFAULT_VIEW_RADIUS_SQUARES, ViewFrame};
pub use cone::{
	ConeState, ViewShape, cone_cosine_threshold, near_circle_radius, target_cone_degrees,
	target_darkness,
};
pub use field::{SightField, could_see_field};
pub use lazy::{LazyBlock, LazySight};
pub use line::{LineOptions, LineWalk, line_between, line_clear};
pub use memory::{ChunkSeen, SeenChange, SeenKey, SeenMemory};
pub use objects::{EdgeEffect, EdgeObject, EdgeObjectKind, SightSquare};
pub use server::{ServerSight, ServerSightUpdate};
pub use step::{DiagonalTest, LineResult, StepRules, level_step_blocked};
pub use tunables::{CircleTunables, ConeTunables, ServerTunables, VisionTunables};
pub use viewer::{LookDirection, VehicleSeat, ViewPoint, ViewerState, ViewerTraits, WornGear};
