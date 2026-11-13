// The vision polygon laid over a finished world picture (vision-darkening.md VD7): the picture's floors are darkened where the polygon's mask covers
// them, by the black's strength. The world pass kept, next to the picture, the part of each pixel that comes from a floor the polygon darkens (what
// the floors added to it, blended as the colour is); this pass takes the strength's share of that away. The pass blends by subtraction into the
// picture, so what is not a floor (objects, bodies, trees) keeps its colour and an object that covers a floor in part darkens only the part of the
// pixel the floor still shows.

struct Polygon {
    // World picture pixels to a texel of the mask, how far the picture's corner lies into its first texel (x, y), the black's strength.
    texel: f32,
    shift_x: f32,
    shift_y: f32,
    strength: f32,
    // Where the picture starts in the floor picture, in pixels (a part of a canvas starts away from its corner).
    origin_x: f32,
    origin_y: f32,
    padding_a: f32,
    padding_b: f32,
}

@group(0) @binding(0) var floor_picture: texture_2d<f32>;
@group(0) @binding(1) var mask: texture_2d<f32>;
@group(0) @binding(2) var<uniform> polygon: Polygon;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let pixel = floor(position.xy);
    let texel = vec2<i32>(floor((pixel + vec2<f32>(polygon.shift_x, polygon.shift_y)) / polygon.texel));
    let last = vec2<i32>(textureDimensions(mask)) - vec2<i32>(1, 1);
    let inside = textureLoad(mask, clamp(texel, vec2<i32>(0, 0), last), 0).r;
    let floor_colour = textureLoad(floor_picture, vec2<i32>(pixel + vec2<f32>(polygon.origin_x, polygon.origin_y)), 0).rgb;
    return vec4<f32>(floor_colour * (polygon.strength * inside), 0.0);
}
