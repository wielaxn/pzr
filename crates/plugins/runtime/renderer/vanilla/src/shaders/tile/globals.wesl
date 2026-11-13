// What the tile shader is given: the frame uniforms, the sprite atlases, the tree fade's see-through picture, and the constants of the depth key.

struct Globals {
    viewport: vec2<f32>,    // picture size in pixels
    atlas_size: vec2<f32>,  // atlas size in texels
    key_range: f32,         // depth keys of one frame lie in [0, key_range)
    alpha_cutoff: f32,      // pixels with less alpha are not drawn at all
    padding_a: f32,
    padding_b: f32,
    // The dark outline of a faded tree (edges-and-shadows.md E5): its strength and its grey.
    outline: vec4<f32>,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var colour_atlas: texture_2d<f32>;
@group(0) @binding(2) var depth_atlas: texture_2d<f32>;
// The stock's see-through picture of the tree fade (tree-fade.md TF5): 1,024 by 1,024 texels, 1 where set.
@group(0) @binding(3) var tree_mask: texture_2d<f32>;

// Depth is counted in depth-picture levels (the grey of a picture, 0 to 255), so two sprites on one plane compare exactly:
// one step of the tile key is 64 levels, a quarter of the picture's range, and a pixel's level count is a whole number.
// With 63.75 levels per step (a quarter of 255) the planes of neighbouring tiles differ by a quarter level, and a faint
// edge pixel of one tile can beat the opaque pixel of the next (draw-order.md O2a).
const LEVELS_PER_KEY: f32 = 64.0;
const PICTURE_LEVELS: f32 = 255.0;
// A flat sprite lies on the ground of its tile: the diamond spans two key units from its north to its south corner,
// 64 frame rows below the north corner's row (projection.md W1, S1).
const GROUND_ROWS: f32 = 64.0;
const GROUND_LEVELS_PER_ROW: f32 = 2.0;
const NORTH_CORNER_FRAME_ROW: f32 = 192.0;
// A tree has one depth for its whole picture: its square's key plus 3.0, that is 3 * 64 levels (draw-order.md O4c).
const SINGLE_DEPTH_LEVELS: f32 = 192.0;
// A pixel with an alpha below this counts as faint (alpha 1 to 254 of 255) for the tie bias (draw-order.md O4b (d)).
const OPAQUE_ALPHA: f32 = 0.999;
// The most the 24-bit depth of the canvas's depth buffer counts (a depth of 1 is this many units).
const DEPTH_UNITS: f32 = 16777215.0;
// The least alpha at which a late sprite's pixel counts as covering what stands behind it when it is recorded for a body drawn over the picture
// later (the late sprites' layer, which hides or ghosts that body): fitted on the pictures of the harness render_char_depth, where the body in the canvas and the body
// drawn over it must agree; a fainter pixel (glass, a soft edge) lets a body show through.
const LATE_COVER_ALPHA: f32 = 0.5;
