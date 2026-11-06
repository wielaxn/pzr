// Puts a finished picture on the window: one triangle that covers the screen, and each pixel of the window reads the
// picture's pixel at the same place, with no filtering, so the window shows exactly the pixels the renderer made.

@group(0) @binding(0) var picture: texture_2d<f32>;

@vertex
fn vertex_main(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment_main(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let colour = textureLoad(picture, vec2<i32>(position.xy), 0);
    return vec4<f32>(colour.rgb, 1.0);
}
