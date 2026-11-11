// The fragment stage: the sprite's colour and the depth of its pixel.

import package::tile::depth_key::pixel_levels;
import package::tile::globals::{LEVELS_PER_KEY, OPAQUE_ALPHA, PICTURE_LEVELS, depth_atlas, globals};
import package::tile::sprite_colour::{sprite_colour, sprite_colour_shifted};
import package::tile::sprite_light::sprite_light;
import package::tile::tree_look::tree_near_player;
import package::tile::vertex::VertexOut;
import package::tile::vision_shadow::vision_shadow_darkening;

// The top byte of the sprite's second corner colour says the vision polygon darkens it.
const VISION_SHADOW_MARK: u32 = 1u;

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

fn fragment_stage(in: VertexOut) -> FragmentOut {
    var sampled = sprite_colour(in.texel);
    if (in.bilinear > 0.5) {
        sampled = sprite_colour_shifted(in.texel);
    }
    let grey = round(textureLoad(depth_atlas, vec2<i32>(floor(in.texel)), 0).r * PICTURE_LEVELS);
    let has_no_depth = in.flat_sprite < 0.5 && grey <= 0.0;
    if (sampled.a < globals.alpha_cutoff || has_no_depth) {
        discard;
    }
    let tie_bias = select(in.tie_bias, in.faint_tie_bias, sampled.a < OPAQUE_ALPHA);
    var out: FragmentOut;
    let light = sprite_light(in.light, in.light_place);
    out.colour = vec4<f32>(sampled.rgb * light, sampled.a * in.alpha);
    if ((in.light.y >> 24u) == VISION_SHADOW_MARK) {
        out.colour = vec4<f32>(out.colour.rgb * (1.0 - vision_shadow_darkening(in.clip.xy)), out.colour.a);
    }
    if (in.tree_a.x < 1.0 || in.tree_a.y < 1.0 || in.tree_a.z > 0.5 || in.tree_b.x > 0.5) {
        out.colour = tree_near_player(in, sampled, light);
    }
    out.depth = clamp(1.0 - pixel_levels(in, grey, tie_bias) / (globals.key_range * LEVELS_PER_KEY), 0.0, 1.0);
    return out;
}
