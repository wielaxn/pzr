// The colour of the sprite pixel under a screen pixel: whole texel, or read with the late pass's bilinear filter.

import package::tile::globals::colour_atlas;

// The sprite pixel under a screen pixel whose centre maps to `texel`: the texel that holds the point (final-pass.md S1).
fn sprite_colour(texel: vec2<f32>) -> vec4<f32> {
    return textureLoad(colour_atlas, vec2<i32>(floor(texel)), 0);
}

// A sprite read with a bilinear filter (edges-and-shadows.md E4), as the stock reads the late pass: the two texels above and below the point, in the same
// column (the shift is vertical only), mixed with the interpolation weights, colour weighted by alpha so that a transparent texel
// adds no colour. Outside the sprite the atlas holds fully transparent padding.
fn sprite_colour_shifted(texel: vec2<f32>) -> vec4<f32> {
    let column = i32(floor(texel.x));
    let above_centre = texel.y - 0.5;
    let upper = i32(floor(above_centre));
    let lower_weight = above_centre - floor(above_centre);
    let first = textureLoad(colour_atlas, vec2<i32>(column, upper), 0);
    let second = textureLoad(colour_atlas, vec2<i32>(column, upper + 1), 0);
    let alpha = (1.0 - lower_weight) * first.a + lower_weight * second.a;
    let covered = (1.0 - lower_weight) * first.a * first.rgb + lower_weight * second.a * second.rgb;
    return vec4<f32>(covered / max(alpha, 1e-6), alpha);
}
