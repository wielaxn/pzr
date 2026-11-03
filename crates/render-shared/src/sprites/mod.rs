//! The images of tile sprites: pixels from the texture packs and a depth value for every pixel from the depth
//! pictures (spec `spec/data/texture-packs.md`, `spec/render/draw-order.md` D1).
//!
//! - [`SpriteLibrary`] opens the packs and depth pictures of an install and hands out [`SpriteImage`]s by name.
//! - [`depth_source`] decides which depth picture cell a sprite uses.

mod depth_source;
mod library;
mod packs;

pub use depth_source::DepthAssignments;
pub use library::{SpriteImage, SpriteLibrary};
pub use packs::TILE_PACKS;
