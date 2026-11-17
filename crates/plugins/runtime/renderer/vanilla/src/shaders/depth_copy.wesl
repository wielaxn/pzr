// The depth of a canvas's sprites copied into a depth buffer the size of the picture shown from it (a part of the canvas starts away from its
// corner): the fog tests its rows against it so a nearer object stays in front of the fog (spec/render/weather-draw.md WD7).

struct Copy {
    // Where the picture starts in the canvas, in pixels.
    origin_x: f32,
    origin_y: f32,
    padding_a: f32,
    padding_b: f32,
}

@group(0) @binding(0) var canvas_depth: texture_depth_2d;
@group(0) @binding(1) var<uniform> copy: Copy;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

struct Depth {
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> Depth {
    let texel = vec2<i32>(floor(position.xy) + vec2<f32>(copy.origin_x, copy.origin_y));
    let last = vec2<i32>(textureDimensions(canvas_depth)) - vec2<i32>(1, 1);
    var out: Depth;
    out.depth = textureLoad(canvas_depth, clamp(texel, vec2<i32>(0, 0), last), 0);
    return out;
}
