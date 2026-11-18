// The shadow on the ground under a character (spec/render/models-scene.md MS13, characters.md CH3): one quad of the install's soft disc, black with its
// own alpha times the shadow's darkness, laid over the world picture before the body. It is tested against the depth the tiles left in the canvas like the
// body's pixels are (strictly nearer), so the nearer tiles of grass and objects cover it, and it writes neither depth nor stencil.

struct Shadow {
    // The size of the picture in pixels (x, y), the depth keys of one frame in [0, key_range) (z) and the darkness of the disc's centre (w).
    picture: vec4<f32>,
    // Where the picture's top-left pixel lies in the depth the shadow is tested against (x, y), and 1 when the canvas's late layers are met (z).
    depth_origin: vec4<f32>,
    // The map from a pixel of the picture to the pixel of the canvas: the factor for x and y and the pixels the world picture sits right of its whole pixel.
    to_canvas: vec4<f32>,
}

@group(0) @binding(0) var<uniform> shadow: Shadow;
@group(0) @binding(1) var shadow_picture: texture_2d<f32>;
@group(0) @binding(2) var shadow_sampler: sampler;
@group(0) @binding(3) var canvas_depth: texture_depth_2d;
@group(0) @binding(4) var late_colour: texture_2d<f32>;
@group(0) @binding(5) var late_depth: texture_2d<f32>;

// The most the 24-bit depth of the canvas's depth buffer counts (a depth of 1 is this many units).
const DEPTH_UNITS: f32 = 16777215.0;
// A late layer with at least this alpha is a sprite that hides what is behind it whole.
const OPAQUE_ALPHA: f32 = 0.999;

struct VertexIn {
    // The corner's pixel in the picture and its depth key.
    @location(0) place: vec3<f32>,
    @location(1) texel: vec2<f32>,
}

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) key: f32,
}

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    // The share of the floors' colour the shadow takes: the same as the colour's alpha.
    @location(1) floor: vec4<f32>,
}

@vertex
fn vertex_main(in: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.clip = vec4<f32>(
        in.place.x / shadow.picture.x * 2.0 - 1.0,
        1.0 - in.place.y / shadow.picture.y * 2.0,
        0.0,
        1.0,
    );
    out.texel = in.texel;
    out.key = in.place.z;
    return out;
}

@fragment
fn fragment_main(in: VertexOut) -> FragmentOut {
    let depth = clamp(1.0 - in.key / shadow.picture.z, 0.0, 1.0);
    let place = vec2<i32>(floor((in.clip.xy + shadow.to_canvas.zw) * shadow.to_canvas.xy + shadow.depth_origin.xy));
    if (depth >= textureLoad(canvas_depth, place, 0)) {
        discard;
    }
    var alpha = textureSample(shadow_picture, shadow_sampler, in.texel).a * shadow.picture.w;
    var colour = vec3<f32>(0.0);
    if (shadow.depth_origin.z > 0.5) {
        let in_front = late_sprites_in_front(place, depth);
        // as a body pixel's is: the late sprite in front is laid over the shadow
        colour = alpha * in_front.rgb;
    }
    var out: FragmentOut;
    out.colour = vec4<f32>(colour, alpha);
    out.floor = vec4<f32>(0.0, 0.0, 0.0, alpha);
    return out;
}

// The late sprites that cover this pixel of the canvas and stand in front of a shadow pixel of this depth: their premultiplied colour and alpha
// (nothing when none is in front).
fn late_sprites_in_front(place: vec2<i32>, depth: f32) -> vec4<f32> {
    let layer = textureLoad(late_colour, place, 0);
    if (layer.a <= 0.0) {
        return vec4<f32>(0.0);
    }
    let packed = textureLoad(late_depth, place, 0);
    let bytes = vec3<u32>(round(packed.rgb * 255.0));
    let nearest = f32((bytes.x << 16u) | (bytes.y << 8u) | bytes.z) / DEPTH_UNITS;
    if (depth < nearest) {
        return vec4<f32>(0.0);
    }
    if (layer.a >= OPAQUE_ALPHA) {
        discard;
    }
    return layer;
}
