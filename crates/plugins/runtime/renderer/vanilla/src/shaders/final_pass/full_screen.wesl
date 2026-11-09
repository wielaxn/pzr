// The full-screen triangle the pass draws.

fn full_screen_corner(index: u32) -> vec4<f32> {
    // One triangle that covers the whole picture.
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}
