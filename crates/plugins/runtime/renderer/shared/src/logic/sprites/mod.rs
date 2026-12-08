//! The images of tile sprites: pixels from the texture packs and a depth value for every pixel from the depth
//! pictures (spec `spec/data/texture-packs.md`, `spec/render/draw-order.md` D1).
//!
//! - [`SpriteLibrary`] opens the packs and depth pictures of an install and hands out [`SpriteImage`]s by name.
//! - [`depth_source`] decides which depth picture cell a sprite uses.
//! - [`strays`] finds single art pixels the depth picture leaves out (Q070).

mod cut_masks;
mod depth_source;
mod library;
mod strays;

pub use cut_masks::{CutMasks, MaskBlock, MaskPart, MaskPick, MaskRow};
pub use depth_source::DepthAssignments;
pub use library::{SpriteImage, SpriteLibrary};
pub use pz_assets::TILE_PACKS;
pub use strays::{DepthPicture, close_depth_holes};
