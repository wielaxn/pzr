//! The aim marker's pass on a GPU (spec render.aimring.*, `spec/render/aim-ring.md` AR6, AR9 to AR12, AR14): a world picture of one colour goes
//! through the compose stage with and without the marker, and the difference is the marker alone. The CPU rules of `pz-render-shared` are the
//! reference. Skipped, with a note, when the machine has no Vulkan adapter or no install.

// wgpu's handle types are checked for `Send` through a long chain of types.
#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

#[path = "common/marker_scene.rs"]
mod marker_scene;

use marker_scene::*;
use pz_render_shared::aim_marker::{
	MarkerPictures, PixelRect, SpriteLook, blend_marker, marker_colour, ring_alpha, ring_rectangle,
};
use pz_render_shared::output::Picture;

const PLAIN_GREY: [u8; 4] = [130, 130, 130, 255];
/// The picture's own mask: pixels whose alpha is above this (AR10).
const MASK_ALPHA: f32 = 0.1;
/// The mask pixels of the pinned build's ring picture (AR10).
const RING_MASK_PIXELS: usize = 312;
/// A level of the 8-bit picture.
const ONE_LEVEL: f32 = 1.0;

fn level(value: f32) -> f32 {
	value * 255.0
}

/// The window pixels the ring's mask covers at this pointer and zoom 1, inside the window.
fn mask_pixels(
	pictures: &mut MarkerPictures,
	pointer: (i32, i32),
) -> Vec<(u32, u32)> {
	let image = pictures
		.get(pz_render_shared::aim_marker::MarkerPicture::Ring)
		.expect("the install has the ring picture");
	let rect = ring_rectangle(pointer, 1.0);
	let mut covered = Vec::new();
	for row in 0..image.height {
		for column in 0..image.width {
			let alpha = image.pixels[((row * image.width + column) * 4 + 3) as usize];
			let (x, y) = (rect.left + column as i32, rect.top + row as i32);
			let inside = (0..WINDOW.0 as i32).contains(&x) && (0..WINDOW.1 as i32).contains(&y);
			if f32::from(alpha) / 255.0 > MASK_ALPHA && inside {
				covered.push((x as u32, y as u32));
			}
		}
	}
	covered
}

fn assert_halfway_to(
	with: &Picture,
	without: &Picture,
	at: (u32, u32),
	target: f32,
	alpha: f32,
) {
	let before = pixel(without, at.0, at.1);
	let after = pixel(with, at.0, at.1);
	for channel in 0..3 {
		let expected = (1.0 - alpha) * f32::from(before[channel]) + alpha * level(target);
		assert!(
			(f32::from(after[channel]) - expected).abs() <= ONE_LEVEL,
			"at {at:?} channel {channel}: {} against {expected}",
			after[channel]
		);
	}
}

#[test]
fn the_gpu_colour_agrees_with_the_cpu_rule_on_grey_green_dark_and_bright_pictures() {
	let Some(mut compose) = Compose::open() else {
		return;
	};
	let square = PixelRect {
		left: 600,
		top: 300,
		width: 20,
		height: 20,
	};
	let worlds: [[u8; 4]; 5] = [
		PLAIN_GREY,
		[40, 160, 60, 255],
		[20, 20, 20, 255],
		[255, 255, 255, 255],
		[230, 40, 40, 255],
	];
	for world in worlds {
		let alpha = 0.5;
		let sprite = solid_sprite(
			square,
			SpriteLook::Inverse {
				alpha,
			},
			[255, 255, 255, 255],
		);
		let plain = compose.picture(world, Vec::new());
		let marked = compose.picture(world, vec![sprite]);
		let world_colour = [world[0], world[1], world[2]].map(|v| f32::from(v) / 255.0);
		for (x, y) in [(600, 300), (610, 310), (619, 319)] {
			let screen = pixel(&plain, x, y).map(|v| f32::from(v) / 255.0);
			let expected = blend_marker(screen, marker_colour(world_colour), alpha);
			let got = pixel(&marked, x, y);
			for channel in 0..3 {
				assert!(
					(f32::from(got[channel]) - level(expected[channel])).abs() <= ONE_LEVEL,
					"world {world:?} at ({x}, {y}) channel {channel}: {} against {}",
					got[channel],
					level(expected[channel])
				);
			}
		}
		assert_eq!(
			differing_pixels(&plain, &marked).len(),
			400,
			"world {world:?}: only the square"
		);
	}
}

#[test]
fn at_zoom_one_over_grey_the_312_mask_pixels_move_halfway_to_white_and_no_other_pixel_changes() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let plain = compose.picture(PLAIN_GREY, Vec::new());
	let marked = compose.picture(PLAIN_GREY, ring(&mut pictures, POINTER, 1.0, 5));
	let mut changed = differing_pixels(&plain, &marked);
	let mut mask = mask_pixels(&mut pictures, POINTER);
	changed.sort_unstable();
	mask.sort_unstable();
	assert_eq!(mask.len(), RING_MASK_PIXELS);
	assert_eq!(changed, mask, "the marker changes exactly the mask's pixels");
	for at in mask {
		assert_halfway_to(&marked, &plain, at, 1.0, 0.5);
	}
}

#[test]
fn the_six_option_values_give_their_alphas_on_plain_grey() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let plain = compose.picture(PLAIN_GREY, Vec::new());
	let mask = mask_pixels(&mut pictures, POINTER);
	for option in 1..=6 {
		let alpha = ring_alpha(option).expect("the option is on");
		let marked = compose.picture(PLAIN_GREY, ring(&mut pictures, POINTER, 1.0, option));
		for &at in &mask {
			assert_halfway_to(&marked, &plain, at, 1.0, alpha);
		}
	}
}

#[test]
fn a_pointer_at_the_right_edge_is_cut_by_the_window() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let edge = (1275, 99);
	let plain = compose.picture(PLAIN_GREY, Vec::new());
	let marked = compose.picture(PLAIN_GREY, ring(&mut pictures, edge, 1.0, 5));
	let changed = differing_pixels(&plain, &marked);
	assert_eq!(changed.len(), 264, "the mask pixels that lie inside the window");
	assert_eq!(changed.iter().map(|&(x, _)| x).max(), Some(WINDOW.0 - 1));
}

#[test]
fn over_a_bright_and_a_black_picture_the_marker_is_black_and_white_at_the_alpha() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let mask = mask_pixels(&mut pictures, POINTER);
	for (world, target) in [([255, 255, 255, 255], 0.0), ([0, 0, 0, 255], 1.0)] {
		let plain = compose.picture(world, Vec::new());
		let marked = compose.picture(world, ring(&mut pictures, POINTER, 1.0, 5));
		for &at in &mask {
			assert_halfway_to(&marked, &plain, at, target, 0.5);
		}
	}
}

#[test]
fn the_ring_is_drawn_after_the_final_pass_so_its_pixels_are_blended_with_the_screen_the_pass_made()
{
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let plain = compose.picture([20, 20, 20, 255], Vec::new());
	let marked = compose.picture([20, 20, 20, 255], ring(&mut pictures, POINTER, 1.0, 5));
	let (x, y) = mask_pixels(&mut pictures, POINTER)[0];
	let screen = pixel(&plain, x, y).map(|v| f32::from(v) / 255.0);
	let expected = blend_marker(screen, marker_colour([20.0 / 255.0; 3]), 0.5);
	let got = pixel(&marked, x, y);
	assert!((f32::from(got[0]) - level(expected[0])).abs() <= ONE_LEVEL);
	// the picture the final pass made differs from the world picture (its curve darkens a dark grey), so blending with the world's own pixel
	// would give another value
	let world_blend = blend_marker([20.0 / 255.0; 3], marker_colour([20.0 / 255.0; 3]), 0.5);
	assert!((level(world_blend[0]) - f32::from(got[0])).abs() > ONE_LEVEL);
}
