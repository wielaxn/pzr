// The fragment stage: the sprite's colour and the depth of its pixel.

import package::tile::depth_key::pixel_levels;
import package::tile::globals::{
    DEPTH_UNITS, LATE_COVER_ALPHA, LEVELS_PER_KEY, OPAQUE_ALPHA, PICTURE_LEVELS, depth_atlas, globals,
};
import package::tile::sprite_colour::{sprite_colour, sprite_colour_shifted};
import package::tile::object_tint::tinted_pixel;
import package::tile::sprite_light::sprite_light;
import package::tile::tree_look::tree_near_player;
import package::tile::vertex::VertexOut;

// The top byte of the sprite's second corner colour says the vision polygon darkens it: it is a floor of the player's level.
const VISION_SHADOW_MARK: u32 = 1u;

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    // What the sprite adds to the picture's floor, blended as the colour is: its own colour where the polygon darkens it, nothing for any other
    // sprite. What stays of it after everything is drawn is the part of each pixel that comes from a floor, and the host takes the polygon's
    // share of it away at the time the picture is shown.
    @location(1) floor: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

fn fragment_stage(in: VertexOut) -> FragmentOut {
    var sampled = sprite_colour(in.texel);
    if (in.bilinear > 0.5) {
        sampled = sprite_colour_shifted(in.texel);
    }
    let depth_texel = textureLoad(depth_atlas, vec2<i32>(floor(in.texel)), 0);
    let grey = round(depth_texel.r * PICTURE_LEVELS);
    // The green channel says the texel is drawn at all: level 0 alone is a drawn texel in the nearest depth or no texel.
    let has_no_depth = in.flat_sprite < 0.5 && depth_texel.g < 0.5;
    if (sampled.a < globals.alpha_cutoff || has_no_depth) {
        discard;
    }
    let tie_bias = select(in.tie_bias, in.faint_tie_bias, sampled.a < OPAQUE_ALPHA);
    var out: FragmentOut;
    let light = sprite_light(in.light, in.light_apex, in.light_place);
    var shown = sampled.rgb * light;
    if (in.tint.a > 0.0) {
        shown = tinted_pixel(sampled.rgb, light, in.tint);
    }
    out.colour = vec4<f32>(shown, sampled.a * in.alpha);
    let is_floor = (in.light.y >> 24u) == VISION_SHADOW_MARK;
    out.floor = vec4<f32>(select(vec3<f32>(0.0), out.colour.rgb, is_floor), out.colour.a);
    if (in.tree_a.x < 1.0 || in.tree_a.y < 1.0 || in.tree_a.z > 0.5 || in.tree_b.x > 0.5) {
        out.colour = tree_near_player(in, sampled, light);
    }
    out.depth = clamp(1.0 - pixel_levels(in, grey, tie_bias) / (globals.key_range * LEVELS_PER_KEY), 0.0, 1.0);
    return out;
}

// What a late sprite that covers leaves for a body drawn over the picture later: its colour premultiplied by its alpha (blended over what the late
// sprites before it left), and its depth packed into three 8-bit channels (the last covering sprite's), where the depth test against the ordinary
// sprites lets it through. The pipeline writes no depth and no picture colour.
struct LateCoverOut {
    @location(0) colour: vec4<f32>,
    @location(1) packed_depth: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

// A pixel fainter than LATE_COVER_ALPHA leaves nothing.
fn late_cover_stage(in: VertexOut) -> LateCoverOut {
    let sprite = fragment_stage(in);
    if (sprite.colour.a < LATE_COVER_ALPHA) {
        discard;
    }
    var out: LateCoverOut;
    out.colour = vec4<f32>(sprite.colour.rgb * sprite.colour.a, sprite.colour.a);
    out.packed_depth = pack_depth(sprite.depth);
    out.depth = sprite.depth;
    return out;
}

// A depth in [0, 1] as the 24-bit number the depth buffer holds, in the red, green and blue channels.
fn pack_depth(depth: f32) -> vec4<f32> {
    let units = u32(round(clamp(depth, 0.0, 1.0) * DEPTH_UNITS));
    return vec4<f32>(f32(units >> 16u), f32((units >> 8u) & 255u), f32(units & 255u), 255.0) / 255.0;
}
