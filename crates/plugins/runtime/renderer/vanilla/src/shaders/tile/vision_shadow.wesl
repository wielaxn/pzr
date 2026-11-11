// The vision polygon's darkening of a floor pixel (vision-darkening.md VD7): the coverage mask at half the window's resolution, read at the texel under
// the pixel, times the black's strength. The edge of the shadow is hard.

import package::tile::globals::{globals, shadow_mask};

// How much of the pixel's colour the polygon takes away: the black's strength inside the shadow, none outside.
fn vision_shadow_darkening(pixel: vec2<f32>) -> f32 {
    let texel = vec2<i32>(floor(pixel / globals.shadow.x));
    let last = vec2<i32>(textureDimensions(shadow_mask)) - vec2<i32>(1, 1);
    let inside = textureLoad(shadow_mask, clamp(texel, vec2<i32>(0, 0), last), 0).r;
    return globals.shadow.z * inside;
}
