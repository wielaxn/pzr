// The depth key of a pixel in picture levels (draw-order.md O2): larger is nearer.

import package::tile::globals::{GROUND_LEVELS_PER_ROW, GROUND_ROWS, LEVELS_PER_KEY, NORTH_CORNER_FRAME_ROW, PICTURE_LEVELS, SINGLE_DEPTH_LEVELS};
import package::tile::vertex::VertexOut;

// The depth of this pixel in picture levels: larger is nearer. Flat sprites follow the ground of their tile; the others
// are placed in the tile's depth box by their picture's grey g: g = 255 is the far end, g near 0 the near end (O2).
fn pixel_levels(in: VertexOut, picture_grey: f32, tie_bias: f32) -> f32 {
    // The tie bias is a fraction of a level that only decides exact ties (draw-order.md O4b).
    let tile_levels = in.tile_key * LEVELS_PER_KEY + tie_bias;
    if (in.single_depth > 0.5) {
        return tile_levels + SINGLE_DEPTH_LEVELS;
    }
    if (in.flat_sprite > 0.5) {
        let rows_below_corner = floor(in.frame_row) - NORTH_CORNER_FRAME_ROW;
        return tile_levels + clamp(rows_below_corner, 0.0, GROUND_ROWS) * GROUND_LEVELS_PER_ROW;
    }
    return tile_levels + (PICTURE_LEVELS - picture_grey);
}
