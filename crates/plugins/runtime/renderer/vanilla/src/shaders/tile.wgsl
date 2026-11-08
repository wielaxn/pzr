// Tile sprites with a depth key per pixel (spec/render/draw-order.md O2). Written from the visual spec.

struct Globals {
    viewport: vec2<f32>,    // picture size in pixels
    atlas_size: vec2<f32>,  // atlas size in texels
    key_range: f32,         // depth keys of one frame lie in [0, key_range)
    alpha_cutoff: f32,      // pixels with less alpha are not drawn at all
    padding_a: f32,
    padding_b: f32,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var colour_atlas: texture_2d<f32>;
@group(0) @binding(2) var depth_atlas: texture_2d<f32>;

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

struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) texel: vec2<f32>,
    @location(2) frame_row: f32,
    @location(3) tile_key: f32,
    @location(4) flat_sprite: f32,
    @location(5) light: f32,
    @location(6) tie_bias: f32,
    @location(7) alpha: f32,
    @location(8) faint_tie_bias: f32,
    @location(9) single_depth: f32,
    @location(10) shift_down: f32,
    @location(11) bilinear: f32,
}

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) frame_row: f32,
    @location(2) @interpolate(flat) tile_key: f32,
    @location(3) @interpolate(flat) flat_sprite: f32,
    @location(4) @interpolate(flat) light: f32,
    @location(5) @interpolate(flat) tie_bias: f32,
    @location(6) @interpolate(flat) alpha: f32,
    @location(7) @interpolate(flat) faint_tie_bias: f32,
    @location(8) @interpolate(flat) single_depth: f32,
    @location(9) @interpolate(flat) shift_down: f32,
    @location(10) @interpolate(flat) bilinear: f32,
}

@vertex
fn vertex_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    let ndc = vec2<f32>(
        in.position.x / globals.viewport.x * 2.0 - 1.0,
        1.0 - in.position.y / globals.viewport.y * 2.0,
    );
    out.clip = vec4<f32>(ndc, 0.0, 1.0);
    out.texel = in.texel;
    out.frame_row = in.frame_row;
    out.tile_key = in.tile_key;
    out.flat_sprite = in.flat_sprite;
    out.light = in.light;
    out.tie_bias = in.tie_bias;
    out.alpha = in.alpha;
    out.faint_tie_bias = in.faint_tie_bias;
    out.single_depth = in.single_depth;
    out.shift_down = in.shift_down;
    out.bilinear = in.bilinear;
    return out;
}

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// The depth of this pixel in picture levels: larger is nearer. Flat sprites follow the ground of their tile; the others
// are placed in the tile's depth box by their picture's grey g: g = 255 is the far end, g near 0 the near end (O2).
fn pixel_levels(in: VertexOut, picture_grey: f32, tie_bias: f32) -> f32 {
    // The tie bias is a fraction of a level that only decides exact ties (draw-order.md O4b).
    let tile_levels = in.tile_key * LEVELS_PER_KEY + tie_bias;
    if (in.single_depth > 0.5) {
        return tile_levels + SINGLE_DEPTH_LEVELS;
    }
    if (in.flat_sprite > 0.5) {
        let rows_below_corner = floor(in.frame_row) - NORTH_CORNER_FRAME_ROW;
        return tile_levels + clamp(rows_below_corner, 0.0, GROUND_ROWS) * GROUND_LEVELS_PER_ROW;
    }
    return tile_levels + (PICTURE_LEVELS - picture_grey);
}

// The sprite pixel under a screen pixel whose centre maps to `texel`: the texel that holds the point (final-pass.md S1).
fn sprite_colour(texel: vec2<f32>) -> vec4<f32> {
    return textureLoad(colour_atlas, vec2<i32>(floor(texel)), 0);
}

// A sprite read with a bilinear filter (edges-and-shadows.md E4), as the stock reads the late pass: the two texels above and below the point, in the same
// column (the shift is vertical only), mixed with the interpolation weights, colour weighted by alpha so that a transparent texel
// adds no colour. Outside the sprite the atlas holds fully transparent padding.
fn sprite_colour_shifted(texel: vec2<f32>) -> vec4<f32> {
    let column = i32(floor(texel.x));
    let above_centre = texel.y - 0.5;
    let upper = i32(floor(above_centre));
    let lower_weight = above_centre - floor(above_centre);
    let first = textureLoad(colour_atlas, vec2<i32>(column, upper), 0);
    let second = textureLoad(colour_atlas, vec2<i32>(column, upper + 1), 0);
    let alpha = (1.0 - lower_weight) * first.a + lower_weight * second.a;
    let covered = (1.0 - lower_weight) * first.a * first.rgb + lower_weight * second.a * second.rgb;
    return vec4<f32>(covered / max(alpha, 1e-6), alpha);
}

@fragment
fn fragment_main(in: VertexOut) -> FragmentOut {
    var sampled = sprite_colour(in.texel);
    if (in.bilinear > 0.5) {
        sampled = sprite_colour_shifted(in.texel);
    }
    let grey = round(textureLoad(depth_atlas, vec2<i32>(floor(in.texel)), 0).r * PICTURE_LEVELS);
    let has_no_depth = in.flat_sprite < 0.5 && grey <= 0.0;
    if (sampled.a < globals.alpha_cutoff || has_no_depth) {
        discard;
    }
    let tie_bias = select(in.tie_bias, in.faint_tie_bias, sampled.a < OPAQUE_ALPHA);
    var out: FragmentOut;
    out.colour = vec4<f32>(sampled.rgb * in.light, sampled.a * in.alpha);
    out.depth = clamp(1.0 - pixel_levels(in, grey, tie_bias) / (globals.key_range * LEVELS_PER_KEY), 0.0, 1.0);
    return out;
}

// Clearing a region of a canvas that is drawn again: one triangle that covers the whole target, kept to the region by the scissor
// rectangle. It resets what the sprites write (colour, depth, stencil) to what a cleared canvas holds.
@vertex
fn vertex_clear(@builtin(vertex_index) corner: u32) -> @builtin(position) vec4<f32> {
    let across = f32((corner << 1u) & 2u);
    let down = f32(corner & 2u);
    return vec4<f32>(across * 2.0 - 1.0, down * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment_clear() -> FragmentOut {
    var out: FragmentOut;
    out.colour = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.depth = 1.0;
    return out;
}
