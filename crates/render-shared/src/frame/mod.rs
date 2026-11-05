//! The description of one picture a GPU view draws: the sprite atlas and the sprites in submission order.
//!
//! The frame is plain data. [`build_frame`] makes it from a shot, the world and the sprites; a view such as
//! `pz-render-vanilla` turns it into draw calls without knowing where squares or sprites came from.

mod atlas;
mod build;
mod region;
mod sampling;

pub use atlas::{ATLAS_PADDING, Atlas, AtlasEntry, AtlasError, AtlasRect};
pub use build::{FrameStats, build_frame};
pub use region::tiles_in_window;
pub use sampling::snap_to_pixels;

use crate::projection::PixelRect;

/// The frame's depth key range: keys are written relative to the frame's smallest key and must stay below this.
pub const KEY_RANGE: f32 = 1024.0;

/// One sprite to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteQuad {
	/// Where the trimmed image lands, in pixels of the final picture.
	pub rect: PixelRect,
	/// Where the image is in the atlas.
	pub atlas: AtlasRect,
	/// The frame row (zoom 1 units) of the image's top and bottom edge, for sprites without a depth picture.
	pub frame_rows: (f32, f32),
	/// The tile's depth key (spec draw-order.md O2): `x + y + 2 z`, relative to the frame's smallest.
	pub tile_key: f32,
	/// A fraction of a depth level added to the tile's depth so that exact ties between tiles go the way the stock's do
	/// (draw-order.md O4b): tiles further south lose them, tiles on a higher level win them.
	pub tie_bias_levels: f32,
	/// The sprite has no depth picture and is placed on the ground plane of its tile.
	pub flat: bool,
	/// The square's light, 0 to 1.
	pub light: f32,
}

/// A sprite with the tile it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct TileDraw {
	/// Identifies the tile among tiles that overlap on screen, 1 to 255 (the same-tile order rule uses it).
	pub tile_id: u8,
	/// The id of the tile one step west on the same level when this tile's id is that plus one, so the stencil can be
	/// counted up from the neighbour's id to this tile's (draw-order.md O4b); `None` where the ids wrap.
	pub west_tile_id: Option<u8>,
	/// The first sprite drawn for its tile; later ones are painted over earlier ones of the tile.
	pub first_in_tile: bool,
	/// The level of the tile (a roof is on a higher level than the lamp under it).
	pub level: i32,
	/// A lit lamp's second sprite (lighting.md Li7): ordered with its tile's sprites, at the depth of the tile's far edge.
	pub lamp_glow: bool,
	pub quad: SpriteQuad,
}

/// Everything a view needs for one picture.
#[derive(Debug, Clone)]
pub struct Frame {
	/// The world picture's size: the window's size times the zoom factor, the sprites on whole pixels at zoom 1
	/// (spec final-pass.md S1, S2).
	pub width: u32,
	pub height: u32,
	/// The window's size: the world picture is scaled to it before the final pass.
	pub window: (u32, u32),
	pub atlas: Atlas,
	/// In submission order: levels from the bottom up, tiles from the back to the front, each tile's sprites in
	/// the order of its object list.
	pub draws: Vec<TileDraw>,
}
