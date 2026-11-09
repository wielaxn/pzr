// The vertex stage: skin the vertex, put it on the body's offscreen picture, and carry its depth key.

import package::character::globals::body;
import package::character::skinning::{skinned_point, skinned_direction};

struct VertexIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) texel: vec2<f32>,
    @location(3) bones: vec4<u32>,
    @location(4) weights: vec4<f32>,
}

struct VertexOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) key: f32,
}

fn vertex_stage(in: VertexIn) -> VertexOut {
    let point = vec4<f32>(skinned_point(in.position, in.bones, in.weights), 1.0);
    let pixel = vec2<f32>(dot(body.row_x, point), dot(body.row_y, point));
    var out: VertexOut;
    let at = pixel - body.offscreen.xy;
    out.key = dot(body.row_key, point);
    // The depth the buffer of the body's samples tests: nearer is smaller, as in the canvas (a key is 1 / key_range of it).
    out.clip = vec4<f32>(
        at.x / body.picture.x * 2.0 - 1.0,
        1.0 - at.y / body.picture.y * 2.0,
        clamp(1.0 - out.key / body.picture.z, 0.0, 1.0),
        1.0,
    );
    out.texel = in.texel;
    out.normal = skinned_direction(in.normal, in.bones, in.weights);
    return out;
}
