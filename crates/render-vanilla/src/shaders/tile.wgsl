// Tile sprites with a depth key per pixel (spec/render/draw-order.md O2). Written from the visual spec.

struct Globals {
    viewport: vec2<f32>,    // picture size in pixels
    atlas_size: vec2<f32>,  // atlas size in texels
    key_range: f32,         // depth keys of one frame lie in [0, key_range)
    alpha_cutoff: f32,      // pixels with less alpha are not drawn at all
    padding: f32,
}

@group(0) @binding(0) var<uniform> globals: Globals;
@group(0) @binding(1) var colour_atlas: texture_2d<f32>;
@group(0) @binding(2) var depth_atlas: texture_2d<f32>;
@group(0) @binding(3) var colour_sampler: sampler;

// A flat sprite lies on the ground of its tile: the diamond spans two key units from its north to its south corner,
// 64 frame rows below the north corner's row (projection.md W1, S1).
const GROUND_KEY_SPAN: f32 = 2.0;
const GROUND_ROWS_PER_KEY: f32 = 32.0;
const NORTH_CORNER_FRAME_ROW: f32 = 192.0;
// The depth picture's grey d (0 to 1) places the pixel in the tile's depth box, four key units deep: d = 1 is the far
// end, d near 0 the near end (O2).
const DEPTH_BOX_KEYS: f32 = 4.0;

struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) texel: vec2<f32>,
    @location(2) frame_row: f32,
    @location(3) tile_key: f32,
    @location(4) flat_sprite: f32,
    @location(5) light: f32,
}

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) frame_row: f32,
    @location(2) @interpolate(flat) tile_key: f32,
    @location(3) @interpolate(flat) flat_sprite: f32,
    @location(4) @interpolate(flat) light: f32,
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
    return out;
}

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// The depth key of this pixel: larger is nearer. Flat sprites follow the ground of their tile.
fn pixel_key(in: VertexOut, level: f32) -> f32 {
    if (in.flat_sprite > 0.5) {
        let rows_below_corner = (in.frame_row - NORTH_CORNER_FRAME_ROW) / GROUND_ROWS_PER_KEY;
        return in.tile_key + clamp(rows_below_corner, 0.0, GROUND_KEY_SPAN);
    }
    return in.tile_key + DEPTH_BOX_KEYS * (1.0 - level);
}

@fragment
fn fragment_main(in: VertexOut) -> FragmentOut {
    let sampled = textureSample(colour_atlas, colour_sampler, in.texel / globals.atlas_size);
    let level = textureLoad(depth_atlas, vec2<i32>(floor(in.texel)), 0).r;
    if (sampled.a < globals.alpha_cutoff || (in.flat_sprite < 0.5 && level <= 0.0)) {
        discard;
    }
    var out: FragmentOut;
    out.colour = vec4<f32>(sampled.rgb * in.light, sampled.a);
    out.depth = clamp(1.0 - pixel_key(in, level) / globals.key_range, 0.0, 1.0);
    return out;
}
