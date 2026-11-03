//! Which tiles can show in the window.

use crate::projection::{
    Camera, FRAME_ANCHOR_X_UNITS, FRAME_ANCHOR_Y_UNITS, FRAME_HEIGHT_UNITS, FRAME_WIDTH_UNITS,
    LEVEL_HEIGHT_UNITS, TILE_HEIGHT_UNITS, TILE_WIDTH_UNITS,
};

/// Room left around the window, in units, for sprites bigger than the default frame (the jumbo trees are up to
/// 896 by 1024 pixels at zoom 1, projection.md S2).
const BIG_SPRITE_MARGIN_UNITS: f64 = 1024.0;

/// A tile position on a level.
pub type TilePosition = (i32, i32, i32);

/// Every tile on the given level whose default sprite frame, grown by a margin for big sprites, meets the window.
pub fn tiles_in_window(camera: &Camera, level: i32) -> Vec<TilePosition> {
    let window_left = camera.offset_x as f64;
    let window_top = camera.offset_y as f64;
    let window_right = window_left + f64::from(camera.width) * camera.zoom;
    let window_bottom = window_top + f64::from(camera.height) * camera.zoom;
    let half_across = TILE_WIDTH_UNITS / 2.0;
    let corner_x_range = (
        window_left - (FRAME_WIDTH_UNITS - FRAME_ANCHOR_X_UNITS) - BIG_SPRITE_MARGIN_UNITS,
        window_right + FRAME_ANCHOR_X_UNITS + BIG_SPRITE_MARGIN_UNITS,
    );
    let corner_y_range = (
        window_top - (FRAME_HEIGHT_UNITS - FRAME_ANCHOR_Y_UNITS) - BIG_SPRITE_MARGIN_UNITS,
        window_bottom + FRAME_ANCHOR_Y_UNITS + BIG_SPRITE_MARGIN_UNITS,
    );
    let lift = LEVEL_HEIGHT_UNITS * f64::from(level);
    let across = (
        (corner_x_range.0 / half_across).floor() as i32,
        (corner_x_range.1 / half_across).ceil() as i32,
    );
    let down_step = TILE_HEIGHT_UNITS / 2.0;
    let down = (
        ((corner_y_range.0 + lift) / down_step).floor() as i32,
        ((corner_y_range.1 + lift) / down_step).ceil() as i32,
    );
    let mut tiles = Vec::new();
    for v in down.0..=down.1 {
        for u in across.0..=across.1 {
            if (u + v).rem_euclid(2) == 0 {
                tiles.push(((u + v) / 2, (v - u) / 2, level));
            }
        }
    }
    tiles
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::FollowedPosition;

    fn camera_at(x: f64, y: f64, level: f64, zoom: f64) -> Camera {
        Camera::following(FollowedPosition { x, y, level }, zoom, 1280, 720)
    }

    #[test]
    fn the_players_own_tile_is_in_the_window() {
        let tiles = tiles_in_window(&camera_at(100.5, 200.5, 0.0, 1.0), 0);
        assert!(tiles.contains(&(100, 200, 0)));
    }

    #[test]
    fn a_far_tile_is_not() {
        let tiles = tiles_in_window(&camera_at(100.5, 200.5, 0.0, 1.0), 0);
        assert!(!tiles.contains(&(100, 260, 0)));
    }

    #[test]
    fn zooming_out_brings_more_tiles_in() {
        let near = tiles_in_window(&camera_at(100.5, 200.5, 0.0, 1.0), 0).len();
        let far = tiles_in_window(&camera_at(100.5, 200.5, 0.0, 2.0), 0).len();
        assert!(far > near);
    }

    #[test]
    fn the_tiles_above_the_player_on_the_next_level_shift_toward_the_south_east() {
        let camera = camera_at(100.5, 200.5, 0.0, 1.0);
        // A tile on level 1 shows 192 units higher, so the window sees tiles 6 squares further along x + y.
        assert!(tiles_in_window(&camera, 1).contains(&(106, 206, 1)));
    }
}
