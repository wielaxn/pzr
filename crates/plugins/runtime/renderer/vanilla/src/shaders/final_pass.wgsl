// The last full-screen pass (spec/render/final-pass.md): the world picture is scaled to the window (S2), blended with
// its right and upper neighbours (F2), then put through a desaturation and contrast curve (F1).

struct Settings {
    // 1.0 blends with the neighbours (the faithful picture), 0.0 reads each pixel alone.
    blend_neighbours: f32,
    // The window's size in pixels; the world picture is `zoom` times as large.
    window_width: f32,
    window_height: f32,
    // 1.0 scales a zoomed picture with the stock's smooth filter, 0.0 reads one world pixel per window pixel.
    smooth_zoom: f32,
}

@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var<uniform> settings: Settings;

// F1: a tenth of the luminance is mixed into every channel, then the contrast of 1.2 about a grey of 0.4.
const LUMINANCE_WEIGHTS: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
const DESATURATION: f32 = 0.1;
const CONTRAST: f32 = 1.2;
const CONTRAST_GREY: f32 = 0.4;

// F2: each output pixel takes its own pixel with weight 5/6 and its right neighbour with 1/6 across, and the same
// with its upper neighbour down; the two directions combine as a product.
const NEAR_WEIGHT: f32 = 5.0 / 6.0;
const FAR_WEIGHT: f32 = 1.0 / 6.0;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    // One triangle that covers the whole picture.
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

// The world picture's pixel at (x, y), or nothing (zero weight) outside the picture.
fn inside_world(x: i32, y: i32) -> bool {
    let size = vec2<i32>(textureDimensions(scene));
    return x >= 0 && y >= 0 && x < size.x && y < size.y;
}

// The world pixel under the centre of the window pixel (x, y): sharp square pixels at any zoom factor.
fn nearest_world_pixel(x: i32, y: i32, scale: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(scene));
    let at = vec2<i32>(floor((vec2<f32>(f32(x), f32(y)) + vec2<f32>(0.5)) * scale));
    return textureLoad(scene, clamp(at, vec2<i32>(0, 0), size - vec2<i32>(1, 1)), 0).rgb;
}

// S2: the window pixel (x, y) takes the world picture through a triangle filter as wide as the pixel's footprint
// (a plain bilinear read when the window is the larger one; at zoom 1 exactly the one world pixel).
fn scaled_pixel(x: i32, y: i32) -> vec3<f32> {
    let window = vec2<f32>(settings.window_width, settings.window_height);
    let scale = vec2<f32>(textureDimensions(scene)) / window;
    if (scale.x == 1.0 && scale.y == 1.0) {
        return textureLoad(scene, vec2<i32>(x, y), 0).rgb;
    }
    if (settings.smooth_zoom < 0.5) {
        return nearest_world_pixel(x, y, scale);
    }
    let radius = max(scale, vec2<f32>(1.0));
    let centre = (vec2<f32>(f32(x), f32(y)) + vec2<f32>(0.5)) * scale;
    let first = vec2<i32>(floor(centre - radius));
    let last = vec2<i32>(ceil(centre + radius));
    var sum = vec3<f32>(0.0);
    var weights = 0.0;
    for (var ty = first.y; ty <= last.y; ty++) {
        for (var tx = first.x; tx <= last.x; tx++) {
            if (!inside_world(tx, ty)) {
                continue;
            }
            let distance = (vec2<f32>(f32(tx), f32(ty)) + vec2<f32>(0.5) - centre) / radius;
            let weight = max(0.0, 1.0 - abs(distance.x)) * max(0.0, 1.0 - abs(distance.y));
            sum += weight * textureLoad(scene, vec2<i32>(tx, ty), 0).rgb;
            weights += weight;
        }
    }
    return sum / max(weights, 1e-6);
}

// The window pixel at (x, y), the edge pixel when the position is outside the window (the filter clamps).
fn scene_pixel(x: i32, y: i32) -> vec3<f32> {
    let size = vec2<i32>(i32(settings.window_width), i32(settings.window_height));
    let at = clamp(vec2<i32>(x, y), vec2<i32>(0, 0), size - vec2<i32>(1, 1));
    return scaled_pixel(at.x, at.y);
}

fn blended_scene_pixel(x: i32, y: i32) -> vec3<f32> {
    if (settings.blend_neighbours < 0.5) {
        return scene_pixel(x, y);
    }
    // Up is the row above on screen, which has the smaller row number.
    let here = scene_pixel(x, y);
    let right = scene_pixel(x + 1, y);
    let up = scene_pixel(x, y - 1);
    let up_right = scene_pixel(x + 1, y - 1);
    return NEAR_WEIGHT * NEAR_WEIGHT * here
        + FAR_WEIGHT * NEAR_WEIGHT * (right + up)
        + FAR_WEIGHT * FAR_WEIGHT * up_right;
}

fn colour_curve(colour: vec3<f32>) -> vec3<f32> {
    let luminance = dot(colour, LUMINANCE_WEIGHTS);
    let desaturated = (1.0 - DESATURATION) * colour + vec3<f32>(DESATURATION * luminance);
    return clamp(CONTRAST * (desaturated - vec3<f32>(CONTRAST_GREY)) + vec3<f32>(CONTRAST_GREY),
                 vec3<f32>(0.0), vec3<f32>(1.0));
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let colour = blended_scene_pixel(i32(position.x), i32(position.y));
    return vec4<f32>(colour_curve(colour), 1.0);
}
