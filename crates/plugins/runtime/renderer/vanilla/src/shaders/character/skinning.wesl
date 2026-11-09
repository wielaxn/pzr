// The weighted sum of a vertex moved by each of its bones' skin matrices (models-formats.md MF9, models-materials.md MM14).

import package::character::globals::skin;

fn skinned_point(position: vec3<f32>, bones: vec4<u32>, weights: vec4<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var slot = 0u; slot < 4u; slot = slot + 1u) {
        sum = sum + weights[slot] * (skin.palette[bones[slot]] * vec4<f32>(position, 1.0)).xyz;
    }
    return sum;
}

fn skinned_direction(direction: vec3<f32>, bones: vec4<u32>, weights: vec4<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var slot = 0u; slot < 4u; slot = slot + 1u) {
        sum = sum + weights[slot] * (skin.palette[bones[slot]] * vec4<f32>(direction, 0.0)).xyz;
    }
    return sum;
}
