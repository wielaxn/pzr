//! The depth rule and the same-tile rule on a GPU, with invented sprites (spec render.order.depth.001,
//! render.order.sametile.001). Skipped, with a note, when the machine has no Vulkan adapter at all.

use pz_render_shared::frame::{Atlas, AtlasEntry, Frame, SpriteQuad, TileDraw};
use pz_render_shared::projection::PixelRect;
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const SIZE: u32 = 16;
const SPRITE: u32 = 8;
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const NEAR_END: u8 = 0;
const FAR_END: u8 = 255;

fn solid(colour: [u8; 4]) -> Vec<u8> {
    colour
        .iter()
        .copied()
        .cycle()
        .take((SPRITE * SPRITE * 4) as usize)
        .collect()
}

/// Two 8 by 8 sprites in one atlas: red with depth `red_level`, blue with depth `blue_level`.
fn two_sprites(red_level: u8, blue_level: u8) -> (Atlas, [pz_render_shared::frame::AtlasRect; 2]) {
    let (red, blue) = (solid(RED), solid(BLUE));
    let (red_depth, blue_depth) = (vec![red_level; 64], vec![blue_level; 64]);
    let entries = [
        AtlasEntry {
            width: SPRITE,
            height: SPRITE,
            rgba: &red,
            depth: Some(&red_depth),
        },
        AtlasEntry {
            width: SPRITE,
            height: SPRITE,
            rgba: &blue,
            depth: Some(&blue_depth),
        },
    ];
    let (atlas, rects) = Atlas::pack(&entries).expect("two small sprites fit");
    (atlas, [rects[0], rects[1]])
}

fn quad(left: f64, atlas: pz_render_shared::frame::AtlasRect, tile_key: f32) -> SpriteQuad {
    SpriteQuad {
        rect: PixelRect {
            left,
            top: 4.0,
            width: f64::from(SPRITE),
            height: f64::from(SPRITE),
        },
        atlas,
        frame_rows: (0.0, SPRITE as f32),
        tile_key,
        flat: false,
        light: 1.0,
    }
}

fn pixel(picture: &pz_render_shared::output::Picture, x: u32, y: u32) -> [u8; 3] {
    let at = ((y * picture.width + x) * 4) as usize;
    [picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

/// Renders a frame, or `None` (with a note) when there is no GPU to test on.
fn render(frame: &Frame) -> Option<pz_render_shared::output::Picture> {
    let context = match GpuContext::open(AdapterPreference::Automatic) {
        Ok(context) => context,
        Err(e) => {
            eprintln!("skipped: {e}");
            return None;
        }
    };
    Some(
        TileRenderer::new(&context)
            .render(frame)
            .expect("the frame renders"),
    )
}

fn frame(atlas: Atlas, draws: Vec<TileDraw>) -> Frame {
    Frame {
        width: SIZE,
        height: SIZE,
        atlas,
        draws,
    }
}

fn draw(tile_id: u8, first: bool, quad: SpriteQuad) -> TileDraw {
    TileDraw {
        tile_id,
        first_in_tile: first,
        quad,
    }
}

const OVERLAP: (u32, u32) = (8, 8);
const ONLY_FIRST: (u32, u32) = (5, 8);
const ONLY_SECOND: (u32, u32) = (14, 8);

#[test]
fn the_nearer_tile_wins_whatever_is_drawn_last() {
    let (atlas, [red, blue]) = two_sprites(FAR_END, FAR_END);
    for red_drawn_first in [true, false] {
        // Blue's tile is one key unit nearer than red's.
        let (red_draw, blue_draw) = (
            draw(1, true, quad(2.0, red, 0.0)),
            draw(2, true, quad(8.0, blue, 1.0)),
        );
        let draws = if red_drawn_first {
            vec![red_draw, blue_draw]
        } else {
            vec![blue_draw, red_draw]
        };
        let Some(picture) = render(&frame(atlas.clone(), draws)) else {
            return;
        };
        assert_eq!(
            pixel(&picture, OVERLAP.0, OVERLAP.1),
            [0, 0, 255],
            "blue is nearer (red first: {red_drawn_first})"
        );
        assert_eq!(pixel(&picture, ONLY_FIRST.0, ONLY_FIRST.1), [255, 0, 0]);
        assert_eq!(pixel(&picture, ONLY_SECOND.0, ONLY_SECOND.1), [0, 0, 255]);
    }
}

#[test]
fn within_a_tile_the_depth_picture_orders_pixels() {
    // Same key unit; red's pixels are at the near end of the tile's box, blue's at the far end.
    let (atlas, [red, blue]) = two_sprites(NEAR_END + 1, FAR_END);
    let draws = vec![
        draw(1, true, quad(2.0, red, 5.0)),
        draw(2, true, quad(8.0, blue, 5.0)),
    ];
    let Some(picture) = render(&frame(atlas, draws)) else {
        return;
    };
    assert_eq!(pixel(&picture, OVERLAP.0, OVERLAP.1), [255, 0, 0]);
}

#[test]
fn a_later_sprite_of_the_same_tile_is_painted_over_an_earlier_one_whatever_the_depth_says() {
    // Red is drawn first and is much nearer; blue is the tile's second sprite and still lands on top.
    let (atlas, [red, blue]) = two_sprites(NEAR_END + 1, FAR_END);
    let draws = vec![
        draw(7, true, quad(2.0, red, 5.0)),
        draw(7, false, quad(8.0, blue, 5.0)),
    ];
    let Some(picture) = render(&frame(atlas, draws)) else {
        return;
    };
    assert_eq!(pixel(&picture, OVERLAP.0, OVERLAP.1), [0, 0, 255]);
    assert_eq!(pixel(&picture, ONLY_FIRST.0, ONLY_FIRST.1), [255, 0, 0]);
}

#[test]
fn pixels_with_no_depth_level_are_not_drawn() {
    let (atlas, [red, _]) = two_sprites(0, FAR_END);
    let Some(picture) = render(&frame(atlas, vec![draw(1, true, quad(2.0, red, 0.0))])) else {
        return;
    };
    assert_eq!(pixel(&picture, ONLY_FIRST.0, ONLY_FIRST.1), [0, 0, 0]);
}

#[test]
fn the_light_of_the_square_multiplies_the_colour() {
    let (atlas, [red, _]) = two_sprites(FAR_END, FAR_END);
    let mut half_lit = quad(2.0, red, 0.0);
    half_lit.light = 0.5;
    let Some(picture) = render(&frame(atlas, vec![draw(1, true, half_lit)])) else {
        return;
    };
    let [r, g, b] = pixel(&picture, ONLY_FIRST.0, ONLY_FIRST.1);
    assert!((127..=128).contains(&r) && g == 0 && b == 0, "{r},{g},{b}");
}
