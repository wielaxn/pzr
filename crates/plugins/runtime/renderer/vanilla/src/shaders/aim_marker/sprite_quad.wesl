// The two triangles that cover a sprite's rectangle, in the window's own pixels.

import package::aim_marker::globals::sprite;
import package::final_pass::globals::settings;

fn sprite_corner(index: u32) -> vec4<f32> {
    // Six corners of two triangles over the unit square.
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
    );
    let pixel = sprite.rect.xy + corners[index] * sprite.rect.zw;
    let window = vec2<f32>(settings.window_width, settings.window_height);
    // Window pixels to clip space: x to the right, y down.
    let clip = vec2<f32>(pixel.x / window.x * 2.0 - 1.0, 1.0 - pixel.y / window.y * 2.0);
    return vec4<f32>(clip, 0.0, 1.0);
}
