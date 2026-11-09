// The tree fade's see-through picture (tree-fade.md TF5, TF6): one texel of it, and whether a pixel is inside the zone.

import package::tile::globals::tree_mask;

// One texel of the see-through picture: 1 where set, 0 outside the picture.
fn mask_texel(at: vec2<i32>) -> f32 {
    if (at.x < 0 || at.y < 0 || at.x >= 1024 || at.y >= 1024) {
        return 0.0;
    }
    return textureLoad(tree_mask, at, 0).r;
}

// Whether a pixel of the picture is inside the see-through zone (tree-fade.md TF5, TF6): the picture is drawn at twice its size centred on the
// window's middle and read with a bilinear filter and an alpha test of 0.1.
fn inside_the_zone(picture: vec2<f32>, middle: vec2<f32>) -> bool {
    let at = (picture - middle) * 0.5 + vec2<f32>(512.0, 512.0) - vec2<f32>(0.5, 0.5);
    let base = floor(at);
    let share = at - base;
    let corner = vec2<i32>(base);
    let top = mix(mask_texel(corner), mask_texel(corner + vec2<i32>(1, 0)), share.x);
    let bottom = mix(mask_texel(corner + vec2<i32>(0, 1)), mask_texel(corner + vec2<i32>(1, 1)), share.x);
    return mix(top, bottom, share.y) > 0.1;
}
