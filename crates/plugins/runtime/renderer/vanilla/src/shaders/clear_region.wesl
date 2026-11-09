// Clearing a region of a canvas that is drawn again: one triangle that covers the whole target, kept to the region by the scissor
// rectangle. It resets what the sprites write (colour, depth, stencil) to what a cleared canvas holds. Shares nothing with the tile shader.

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@vertex
fn vertex_clear(@builtin(vertex_index) corner: u32) -> @builtin(position) vec4<f32> {
    let across = f32((corner << 1u) & 2u);
    let down = f32(corner & 2u);
    return vec4<f32>(across * 2.0 - 1.0, down * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fragment_clear() -> FragmentOut {
    var out: FragmentOut;
    out.colour = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    out.depth = 1.0;
    return out;
}
