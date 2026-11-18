// What the 3D body shader is given: the uniforms of one body, its skin palette, its skin texture, the canvas's depth, the resolved body, and the alpha test.

struct Body {
    // The map from a posed body-space point (x, y, z, 1) to the world picture: pixel x, pixel y, depth key (models-scene.md MS3 to MS7).
    row_x: vec4<f32>,
    row_y: vec4<f32>,
    row_key: vec4<f32>,
    // The size of the picture in pixels (x, y) and the depth keys of one frame in [0, key_range) (a key is 1 / key_range of the buffer, as in tile.wgsl).
    picture: vec4<f32>,
    // The character's alpha (MS16), the mesh's hue shift (0: none, MM14), 1 when the body is drawn over a canvas and meets its late layers (0: not), and one spare.
    look: vec4<f32>,
    tint: vec4<f32>,
    // The ambient light (MM15: 0.45 times the square's colour) and the five lights: direction in the model's frame, colour times falloff.
    ambient: vec4<f32>,
    light_direction: array<vec4<f32>, 5>,
    light_colour: array<vec4<f32>, 5>,
    // Where the offscreen picture of this body lies in the picture: the pixel of its top-left corner (x, y); and where the picture's top-left pixel
    // lies in the depth the body is tested against (z, w): the part of a canvas the window shows starts inside the canvas.
    offscreen: vec4<f32>,
    // The map from a pixel of the picture the body is drawn into to the pixel of the canvas its depth is read at: the factor for x and y (the zoom, 1 when
    // the picture is the world picture) and the pixels the world picture sits right of its whole pixel (z, w).
    to_canvas: vec4<f32>,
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
// The canvas's late layers, for a body drawn over a canvas: the colour of the late sprites that cover a pixel (premultiplied, with their alpha), and the
// depth of the last of them packed into the red, green and blue channels.
@group(0) @binding(7) var late_colour: texture_2d<f32>;
@group(0) @binding(8) var late_depth: texture_2d<f32>;
// The body as the samples resolved: premultiplied colour, and the depth key relative to the feet with the share of samples covered.
@group(0) @binding(5) var resolved_colour: texture_2d<f32>;
@group(0) @binding(6) var resolved_key: texture_2d<f32>;

// The most the 24-bit depth of the canvas's depth buffer counts (a depth of 1 is this many units).
const DEPTH_UNITS: f32 = 16777215.0;
// A late layer with at least this alpha is a sprite that hides what is behind it whole.
const OPAQUE_ALPHA: f32 = 0.999;

// The stock's alpha test (MS8, MM14): a texel more transparent than this is not drawn.
const ALPHA_TEST: f32 = 0.01;
