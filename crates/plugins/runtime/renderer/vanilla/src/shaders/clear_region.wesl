// Clearing a region of a canvas that is drawn again (and the late layers of a canvas): one triangle that covers the whole target, kept to the region by the scissor
// rectangle. It resets what the sprites write (colour, floor, depth, stencil) to what a cleared canvas holds. Shares nothing with the tile shader.

struct FragmentOut {
    @location(0) colour: vec4<f32>,
    @location(1) floor: vec4<f32>,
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
    out.floor = vec4<f32>(0.0);
    out.depth = 1.0;
    return out;
}

struct LateClearOut {
    @location(0) colour: vec4<f32>,
    @location(1) packed_depth: vec4<f32>,
}

// What a canvas holds in the layers of its late sprites before any is drawn: no colour, and the far plane's depth.
@fragment
fn fragment_clear_late() -> LateClearOut {
    var out: LateClearOut;
    out.colour = vec4<f32>(0.0);
    out.packed_depth = vec4<f32>(1.0);
    return out;
}
