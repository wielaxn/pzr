//! Zoomed in (the picture smaller than the window and read by nearest) the stock draws the 3D body at the window's resolution over the enlarged picture, not into the
//! zoom-1 picture where it would be made of square blocks of the magnification (`spec/render/edges-and-shadows.md` E3a, the stock's frames at zoom 0.5 and 0.25; rule
//! `late_objects_are_smooth_when_zoomed_in`). Invented pieces and a flat strip for a body; skipped, with a note, when the machine has no Vulkan adapter.

#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::collections::BTreeSet;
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
/// The window shows the picture's top-left part twice as large.
const MAGNIFICATION: u32 = 2;
/// The strip's feet in the half-size picture.
const FEET_IN_PICTURE: (f32, f32) = (60.0, 120.0);
/// The least amount by which the strip's blue exceeds the other channels of a pixel that shows the strip.
const BLUE_OVER_THE_REST: i32 = 100;

/// The rules of the player's window zoomed in: the picture is read by nearest, and the stock's window-scale drawing is on or off.
fn rules(at_the_windows_scale: bool) -> RenderRules {
	RenderRules {
		zoom_filter_is_the_stocks: false,
		final_pass_blends_neighbours: false,
		late_objects_are_smooth_when_zoomed_in: at_the_windows_scale,
		..RenderRules::FAITHFUL
	}
}

/// The strip, facing so that its edges are slanted, standing at `FEET_IN_PICTURE` of the picture; at the window's scale its feet are at that place times the magnification.
fn the_body() -> pz_render_shared::types::posed_body::PosedBody {
	let model = strip(BLUE);
	let mut placement = placement(0.0);
	placement.feet_pixel = FEET_IN_PICTURE;
	posed(&model, SkinPalette::identity(2), placement)
}

/// The window's picture of the half-size part of a canvas that holds only a floor, with the body laid over it.
fn shown(
	rules: RenderRules,
	context: &pz_render_vanilla::GpuContext,
	renderer: &TileRenderer,
) -> Picture {
	let (frame, smallest_key) = frame_of(&[background()]);
	let (colour, depth) = make_canvas_textures(&context.device, (frame.width, frame.height));
	renderer
		.paint(&frame, CanvasTextures { colour: &colour, depth: &depth })
		.expect("the canvas is painted");
	let window = (WINDOW.0, WINDOW.1);
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("window picture"),
		size: wgpu::Extent3d { width: window.0, height: window.1, depth_or_array_layers: 1 },
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: CANVAS_FORMAT,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
		view_formats: &[],
	});
	renderer.show(&Show {
		canvas: colour,
		depth: Arc::new(CanvasDepth { texture: depth, smallest_key }),
		origin: (0, 0),
		picture: (window.0 / MAGNIFICATION, window.1 / MAGNIFICATION),
		window,
		phase: (0, 0),
		rules,
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: vec![the_body()],
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	context.read_texture_rgba(&target, window).expect("the picture is read back")
}

/// The first column of each row that shows the strip.
fn left_edges(picture: &Picture) -> BTreeSet<u32> {
	(0..picture.height)
		.filter_map(|row| {
			(0..picture.width).find(|&column| {
				let [red, green, blue] = pixel(picture, column, row).map(i32::from);
				blue - red.max(green) >= BLUE_OVER_THE_REST
			})
		})
		.collect()
}

#[test]
fn zoomed_in_the_body_is_drawn_at_the_windows_resolution() {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let at_the_windows_scale = left_edges(&shown(rules(true), &context, &renderer));
	let square = left_edges(&shown(rules(false), &context, &renderer));
	assert!(!square.is_empty() && !at_the_windows_scale.is_empty(), "the strip is drawn");
	assert!(
		square.iter().all(|column| column % MAGNIFICATION == 0),
		"into the zoom-1 picture the slanted edge steps by whole blocks of {MAGNIFICATION} window pixels: {square:?}"
	);
	assert!(
		at_the_windows_scale.iter().any(|column| column % MAGNIFICATION == 1),
		"at the window's resolution the edge steps by single window pixels: {at_the_windows_scale:?}"
	);
}
