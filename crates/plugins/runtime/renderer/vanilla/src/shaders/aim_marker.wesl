// The aim marker (spec/render/aim-ring.md): one sprite of the ring or the reticle laid over the picture the final pass made. The ring's pixels
// take the opposite of the world picture's pixel (AR11) at the option's alpha; the reticle's pixels are white. The entry points; the work is in
// `aim_marker/`, one job to a file.

import package::aim_marker::globals::{LOOK_INVERSE, MASK_ALPHA, TILE_COVERAGE_CUTOFF, marker_picture, marker_sampler, sprite};
import package::aim_marker::marker_colour::marker_colour;
import package::aim_marker::sprite_quad::sprite_corner;
import package::aim_marker::tile_coverage::tile_coverage;
import package::final_pass::resample::scene_pixel;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return sprite_corner(index);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    // The place in the sprite, 0 to 1 across: the window pixel's centre against the sprite's rectangle.
    let uv = (position.xy - sprite.rect.xy) / sprite.rect.zw;
    if (sprite.look.x != LOOK_INVERSE) {
        // The reticle: white and opaque where the picture covers the tile's pixel.
        if (tile_coverage(uv) <= TILE_COVERAGE_CUTOFF) {
            discard;
        }
        return vec4<f32>(1.0);
    }
    let texel = textureSampleLevel(marker_picture, marker_sampler, uv, 0.0);
    // The ring: only the picture's mask is drawn, the pixels whose alpha is above the cutoff (AR10).
    if (texel.a <= MASK_ALPHA) {
        discard;
    }
    let world = scene_pixel(i32(position.x), i32(position.y));
    return vec4<f32>(marker_colour(world), sprite.look.y);
}
