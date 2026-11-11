// AR11: the marker's colour over a world pixel: the opposite of it, or white where it is a mid grey.

import package::aim_marker::globals::{MID_GREY, NEAR_GREY_DISTANCE};

fn marker_colour(world: vec3<f32>) -> vec3<f32> {
    if (distance(world, vec3<f32>(MID_GREY)) < NEAR_GREY_DISTANCE) {
        return vec3<f32>(1.0);
    }
    return vec3<f32>(1.0) - world;
}
