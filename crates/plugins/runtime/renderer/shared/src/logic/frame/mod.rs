//! The description of one picture a GPU view draws: the sprite atlas and the sprites in submission order.
//!
//! The frame is plain data. The systems of the renderer plugin make it from a shot, the world and the sprites; a view such as
//! `pz-render-vanilla` turns it into draw calls without knowing where squares or sprites came from.

mod atlas;
mod atlas_split;
mod build;
mod canvas_area;
mod canvas_budget;
mod cutaway_look;
mod cutaway_plan;
mod furniture_order;
mod gather;
mod load_area;
#[cfg(test)]
mod pack_tests;
mod placement;
mod region;
mod sampling;
mod swing_doors;

pub use crate::world::trees::fade::{FADED_ALPHA, OUTLINE_GREY, OUTLINE_STRENGTH, Piece, TreeLook};
pub use atlas::{
	ATLAS_PADDING, Atlas, AtlasDelta, AtlasEntry, AtlasError, AtlasLimits, AtlasPacker, AtlasRect,
	AtlasUpload, DEPTH_TEXEL_BYTES,
};
pub use atlas_split::LaterAtlas;
pub use build::{
	AtlasPacking, AtlasSource, CanvasChange, CanvasRedraw, DepthRules, FrameStats, PlacedSprite,
	count_drawn_objects, depth_keys_fit, make_draws, pack_sprites, pass_order_of, picture_map,
	place_sprites, sprite_meets, viewpoint_of,
};
pub use canvas_area::{canvas_area, region_in_canvas};
pub use canvas_budget::CanvasBudget;
pub use cutaway_plan::{CutawayPlan, area_of_window, keep_cuts_in_reach, player_of, selection_for};
pub use gather::{
	DrawOrder, Entry, ExtraTile, Highlights, LevelTiles, MissingShapes, PlainGrid, PlainWanted, RawSquare, SquareList,
	assemble_square_lists, choose_square_entries, cut_walls_down, draw_order, find_kept_lists,
	find_square_images, floor_item_names, keep_missing_lists, load_square_sprites, model_gates, raw_square_lists,
	repaint_west_doors, split_missing_lists, visible_tiles,
};
pub use load_area::areas_to_load;
pub use placement::{DepthReferences, MappedFrame, PictureMap, Placement, WorldRect};
pub use region::tiles_in_window;
pub use sampling::snap_to_pixels;
pub use swing_doors::swing_doors;

use crate::lighting::{ObjectOutline, SpriteLight};
use crate::types::canvas::CanvasOutlines;
use crate::projection::PixelRect;
use crate::rules::RenderRules;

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
	/// The tie bias of the sprite's faint pixels (alpha 1 to 254 of 255); equal to `tie_bias_levels` unless a rule gives them their own
	/// (draw-order.md O4b (d)).
	pub faint_tie_bias_levels: f32,
	/// All pixels of the sprite share one depth: the tile's key plus 3.0, whatever the depth picture says (draw-order.md O4c, trees).
	pub single_depth: bool,
	/// The sprite has no depth picture and is placed on the ground plane of its tile.
	pub flat: bool,
	/// The colours the sprite is multiplied by: its square's colour, the corner colours of a floor or a wall (`lighting-draw.md` LD1 to LD3).
	pub light: SpriteLight,
	/// The object's alpha, 0 to 1: what a fading object (a cut-away door, window or furniture) is drawn with.
	pub alpha: f32,
	/// How far below its whole-pixel place the sprite is drawn, in pixels (edges-and-shadows.md E3). 0: whole pixels.
	pub shift_down_pixels: f32,
	/// The sprite is read with a bilinear filter that weights colour by alpha (E4) instead of nearest.
	pub bilinear: bool,
	/// The sprite is a tree near the player: the painter gives it the fade, the cut crown and the outline its look says (E5, E6).
	pub tree: Option<TreeLook>,
}

/// A sprite with the tile it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct TileDraw {
	/// Identifies the tile among tiles that overlap on screen, 1 to 255 (the same-tile order rule uses it).
	pub tile_id: u8,
	/// The first sprite drawn for its tile; later ones are painted over earlier ones of the tile.
	pub first_in_tile: bool,
	/// The level of the tile (a roof is on a higher level than the lamp under it).
	pub level: i32,
	/// Painted in a late pass of its level (objects.md T1): after the ordinary sprites, tested against the depth of the ordinary
	/// objects (not of the flat sprites), writing none, in the order the pass lists them.
	pub late_pass: bool,
	/// The sprite belongs to the group the stock draws one by one at the window's scale, whatever pass it is painted in here: furniture, windows and
	/// whatever is fading (edges-and-shadows.md E3a). Zoomed in by a whole number the stock reads such a sprite with a smooth filter at the window's
	/// resolution, while the chunk pictures stay square pixels; the canvas records these sprites in its late layers so the window can do the same.
	pub drawn_one_by_one: bool,
	/// A lit lamp's second sprite (lighting.md Li7): ordered with its tile's sprites, at the depth of the tile's far edge.
	pub lamp_glow: bool,
	/// Ground cover (grass tufts, small plants) that is tested against the depth but writes none, so an object of the late pass is
	/// never hidden by the blades of another square (the cosmetic rule `ground_cover_stays_behind_objects`).
	pub ground_cover_writes_no_depth: bool,
	pub quad: SpriteQuad,
}

impl TileDraw {
	/// The outline of the sprite's object, when it has one: the canvas keeps the sprite's silhouette (spec `object-highlight.md` OH12).
	pub fn outline(&self) -> Option<ObjectOutline> {
		self.quad.light.tint.and_then(|tint| tint.outline)
	}

	/// Whether the sprite belongs to an object with an outline.
	pub fn has_outline(&self) -> bool {
		self.outline().is_some()
	}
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
	/// With a persistent atlas: the sprites to add to it. Then `atlas` holds no pixels, only the persistent atlas's size.
	pub atlas_delta: Option<AtlasDelta>,
	/// When the sprites did not fit one atlas: the atlases of the later runs of draws. `atlas` serves the draws before the first run.
	pub later_atlases: Vec<LaterAtlas>,
	/// The rules the frame was made under; a view reads the ones that change how the picture is put on the screen.
	pub rules: RenderRules,
	/// In submission order: levels from the bottom up, tiles from the back to the front, each tile's sprites in
	/// the order of its object list.
	pub draws: Vec<TileDraw>,
	/// Where the 3D bodies of characters are drawn among the draws: after this many of them (the ordinary sprites of the body's level), before its
	/// late pass, so the late sprites (trees, windows) are tested against the body's depth. `None`: no body is drawn in this frame.
	pub body_after_draw: Option<usize>,
	/// The key the draws' tile keys are counted from (`DepthReferences::smallest_key`): a 3D body's depth is counted from it too.
	pub smallest_key: i32,
	/// The stock's see-through picture of the tree fade (tree-fade.md TF5), read from the install; `None` when it has none.
	pub tree_mask: Option<std::sync::Arc<crate::world::trees::mask::TreeMask>>,
	/// The vision polygon (`vision-darkening.md` VD7): the shadow the floors of the player's level are darkened by; `None` when it is not drawn.
	pub vision_shadow: Option<std::sync::Arc<crate::lighting::vision_shadow::VisionShadow>>,
	/// The light grids the draws were coloured with; a check reads the colour of every square from them.
	pub square_lights: Option<std::sync::Arc<crate::lighting::SquareLights>>,
	/// The weather laid over the picture (precipitation, cloud and fog); `None` when the weather is clear.
	pub weather: Option<std::sync::Arc<crate::weather::WeatherFrame>>,
}

impl Frame {
	/// What the frame's sprites say of outlines: whether any object has one, and whether any lies behind the character.
	pub fn outlines(&self) -> CanvasOutlines {
		let mut outlines = CanvasOutlines::default();
		for outline in self.draws.iter().filter_map(TileDraw::outline) {
			outlines.any = true;
			outlines.behind_character |= outline.behind_character;
		}
		outlines
	}

	/// The atlas the draw at `index` reads its sprite from: the frame's own, or the one of the later run the draw belongs to.
	pub fn atlas_of_draw(
		&self,
		index: usize,
	) -> &Atlas {
		self.later_atlases
			.iter()
			.rev()
			.find(|run| run.first_draw <= index)
			.map_or(&self.atlas, |run| &run.atlas)
	}
}
