// Puts the resolved body over the canvas: its colour (premultiplied, with the edge shares the samples gave), and its depth where any sample was covered.

import package::character::globals::{body, resolved_colour, resolved_key};

struct CompositeOut {
    @location(0) colour: vec4<f32>,
    // The body covers the floor under it by its share: none of the pixel's colour is the floor's any more where the body is whole.
    @location(1) floor: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// One triangle that covers the viewport, which is set to the body's rectangle of the canvas.
fn composite_corner(index: u32) -> vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

fn composite_stage(position: vec4<f32>) -> CompositeOut {
    let at = vec2<i32>(floor(position.xy - body.offscreen.xy));
    let key = textureLoad(resolved_key, at, 0);
    if (key.g < 0.01) {
        discard;
    }
    var out: CompositeOut;
    out.colour = textureLoad(resolved_colour, at, 0);
    out.floor = vec4<f32>(0.0, 0.0, 0.0, out.colour.a);
    out.depth = clamp(1.0 - (body.row_key.w + key.r / key.g) / body.picture.z, 0.0, 1.0);
    return out;
}
