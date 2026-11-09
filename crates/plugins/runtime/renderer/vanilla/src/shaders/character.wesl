// The 3D body of a character, drawn into the world picture and its depth buffer after the tiles (spec/render/models-scene.md MS3 to MS9,
// models-materials.md MM14). The body is drawn with four samples a pixel into a picture of its own and the samples are resolved, so its edges
// blend as the stock's do; the composite puts the resolved body over the canvas. The entry points; the work is in `character/`, one job to a file.

import package::character::composite::{CompositeOut, composite_corner, composite_stage};
import package::character::fragment::{FragmentOut, fragment_stage};
import package::character::vertex::{VertexIn, VertexOut, vertex_stage};

@vertex
fn vertex_main(in: VertexIn) -> VertexOut {
    return vertex_stage(in);
}

@fragment
fn fragment_main(in: VertexOut) -> FragmentOut {
    return fragment_stage(in);
}

@vertex
fn vertex_composite(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return composite_corner(index);
}

@fragment
fn fragment_composite(@builtin(position) position: vec4<f32>) -> CompositeOut {
    return composite_stage(position);
}
