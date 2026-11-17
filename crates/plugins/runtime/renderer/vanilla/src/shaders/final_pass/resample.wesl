// The world picture read at the window's pixels (spec/render/final-pass.md S2): the triangle filter, or one world pixel per window pixel.

import package::final_pass::globals::{scene, settings};

// The world picture's pixel at (x, y), or nothing (zero weight) outside the picture.
fn inside_world(x: i32, y: i32) -> bool {
    let size = vec2<i32>(textureDimensions(scene));
    return x >= 0 && y >= 0 && x < size.x && y < size.y;
}

// The world pixel under the centre of the window pixel (x, y): sharp square pixels at any zoom factor.
fn nearest_world_pixel(x: i32, y: i32, scale: vec2<f32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(scene));
    let phase = vec2<f32>(settings.phase_x, settings.phase_y);
    let at = vec2<i32>(floor((vec2<f32>(f32(x), f32(y)) + vec2<f32>(0.5) + phase) * scale));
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
