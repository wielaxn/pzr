//! The renderer core that needs no graphics card, as a plugin: the scene files, the projection, the sidecars, the squares and sprites
//! of the world as the map files place them, and the stages that turn a snapshot of the world into the frame a GPU view draws. Anything
//! that touches a GPU lives in `pz-render-vanilla` (and later the enhanced view).
//!
//! - [`logic`]: the rules as functions over plain data, the projection, the
//!   cut-away walls, the sprite placement and order, the depth keys, the sidecar checks. The old module names are re-exported below.
//! - [`types`]: the data the stages hand on and the caches that last from picture to picture.
//! - [`ecs`]: [`RendererPlugin`], the five stages of [`RenderStage`], the resources and the systems.
//! - [`gpu`]: the GPU device every view draws on. [`view`]: the interface a program uses to have the world drawn. [`output`]: the
//!   finished picture and its PNG.

// wgpu's handle types are checked for `Send` and `Sync` through a long chain of types.
#![recursion_limit = "256"]

/// The settings crate, re-exported so a view or a harness can resolve the render switches without a dependency of its own.
pub use pz_settings as settings;

pub mod ecs;
pub mod gpu;
pub mod logic;
pub mod output;
pub mod types;
pub mod view;

// The modules keep the paths they had before the split (`pz_render_shared::frame::Frame`, `pz_render_shared::world::RenderWorld`), so
// the views, the harness programs and the client read the same way.
pub use logic::{
	aim_marker, character, character_model, fast_hash, floor_items, frame, lighting, models, projection, scene,
	sidecar, sprites, stopwatch, switches, weather, world,
};
pub use types::rules;
