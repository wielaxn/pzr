//! The vertex data of the sprites of a frame: six vertices per sprite, eight 32-bit floats each.

use pz_render_shared::frame::SpriteQuad;

/// Floats per vertex: position (2), atlas texel (2), frame row, tile key, flat flag, light.
pub const FLOATS_PER_VERTEX: usize = 8;
/// Bytes per vertex.
pub const VERTEX_BYTES: usize = FLOATS_PER_VERTEX * 4;
/// Two triangles per sprite.
pub const VERTICES_PER_QUAD: u32 = 6;

/// The corners of a quad in the order its two triangles use them: (column, row) with 0 left/top and 1 right/bottom.
const CORNERS: [(f32, f32); 6] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (0.0, 1.0),
    (1.0, 0.0),
    (1.0, 1.0),
    (0.0, 1.0),
];

/// Appends the six vertices of a sprite as little-endian floats.
pub fn push_quad(bytes: &mut Vec<u8>, quad: &SpriteQuad) {
    let rect = quad.rect;
    let atlas = quad.atlas;
    for (column, row) in CORNERS {
        let position = [
            rect.left as f32 + column * rect.width as f32,
            rect.top as f32 + row * rect.height as f32,
        ];
        let texel = [
            atlas.x as f32 + column * atlas.width as f32,
            atlas.y as f32 + row * atlas.height as f32,
        ];
        let frame_row = quad.frame_rows.0 + row * (quad.frame_rows.1 - quad.frame_rows.0);
        let floats = [
            position[0],
            position[1],
            texel[0],
            texel[1],
            frame_row,
            quad.tile_key,
            if quad.flat { 1.0 } else { 0.0 },
            quad.light,
        ];
        for value in floats {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pz_render_shared::frame::AtlasRect;
    use pz_render_shared::projection::PixelRect;

    fn quad() -> SpriteQuad {
        SpriteQuad {
            rect: PixelRect {
                left: 10.0,
                top: 20.0,
                width: 4.0,
                height: 6.0,
            },
            atlas: AtlasRect {
                x: 100,
                y: 200,
                width: 4,
                height: 6,
            },
            frame_rows: (30.0, 36.0),
            tile_key: 5.0,
            flat: true,
            light: 0.5,
        }
    }

    fn floats(bytes: &[u8]) -> Vec<f32> {
        bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect()
    }

    #[test]
    fn a_quad_is_six_vertices_of_eight_floats() {
        let mut bytes = Vec::new();
        push_quad(&mut bytes, &quad());
        assert_eq!(bytes.len(), VERTICES_PER_QUAD as usize * VERTEX_BYTES);
    }

    #[test]
    fn the_far_corner_carries_the_far_position_texel_and_frame_row() {
        let mut bytes = Vec::new();
        push_quad(&mut bytes, &quad());
        let all = floats(&bytes);
        let last = &all[4 * FLOATS_PER_VERTEX..5 * FLOATS_PER_VERTEX];
        assert_eq!(last, [14.0, 26.0, 104.0, 206.0, 36.0, 5.0, 1.0, 0.5]);
    }
}
