// The colour of a sprite pixel of a highlighted object: the highlight colour in place of the square's light (spec/render/object-highlight.md OH3 to OH5).
// The numbers are the fitted constants of `pz_render_shared::lighting::object_tint`, which holds the formula's description and a reference version of it.

// How much of each tint channel (red, green, blue) multiplies the sprite's channel: one column per output channel.
const TINT_MIX: mat3x3<f32> = mat3x3<f32>(
    vec3<f32>(0.8854, 0.0152, 0.0116),
    vec3<f32>(0.1097, 0.9767, 0.0802),
    vec3<f32>(0.0050, 0.0081, 0.9081),
);
// What the tint's channels add, in 255ths: one column per output channel.
const TINT_SHIFT: mat3x3<f32> = mat3x3<f32>(
    vec3<f32>(16.782, 1.624, 2.282),
    vec3<f32>(1.374, 17.574, 4.947),
    vec3<f32>(0.641, 0.153, 11.766),
);
const TINT_OFFSET: vec3<f32> = vec3<f32>(-18.797, -19.351, -18.995);
const BYTE: f32 = 255.0;

// `tint` is the highlight colour and its strength; `light` the colour the square's light multiplies the sprite by when it is not tinted.
fn tinted_pixel(sprite: vec3<f32>, light: vec3<f32>, tint: vec4<f32>) -> vec3<f32> {
    let mixed = TINT_MIX * tint.rgb;
    let shifted = (TINT_OFFSET + TINT_SHIFT * tint.rgb) / BYTE;
    let tinted = sprite * mixed + shifted;
    let lit = sprite * light;
    return clamp(mix(lit, tinted, tint.a), vec3<f32>(0.0), vec3<f32>(1.0));
}
