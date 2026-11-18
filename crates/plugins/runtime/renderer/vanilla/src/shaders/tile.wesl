// Tile sprites with a depth key per pixel (spec/render/draw-order.md O2). Written from the visual spec. The entry points; the work is in `tile/`, one
// job to a file: `globals` (what the shader is given), `vertex`, `depth_key`, `sprite_colour`, `sprite_light`, `object_tint`, `tree_outline`, `tree_mask`, `tree_look`, `fragment`.

import package::tile::fragment::{FragmentOut, LateCoverOut, fragment_stage, late_cover_stage};
import package::tile::vertex::{VertexIn, VertexOut, vertex_stage};

@vertex
fn vertex_main(in: VertexIn) -> VertexOut {
    return vertex_stage(in);
}

@fragment
fn fragment_main(in: VertexOut) -> FragmentOut {
    return fragment_stage(in);
}

@fragment
fn fragment_late_cover(in: VertexOut) -> LateCoverOut {
    return late_cover_stage(in);
}
