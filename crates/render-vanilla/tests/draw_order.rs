//! The depth rule, the same-tile rule, the overlays and the final pass on a GPU, with invented sprites (spec
//! render.order.depth.001, render.order.sametile.001, render.light.switch.001, render.colour.final.001). Skipped, with a note, when the machine has no Vulkan adapter at all.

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
		tie_bias_levels: 0.0,
		flat: false,
		light: 1.0,
	}
}

fn pixel(picture: &pz_render_shared::output::Picture, x: u32, y: u32) -> [u8; 3] {
	let at = ((y * picture.width + x) * 4) as usize;
	[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

/// Renders a frame, or `None` (with a note) when there is no GPU to test on. `with_final_pass` false gives the
/// scene picture the world pass draws.
fn render_picture(
	frame: &Frame,
	with_final_pass: bool,
) -> Option<pz_render_shared::output::Picture> {
	let context = match GpuContext::open(AdapterPreference::Automatic) {
		Ok(context) => context,
		Err(e) => {
			eprintln!("skipped: {e}");
			return None;
		}
	};
	let renderer = TileRenderer::new(&context);
	let picture = if with_final_pass {
		renderer.render(frame)
	} else {
		renderer.render_world_pass(frame)
	};
	Some(picture.expect("the frame renders"))
}

/// The scene picture of the world pass.
fn render(frame: &Frame) -> Option<pz_render_shared::output::Picture> {
	render_picture(frame, false)
}

fn frame(atlas: Atlas, draws: Vec<TileDraw>) -> Frame {
	Frame {
		width: SIZE,
		height: SIZE,
		window: (SIZE, SIZE),
		atlas,
		draws,
	}
}

fn draw(tile_id: u8, first: bool, quad: SpriteQuad) -> TileDraw {
	TileDraw {
		tile_id,
		west_tile_id: None,
		first_in_tile: first,
		level: 0,
		lamp_glow: false,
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

#[test]
fn a_lamp_glow_is_painted_over_its_own_tile_and_hidden_by_a_nearer_tile_drawn_later() {
	// The lamp's tile (id 1) holds a blue wall; the glow (red, same tile, flat) lands on it. A nearer tile (id 2)
	// drawn afterwards covers the glow where the two meet.
	let (atlas, [red, blue]) = two_sprites(FAR_END, FAR_END);
	let wall = draw(1, true, quad(2.0, blue, 0.0));
	let mut glow = draw(1, false, quad(2.0, red, 0.0));
	glow.quad.flat = true;
	glow.lamp_glow = true;
	let nearer = draw(2, true, quad(8.0, blue, 9.0));
	let draws = vec![wall, glow, nearer];
	let Some(picture) = render(&frame(atlas, draws)) else {
		return;
	};
	assert_eq!(pixel(&picture, ONLY_FIRST.0, ONLY_FIRST.1), [255, 0, 0]);
	assert_eq!(pixel(&picture, OVERLAP.0, OVERLAP.1), [0, 0, 255]);
}

/// Spec draw-order O2a: a tile step is 64 depth levels, so two tiles on one plane tie exactly and the later drawn
/// one shows, even where the earlier one has only a faint edge pixel on the same spot. (With 63.75 levels per step the
/// earlier tile's faint pixel would be nearer by a quarter level and leave a hole in the later tile.)
#[test]
fn a_faint_edge_pixel_of_the_earlier_tile_does_not_cut_a_hole_in_the_next_tile_on_the_same_plane() {
	let pixels = (SPRITE * SPRITE) as usize;
	let faint_red = [255u8, 0, 0, 12].repeat(pixels);
	let solid_blue = [0u8, 0, 255, 255].repeat(pixels);
	// The same plane seen from two tiles one step apart: the next tile's picture reads 64 levels higher.
	let (red_depth, blue_depth) = (vec![100u8; pixels], vec![164u8; pixels]);
	let (atlas, rects) = Atlas::pack(&[
		AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba: &faint_red,
			depth: Some(&red_depth),
		},
		AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba: &solid_blue,
			depth: Some(&blue_depth),
		},
	])
	.expect("two small sprites fit");
	let draws = vec![
		draw(1, true, quad(2.0, rects[0], 0.0)),
		draw(2, true, quad(2.0, rects[1], 1.0)),
	];
	let Some(picture) = render(&frame(atlas, draws)) else {
		return;
	};
	assert_eq!(pixel(&picture, 5, 8), [0, 0, 255]);
}

/// Spec draw-order O4b: a tile shows over the pixels the tile one step west drew, even where the depth pictures say the
/// western tile is a little nearer (measured: a chair leg against the table's leg beside it).
#[test]
fn a_tile_wins_over_its_west_neighbour_where_the_depth_says_the_neighbour_is_slightly_nearer() {
	// Red (west tile, id 1) reads 90 levels in the depth picture, blue (id 2, one key unit on: 64 levels farther
	// up the key) reads 255: blue's pixel is 25 levels farther than red's, so by depth alone red would stay.
	let (atlas, [red, blue]) = two_sprites(90, FAR_END);
	let mut east = draw(2, true, quad(8.0, blue, 1.0));
	east.west_tile_id = Some(1);
	let draws = vec![draw(1, true, quad(2.0, red, 0.0)), east];
	let Some(picture) = render(&frame(atlas, draws)) else {
		return;
	};
	assert_eq!(pixel(&picture, OVERLAP.0, OVERLAP.1), [0, 0, 255]);
}

/// Spec draw-order O4b: the rule is for the tile one step west only; another tile slightly farther keeps losing.
#[test]
fn a_tile_that_is_not_the_west_neighbour_still_loses_where_it_is_farther() {
	let (atlas, [red, blue]) = two_sprites(90, FAR_END);
	let mut east = draw(3, true, quad(8.0, blue, 1.0));
	east.west_tile_id = Some(1);
	let draws = vec![draw(2, true, quad(2.0, red, 0.0)), east];
	let Some(picture) = render(&frame(atlas, draws)) else {
		return;
	};
	assert_eq!(pixel(&picture, OVERLAP.0, OVERLAP.1), [255, 0, 0]);
}

/// Spec final-pass S2: the world picture is scaled to the window by a triangle filter as wide as a window pixel's
/// footprint; a picture of one colour keeps its colour and the output has the window's size.
#[test]
fn a_world_picture_twice_the_window_scales_down_keeping_a_flat_colour() {
	let (atlas, [red, _]) = two_sprites(FAR_END, FAR_END);
	let mut world = frame(atlas, vec![draw(1, true, quad(2.0, red, 0.0))]);
	world.width = 2 * SIZE;
	world.height = 2 * SIZE;
	// An 8 by 8 sprite is 4 by 4 window pixels after the scale: draw it 16 pixels wide so it keeps a flat middle.
	world.draws[0].quad.rect = PixelRect {
		left: 4.0,
		top: 8.0,
		width: 16.0,
		height: 16.0,
	};
	let Some(picture) = render_picture(&world, true) else {
		return;
	};
	assert_eq!((picture.width, picture.height), (SIZE, SIZE));
	let expected = colour_curve([255.0, 0.0, 0.0]);
	let got = pixel(&picture, 6, 8);
	assert!(close(got, expected), "{got:?} against {expected:?}");
}

/// Final-pass spec F1 on one 8-bit channel triple, worked out in floating point (the spec's numbers).
fn colour_curve(rgb: [f64; 3]) -> [u8; 3] {
	let luminance = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
	rgb.map(|c| {
		let desaturated = 0.9 * c / 255.0 + 0.1 * luminance / 255.0;
		let out = (1.2 * (desaturated - 0.4) + 0.4).clamp(0.0, 1.0);
		(out * 255.0).round() as u8
	})
}

fn close(a: [u8; 3], b: [u8; 3]) -> bool {
	a.iter().zip(&b).all(|(x, y)| x.abs_diff(*y) <= 1)
}

/// One red sprite at (2, 4), 8 by 8 pixels, on the black picture, with the final pass.
fn red_square_on_black() -> Option<pz_render_shared::output::Picture> {
	let (atlas, [red, _]) = two_sprites(FAR_END, FAR_END);
	render_picture(
		&frame(atlas, vec![draw(1, true, quad(2.0, red, 0.0))]),
		true,
	)
}

#[test]
fn the_final_pass_puts_the_inside_of_a_sprite_through_the_colour_curve() {
	let Some(picture) = red_square_on_black() else {
		return;
	};
	let expected = colour_curve([255.0, 0.0, 0.0]);
	let got = pixel(&picture, 5, 8);
	assert!(close(got, expected), "{got:?} against {expected:?}");
}

#[test]
fn the_final_pass_lets_the_right_and_upper_neighbours_leak_in() {
	let Some(picture) = red_square_on_black() else {
		return;
	};
	// Left of the sprite, the right neighbour and the upper right neighbour are red: weights 5/36 and 1/36.
	let left_of_sprite = colour_curve([255.0 * 6.0 / 36.0, 0.0, 0.0]);
	assert!(
		close(pixel(&picture, 1, 8), left_of_sprite),
		"{:?}",
		pixel(&picture, 1, 8)
	);
	// Below the sprite, the upper neighbour and the upper right neighbour are red.
	assert!(
		close(pixel(&picture, 5, 12), left_of_sprite),
		"{:?}",
		pixel(&picture, 5, 12)
	);
	// Right of the sprite and above it nothing leaks in.
	assert_eq!(pixel(&picture, 10, 8), [0, 0, 0]);
	assert_eq!(pixel(&picture, 5, 3), [0, 0, 0]);
}

#[test]
fn at_whole_pixel_positions_every_screen_pixel_is_exactly_one_texture_pixel() {
	// A 4 by 4 sprite of 16 different colours, with the atlas's neighbouring pixels all different from them.
	let texels: Vec<u8> = (0..16u32)
		.flat_map(|i| {
			[
				(i % 4 * 60) as u8 + 5,
				(i / 4 * 60) as u8 + 5,
				100 + i as u8,
				255,
			]
		})
		.collect();
	let (atlas, rects) = Atlas::pack(&[AtlasEntry {
		width: 4,
		height: 4,
		rgba: &texels,
		depth: None,
	}])
	.expect("one small sprite fits");
	let mut sprite = quad(3.0, rects[0], 0.0);
	sprite.rect = PixelRect {
		left: 3.0,
		top: 2.0,
		width: 4.0,
		height: 4.0,
	};
	sprite.flat = true;
	let Some(picture) = render(&frame(atlas, vec![draw(1, true, sprite)])) else {
		return;
	};
	for row in 0..4u32 {
		for column in 0..4u32 {
			let want = &texels[((row * 4 + column) * 4) as usize..][..3];
			assert_eq!(
				pixel(&picture, 3 + column, 2 + row),
				[want[0], want[1], want[2]],
				"pixel {column},{row}"
			);
		}
	}
	assert_eq!(
		pixel(&picture, 2, 3),
		[0, 0, 0],
		"nothing bleeds out of the sprite"
	);
	assert_eq!(pixel(&picture, 7, 3), [0, 0, 0]);
}
