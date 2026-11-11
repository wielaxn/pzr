// The fragment stage of the body's samples: the skin texel lit by the body's light as premultiplied colour, tested against the depth the tiles
// left in the canvas, with the depth key (relative to the feet) and a coverage mark for the resolve.

import package::character::globals::{ALPHA_TEST, body, canvas_depth, skin_sampler, skin_texture};
import package::character::hue_shift::hue_shift;
import package::character::lighting::lighting;
import package::character::vertex::VertexOut;

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    @location(1) key: vec4<f32>,
}

fn fragment_stage(in: VertexOut) -> FragmentOut {
    let texel = textureSample(skin_texture, skin_sampler, in.texel);
    if (texel.a < ALPHA_TEST) {
        discard;
    }
    // models-scene.md MS8: the body passes where it is strictly nearer than the tiles' depth under it.
    let depth = clamp(1.0 - in.key / body.picture.z, 0.0, 1.0);
    let behind = textureLoad(canvas_depth, vec2<i32>(floor(in.clip.xy + body.offscreen.xy)), 0);
    if (depth >= behind) {
        discard;
    }
    var colour = texel.rgb;
    // models-materials.md MM14: the hue shift is applied to the texel when the mesh has one.
    if (body.look.y != 0.0) {
        colour = hue_shift(colour, body.look.y);
    }
    let alpha = body.look.x * texel.a;
    var out: FragmentOut;
    out.colour = vec4<f32>(alpha * colour * body.tint.rgb * lighting(in.normal), alpha);
    out.key = vec4<f32>(in.key - body.row_key.w, 1.0, 0.0, 0.0);
    return out;
}
