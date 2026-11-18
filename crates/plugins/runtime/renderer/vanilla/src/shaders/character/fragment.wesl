// The fragment stage of the body's samples: the skin texel lit by the body's light as premultiplied colour, tested against the depth the tiles
// left in the canvas, with the depth key (relative to the feet) and a coverage mark for the resolve.

import package::character::globals::{
    ALPHA_TEST, DEPTH_UNITS, OPAQUE_ALPHA, body, canvas_depth, late_colour, late_depth, skin_sampler, skin_texture,
};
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
    let place = vec2<i32>(floor((in.clip.xy + body.offscreen.xy + body.to_canvas.zw) * body.to_canvas.xy + body.offscreen.zw));
    let behind = textureLoad(canvas_depth, place, 0);
    if (depth >= behind) {
        discard;
    }
    var in_front = vec4<f32>(0.0);
    if (body.look.z > 0.5) {
        in_front = late_sprites_in_front(place, depth);
    }
    var colour = texel.rgb;
    // models-materials.md MM14: the hue shift is applied to the texel when the mesh has one.
    if (body.look.y != 0.0) {
        colour = hue_shift(colour, body.look.y);
    }
    let alpha = body.look.x * texel.a;
    var out: FragmentOut;
    // A faint late sprite in front of the body is laid over it, as the late pass does over a body drawn in the picture.
    let own = alpha * colour * body.tint.rgb * lighting(in.normal);
    out.colour = vec4<f32>(own * (1.0 - in_front.a) + alpha * in_front.rgb, alpha);
    out.key = vec4<f32>(in.key - body.row_key.w, 1.0, 0.0, 0.0);
    return out;
}

// The late sprites that cover this pixel of the canvas and stand in front of a body pixel of this depth: their premultiplied colour and alpha
// (nothing when none is in front). A sprite that hides what is behind it whole hides the body pixel.
fn late_sprites_in_front(place: vec2<i32>, depth: f32) -> vec4<f32> {
    let layer = textureLoad(late_colour, place, 0);
    if (layer.a <= 0.0) {
        return vec4<f32>(0.0);
    }
    let nearest = unpack_depth(textureLoad(late_depth, place, 0));
    if (depth < nearest) {
        return vec4<f32>(0.0);
    }
    if (layer.a >= OPAQUE_ALPHA) {
        discard;
    }
    return layer;
}

// The 24-bit depth a late layer holds in its red, green and blue channels, as a depth in [0, 1].
fn unpack_depth(packed: vec4<f32>) -> f32 {
    let bytes = vec3<u32>(round(packed.rgb * 255.0));
    return f32((bytes.x << 16u) | (bytes.y << 8u) | bytes.z) / DEPTH_UNITS;
}
