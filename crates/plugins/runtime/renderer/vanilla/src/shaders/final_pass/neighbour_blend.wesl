// F2: each window pixel blended with its right and upper neighbours.

import package::final_pass::globals::{FAR_WEIGHT, NEAR_WEIGHT, settings};
import package::final_pass::resample::scene_pixel;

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
