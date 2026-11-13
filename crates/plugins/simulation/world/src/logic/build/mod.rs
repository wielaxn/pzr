//! Building a world: the recipe, the builder that does the world-wide work once, and the per-chunk source.

mod basements;
#[cfg(feature = "build-counter")]
mod build_count;
mod builder;
mod create;
mod overlay;

pub use basements::{BasementPlan, BasementSource, PlacedBasements};
pub use builder::{WorldBuildError, WorldBuilder, WorldRecipe, read_tile_table};
#[cfg(feature = "build-counter")]
pub use build_count::builds_made;
pub use create::ChunkSource;
pub use overlay::{SaveOverlay, column_place};
