//! The firearm reticle on a GPU (spec render.aimring.reticle.001, `spec/render/aim-ring.md` AR15 to AR18): its pictures from the install are laid
//! white and opaque at the pointer pair, the arcs at their distance, and the bright pixels fall where the stock's frames put them
//! (`.local/golden/render/aim-ring/`). Skipped, with a note, when the machine has no Vulkan adapter, no install or no golden.

// wgpu's handle types are checked for `Send` through a long chain of types.
#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

#[path = "common/marker_scene.rs"]
mod marker_scene;

use std::collections::BTreeSet;
use std::path::PathBuf;

use marker_scene::*;
use pz_render_shared::aim_marker::{
	AimMarkerOptions, MarkerDraw, MarkerInputs, MarkerPictures, MarkerSituation, plan_marker,
	reticle_sprites,
};
use pz_render_shared::output::Picture;

const PLAIN_GREY: [u8; 4] = [90, 90, 90, 255];
const GOLDEN_RUN: &str = ".local/golden/render/aim-ring/aimring-20261111T030847Z-7fbe41/shots";
/// The reticle's pixels are pure white in the stock's frames (the world around them is never).
const WHITE_LEVEL: u8 = 250;
const BRIGHT_PIXELS_OF_A_RETICLE: usize = 202;
/// How many of those pixels may differ from the stock's: the tile's edge pixels depend on the stock's own shrinking of the picture, which one
/// cutoff does not reproduce for all five pictures.
/// The centre circle's bright pixels in the stock's frames.
const CENTRE_CIRCLE_PIXELS: usize = 88;
const EDGE_PIXELS_THAT_MAY_DIFFER: usize = 24;

fn reticle(
	pictures: &mut MarkerPictures,
	options: &AimMarkerOptions,
	arc_distance: f32,
) -> Vec<MarkerDraw> {
	reticle_sprites(options, POINTER, 1.0, arc_distance)
		.into_iter()
		.map(|sprite| draw(pictures, sprite))
		.collect()
}

fn bright_pixels(picture: &Picture) -> BTreeSet<(u32, u32)> {
	(0..picture.height)
		.flat_map(|y| (0..picture.width).map(move |x| (x, y)))
		.filter(|&(x, y)| pixel(picture, x, y).iter().all(|&level| level >= WHITE_LEVEL))
		.collect()
}

fn golden_bright_pixels(frame: &str) -> Option<BTreeSet<(u32, u32)>> {
	let path: PathBuf =
		pz_core::local_config::repo_root().join(GOLDEN_RUN).join(format!("{frame}.png"));
	let bytes = std::fs::read(&path).ok()?;
	let image = pz_assets::decode_png(&bytes).ok()?;
	let picture = Picture {
		width: image.width,
		height: image.height,
		rgba: image.pixels,
	};
	Some(bright_pixels(&picture))
}

/// A test of whether a window pixel is in one of the reticle's five pictures.
type PartOfWindow = Box<dyn Fn(u32, u32) -> bool>;

/// The box of the bright pixels in a part of the window.
fn bounds(
	pixels: &BTreeSet<(u32, u32)>,
	inside: impl Fn(u32, u32) -> bool,
) -> (u32, u32, u32, u32) {
	let part: Vec<_> = pixels.iter().filter(|&&(x, y)| inside(x, y)).collect();
	let left = part.iter().map(|p| p.0).min().expect("some bright pixels");
	let right = part.iter().map(|p| p.0).max().expect("some bright pixels");
	let top = part.iter().map(|p| p.1).min().expect("some bright pixels");
	let bottom = part.iter().map(|p| p.1).max().expect("some bright pixels");
	(left, right, top, bottom)
}

/// Our reticle's bright pixels against the stock's frame, for a steady arc distance, within a pixel of every box.
fn assert_matches_golden(
	frame: &str,
	arc_distance: f32,
) {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let Some(golden) = golden_bright_pixels(frame) else {
		eprintln!("skipped: no golden frame {frame}");
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let marker = reticle(&mut pictures, &AimMarkerOptions::default(), arc_distance);
	let ours = bright_pixels(&compose.picture(PLAIN_GREY, marker));
	let differing = ours.symmetric_difference(&golden).count();
	eprintln!("{frame}: {differing} of the {} bright pixels differ from the stock's", golden.len());
	assert!(
		differing <= EDGE_PIXELS_THAT_MAY_DIFFER,
		"{frame}: {differing} of the bright pixels differ from the stock's"
	);
	let (px, py) = (POINTER.0 as u32, POINTER.1 as u32);
	let parts: [(&str, PartOfWindow); 5] = [
		("centre", Box::new(move |x, y| x.abs_diff(px) <= 9 && y.abs_diff(py) <= 9)),
		("left", Box::new(move |x, y| x < px - 12 && y.abs_diff(py) <= 10)),
		("right", Box::new(move |x, y| x > px + 12 && y.abs_diff(py) <= 10)),
		("up", Box::new(move |x, y| y < py - 12 && x.abs_diff(px) <= 10)),
		("down", Box::new(move |x, y| y > py + 12 && x.abs_diff(px) <= 10)),
	];
	for (name, inside) in parts {
		let (a, b) = (bounds(&ours, &inside), bounds(&golden, &inside));
		for (ours, stock) in [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)] {
			assert!(ours.abs_diff(stock) <= 1, "{frame} {name}: ours {a:?}, the stock's {b:?}");
		}
	}
}

#[test]
fn the_pistol_reticle_lands_where_the_stocks_frame_has_it() {
	assert_matches_golden("w_handgun_rmb", 36.0);
}

#[test]
fn the_shotgun_reticle_lands_where_the_stocks_frame_has_it() {
	assert_matches_golden("w_shotgun_rmb", 37.0);
}

#[test]
fn the_rifle_reticle_lands_where_the_stocks_frame_has_it() {
	assert_matches_golden("w_rifle_rmb", 57.0);
}

#[test]
fn with_an_aimed_firearm_no_ring_pixel_is_drawn() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let options = AimMarkerOptions::default();
	let planned = plan_marker(MarkerInputs {
		situation: MarkerSituation {
			aiming: true,
			dead: false,
			paused: false,
			aimed_firearm: true,
			iso_cursor: options.iso_cursor,
		},
		pointer: POINTER,
		zoom: 1.0,
		options: &options,
		arc_distance: 36.0,
	});
	let marker: Vec<MarkerDraw> =
		planned.into_iter().map(|sprite| draw(&mut pictures, sprite)).collect();
	let plain = compose.picture(PLAIN_GREY, Vec::new());
	let marked = compose.picture(PLAIN_GREY, marker);
	// the ring's pole runs 100 rows below the pointer; the reticle ends 8 rows below its lowest arc
	for row in 360..400 {
		assert_eq!(pixel(&marked, 901, row), pixel(&plain, 901, row), "row {row}");
	}
}

#[test]
fn the_reticle_ignores_the_ring_option_and_the_arcs_are_white_and_opaque() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let options = AimMarkerOptions {
		iso_cursor: 2,
		..AimMarkerOptions::default()
	};
	let marker = reticle(&mut pictures, &options, 36.0);
	let bright = bright_pixels(&compose.picture(PLAIN_GREY, marker)).len();
	assert!(
		bright.abs_diff(BRIGHT_PIXELS_OF_A_RETICLE) <= EDGE_PIXELS_THAT_MAY_DIFFER,
		"{bright} bright pixels"
	);
}

#[test]
fn the_centre_circle_option_off_leaves_the_four_arcs() {
	let (Some(install), Some(mut compose)) = (install(), Compose::open()) else {
		return;
	};
	let mut pictures = MarkerPictures::of_install(install);
	let options = AimMarkerOptions {
		show_reticle_texture: false,
		..AimMarkerOptions::default()
	};
	let marker = reticle(&mut pictures, &options, 36.0);
	let arcs_only = bright_pixels(&compose.picture(PLAIN_GREY, marker));
	let arc_pixels = BRIGHT_PIXELS_OF_A_RETICLE - CENTRE_CIRCLE_PIXELS;
	assert!(
		arcs_only.len().abs_diff(arc_pixels) <= EDGE_PIXELS_THAT_MAY_DIFFER,
		"{} bright pixels",
		arcs_only.len()
	);
}
