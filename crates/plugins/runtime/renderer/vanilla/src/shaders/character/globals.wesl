// What the 3D body shader is given: the uniforms of one body, its skin palette, its skin texture, the canvas's depth, the resolved body, and the alpha test.

struct Body {
    // The map from a posed body-space point (x, y, z, 1) to the world picture: pixel x, pixel y, depth key (models-scene.md MS3 to MS7).
    row_x: vec4<f32>,
    row_y: vec4<f32>,
    row_key: vec4<f32>,
    // The size of the picture in pixels (x, y) and the depth keys of one frame in [0, key_range) (a key is 1 / key_range of the buffer, as in tile.wgsl).
    picture: vec4<f32>,
    // The character's alpha (MS16), the mesh's hue shift (0: none, MM14), and two spare.
    look: vec4<f32>,
    tint: vec4<f32>,
    // The ambient light (MM15: 0.45 times the square's colour) and the five lights: direction in the model's frame, colour times falloff.
    ambient: vec4<f32>,
    light_direction: array<vec4<f32>, 5>,
    light_colour: array<vec4<f32>, 5>,
    // Where the offscreen picture of this body lies in the canvas: the pixel of its top-left corner (x, y).
    offscreen: vec4<f32>,
}

struct Skin {
    palette: array<mat4x4<f32>, 60>,
}

@group(0) @binding(0) var<uniform> body: Body;
@group(0) @binding(1) var<uniform> skin: Skin;
@group(0) @binding(2) var skin_texture: texture_2d<f32>;
@group(0) @binding(3) var skin_sampler: sampler;
// The depth the tiles left in the canvas, for the body's own depth test (the body is drawn with samples of its own, so it cannot share the canvas's buffer).
@group(0) @binding(4) var canvas_depth: texture_depth_2d;
// The body as the samples resolved: premultiplied colour, and the depth key relative to the feet with the share of samples covered.
@group(0) @binding(5) var resolved_colour: texture_2d<f32>;
@group(0) @binding(6) var resolved_key: texture_2d<f32>;

// The stock's alpha test (MS8, MM14): a texel more transparent than this is not drawn.
const ALPHA_TEST: f32 = 0.01;
