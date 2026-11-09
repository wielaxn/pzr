// The dark outline of a faded tree (edges-and-shadows.md E5).

import package::tile::globals::{colour_atlas, globals};

// The dark outline of a faded tree (E5): four times the texel's alpha less the alpha of its four neighbours, times the strength.
fn tree_outline(texel: vec2<f32>, alpha: f32) -> f32 {
    let at = vec2<i32>(floor(texel));
    let around = textureLoad(colour_atlas, at + vec2<i32>(-1, 0), 0).a
        + textureLoad(colour_atlas, at + vec2<i32>(1, 0), 0).a
        + textureLoad(colour_atlas, at + vec2<i32>(0, -1), 0).a
        + textureLoad(colour_atlas, at + vec2<i32>(0, 1), 0).a;
    return clamp(globals.outline.x * (4.0 * alpha - around), 0.0, 1.0);
}
