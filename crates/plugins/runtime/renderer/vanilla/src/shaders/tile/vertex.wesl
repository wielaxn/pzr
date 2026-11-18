// The vertex stage: a sprite's corner on the picture, and what the fragment stage needs of the sprite carried along.

import package::tile::globals::globals;

struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) texel: vec2<f32>,
    @location(2) frame_row: f32,
    @location(3) tile_key: f32,
    @location(4) flat_sprite: f32,
    @location(5) light: vec4<u32>,
    @location(6) tie_bias: f32,
    @location(7) alpha: f32,
    @location(8) faint_tie_bias: f32,
    @location(9) single_depth: f32,
    // How far below its whole-pixel place the sprite is drawn, and whether it is read with the bilinear filter.
    @location(10) shift_and_filter: vec2<f32>,
    // The tint of a highlighted object: its colour and strength; a strength of zero is no tint.
    @location(11) tint: vec4<f32>,
    // A tree near the player: fade value, crown value, the zone applies, the outline is drawn.
    @location(12) tree_a: vec4<f32>,
    // ... and the piece of a cut tree (0 whole, 1 crown piece, 2 trunk piece), the fade dissolves (Q297), the window's middle on the picture.
    @location(13) tree_b: vec4<f32>,
    // Where this corner lies in the shape the light is spread over, 0 to 1 (see sprite_light).
    @location(14) light_place: vec2<f32>,
    // The colours where the two halves of a corner wall piece meet: top and bottom (see sprite_light).
    @location(15) light_apex: vec2<u32>,
}

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) frame_row: f32,
    @location(2) @interpolate(flat) tile_key: f32,
    @location(3) @interpolate(flat) flat_sprite: f32,
    @location(4) @interpolate(flat) light: vec4<u32>,
    @location(5) @interpolate(flat) tie_bias: f32,
    @location(6) @interpolate(flat) alpha: f32,
    @location(7) @interpolate(flat) faint_tie_bias: f32,
    @location(8) @interpolate(flat) single_depth: f32,
    @location(9) @interpolate(flat) bilinear: f32,
    @location(10) @interpolate(flat) tree_a: vec4<f32>,
    @location(11) picture: vec2<f32>,
    @location(12) @interpolate(flat) tree_b: vec4<f32>,
    @location(13) light_place: vec2<f32>,
    @location(14) @interpolate(flat) light_apex: vec2<u32>,
    @location(15) @interpolate(flat) tint: vec4<f32>,
}


fn vertex_stage(in: VertexIn) -> VertexOut {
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
    out.light_place = in.light_place;
    out.light_apex = in.light_apex;
    out.tint = in.tint;
    out.tie_bias = in.tie_bias;
    out.alpha = in.alpha;
    out.faint_tie_bias = in.faint_tie_bias;
    out.single_depth = in.single_depth;
    out.bilinear = in.shift_and_filter.y;
    out.tree_a = in.tree_a;
    out.tree_b = in.tree_b;
    out.picture = in.position;
    return out;
}
