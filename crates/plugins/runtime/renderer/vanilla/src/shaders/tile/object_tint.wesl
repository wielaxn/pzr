// The colour of a sprite pixel of a highlighted object: the sprite multiplied by the highlight colour in place of the square's light, mixed with the lit sprite by the
// colour's alpha (spec/render/object-highlight.md OH3, OH9, OH17). The final pass's colour curve then acts on it as on every pixel.
// `pz_render_shared::lighting::object_tint` holds the reference version of this formula.

// `tint` is the highlight colour and its strength; `light` the colour the square's light multiplies the sprite by when it is not tinted.
fn tinted_pixel(sprite: vec3<f32>, light: vec3<f32>, tint: vec4<f32>) -> vec3<f32> {
    let lit = sprite * light;
    let tinted = sprite * tint.rgb;
    return clamp(mix(lit, tinted, tint.a), vec3<f32>(0.0), vec3<f32>(1.0));
}
