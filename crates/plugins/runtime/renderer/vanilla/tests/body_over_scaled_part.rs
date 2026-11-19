//! Where the stock's averaging filter scales the picture (0.75, and every level zoomed out) the stock draws the 3D body at the window's resolution, hard-edged, over the
//! scaled picture, not into the picture before the filter blends its edges with the floor (`spec/render/edges-and-shadows.md` E3a; the stock's frames of
//! `r_charlook_levels_fence_lit` at 2560 by 1440). Invented pieces and a flat strip for a body; skipped, with a note, when the machine has no Vulkan adapter.

#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::Arc;

use common::body_world::*;
use pz_render_shared::character_model::SkinPalette;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{CANVAS_FORMAT, WorldPainter, make_canvas_textures};
use pz_render_vanilla::TileRenderer;

const BLUE: [u8; 4] = [0, 0, 255, 255];
/// How much more blue than the other channels a pixel of the strip has over the grey floor: 255 against 90.
const FULL_BLUE_OVER_THE_REST: i32 = 165;
/// Where the strip's feet stand in the picture's pixels: the middle of the picture, low.
fn feet_in(picture: (u32, u32)) -> (f32, f32) {
	(picture.0 as f32 / 2.0, picture.1 as f32 * 0.8)
}

/// The rules of a level the stock's averaging filter scales; the window-scale drawing is on or off.
fn rules(at_the_windows_scale: bool) -> RenderRules {
	RenderRules {
		zoom_filter_is_the_stocks: true,
		final_pass_blends_neighbours: false,
		bodies_are_drawn_at_the_windows_scale: at_the_windows_scale,
		..RenderRules::FAITHFUL
	}
}

fn the_body(picture: (u32, u32)) -> pz_render_shared::types::posed_body::PosedBody {
	let model = strip(BLUE);
	let mut placement = placement(0.0);
	placement.feet_pixel = feet_in(picture);
	posed(&model, SkinPalette::identity(2), placement)
}

/// The window's picture of the part of a canvas that holds only a floor (the canvas is `WINDOW` big), `picture` pixels of it from its corner, with the body laid
/// over it, in a window of `window` pixels.
fn shown(
	rules: RenderRules,
	picture: (u32, u32),
	window: (u32, u32),
	context: &pz_render_vanilla::GpuContext,
	renderer: &TileRenderer,
) -> Picture {
	let (frame, smallest_key) = frame_of(&[background()]);
	let (colour, depth) = make_canvas_textures(&context.device, (frame.width, frame.height));
	renderer
		.paint(
			&frame,
			CanvasTextures {
				colour: &colour,
				depth: &depth,
			},
		)
		.expect("the canvas is painted");
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("window picture"),
		size: wgpu::Extent3d {
			width: window.0,
			height: window.1,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: CANVAS_FORMAT,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
		view_formats: &[],
	});
	renderer.show(&Show {
		canvas: colour,
		depth: Arc::new(CanvasDepth {
			texture: depth,
			smallest_key,
		}),
		origin: (0, 0),
		picture,
		window,
		phase: (0, 0),
		rules,
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: vec![the_body(picture)],
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	context.read_texture_rgba(&target, window).expect("the picture is read back")
}

/// How many pixels show the strip partly: neither the floor nor the whole strip.
fn partly_covered(picture: &Picture) -> usize {
	(0..picture.height)
		.flat_map(|row| (0..picture.width).map(move |column| (column, row)))
		.filter(|&(column, row)| {
			let [red, green, blue] = pixel(picture, column, row).map(i32::from);
			let over = blue - red.max(green);
			over > FULL_BLUE_OVER_THE_REST / 5 && over < FULL_BLUE_OVER_THE_REST * 4 / 5
		})
		.count()
}

fn whole_strip_pixels(picture: &Picture) -> usize {
	(0..picture.height)
		.flat_map(|row| (0..picture.width).map(move |column| (column, row)))
		.filter(|&(column, row)| {
			let [red, green, blue] = pixel(picture, column, row).map(i32::from);
			blue - red.max(green) >= FULL_BLUE_OVER_THE_REST * 4 / 5
		})
		.count()
}

fn check_a_level(
	picture: (u32, u32),
	window: (u32, u32),
	what: &str,
) {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let in_the_picture = shown(rules(false), picture, window, &context, &renderer);
	let at_the_windows_scale = shown(rules(true), picture, window, &context, &renderer);
	assert!(
		whole_strip_pixels(&in_the_picture) > 0 && whole_strip_pixels(&at_the_windows_scale) > 0,
		"{what}: the strip is drawn both ways"
	);
	assert!(
		partly_covered(&in_the_picture) > 0,
		"{what}: scaled with the picture the strip's edge is blended with the floor"
	);
	assert_eq!(
		partly_covered(&at_the_windows_scale),
		0,
		"{what}: drawn at the window's resolution the strip's edge is hard"
	);
}

#[test]
fn at_three_quarters_the_body_is_drawn_at_the_windows_resolution_with_a_hard_edge() {
	check_a_level((WINDOW.0 * 3 / 4, WINDOW.1 * 3 / 4), WINDOW, "zoom 0.75");
}

#[test]
fn zoomed_out_the_body_is_drawn_at_the_windows_resolution_with_a_hard_edge() {
	check_a_level(WINDOW, (WINDOW.0 / 2, WINDOW.1 / 2), "zoom 2");
}

#[test]
fn zoomed_out_by_a_fraction_the_body_is_drawn_at_the_windows_resolution_with_a_hard_edge() {
	check_a_level(WINDOW, (WINDOW.0 * 4 / 5, WINDOW.1 * 4 / 5), "zoom 1.25");
}
