// The hue rotation of a mesh (models-materials.md MM12, MM14): the arithmetic of the install's `util/hueShift.glsl` and `util/math.glsl`, which the
// CPU composer's `hue_shift` also follows (the `character_meshes` test of `pz-render-vanilla` compares the two on invented colours).

// The smallest value added to a divisor so a grey texel does not divide by zero.
const EPSILON: f32 = 1.0e-10;

// Red, green and blue to hue, saturation and value, hue in 0 to 1.
fn rgb_to_hsv(c: vec3<f32>) -> vec3<f32> {
    var p = vec4<f32>(c.b, c.g, -1.0, 2.0 / 3.0);
    if (c.g >= c.b) {
        p = vec4<f32>(c.g, c.b, 0.0, -1.0 / 3.0);
    }
    var q = vec4<f32>(p.x, p.y, p.w, c.r);
    if (c.r >= p.x) {
        q = vec4<f32>(c.r, p.y, p.z, p.x);
    }
    let d = q.x - min(q.w, q.y);
    return vec3<f32>(abs(q.z + (q.w - q.y) / (6.0 * d + EPSILON)), d / (q.x + EPSILON), q.x);
}

fn hsv_to_rgb(c: vec3<f32>) -> vec3<f32> {
    let offsets = vec3<f32>(1.0, 2.0 / 3.0, 1.0 / 3.0);
    let p = abs(fract(vec3<f32>(c.x) + offsets) * 6.0 - vec3<f32>(3.0));
    return c.z * mix(vec3<f32>(1.0), clamp(p - vec3<f32>(1.0), vec3<f32>(0.0), vec3<f32>(1.0)), c.y);
}

// The colour with its hue turned by `amount`, the hue wrapped into -1 to 1 by steps of 2.
fn hue_shift(colour: vec3<f32>, amount: f32) -> vec3<f32> {
    var hsv = rgb_to_hsv(colour);
    hsv.x = hsv.x + amount;
    for (var wrap = 0; wrap < 4; wrap = wrap + 1) {
        if (hsv.x > 1.0) {
            hsv.x = hsv.x - 2.0;
        }
        if (hsv.x < -1.0) {
            hsv.x = hsv.x + 2.0;
        }
    }
    return hsv_to_rgb(hsv);
}
