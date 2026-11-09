// The last full-screen pass (spec/render/final-pass.md): the world picture is scaled to the window (S2), blended with its right and upper
// neighbours (F2), then put through a desaturation and contrast curve (F1). The entry points; the work is in `final_pass/`, one job to a file.

import package::final_pass::colour_curve::colour_curve;
import package::final_pass::full_screen::full_screen_corner;
import package::final_pass::neighbour_blend::blended_scene_pixel;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return full_screen_corner(index);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let colour = blended_scene_pixel(i32(position.x), i32(position.y));
    return vec4<f32>(colour_curve(colour), 1.0);
}
