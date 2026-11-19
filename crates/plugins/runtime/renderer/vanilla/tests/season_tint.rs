//! The season tint of the whole picture (`spec/render/lighting.md` Li13): after the colour curve the picture is moved toward its own luminance by the climate's
//! desaturation times its daylight strength. Invented floor; skipped, with a note, when the machine has no Vulkan adapter.

#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::Arc;

use common::body_world::*;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{CANVAS_FORMAT, WorldPainter, make_canvas_textures};
use pz_render_shared::world::DrawPass;
use pz_render_vanilla::TileRenderer;

/// The picture of a red floor shown with `season_tint`.
fn shown(
	season_tint: f32,
	context: &pz_render_vanilla::GpuContext,
	renderer: &TileRenderer,
) -> Picture {
	let floor = piece(RED, -50.0, (0.0, 0.0, WINDOW.0, WINDOW.1), DrawPass::Ordinary);
	let (frame, smallest_key) = frame_of(&[floor]);
	let (colour, depth) = make_canvas_textures(&context.device, (frame.width, frame.height));
	renderer
		.paint(&frame, CanvasTextures { colour: &colour, depth: &depth })
		.expect("the canvas is painted");
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("window picture"),
		size: wgpu::Extent3d { width: WINDOW.0, height: WINDOW.1, depth_or_array_layers: 1 },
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
		picture: WINDOW,
		window: WINDOW,
		phase: (0, 0),
		rules: RenderRules::FAITHFUL,
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: Vec::new(),
		weather: None,
		season_tint,
		outlines: Default::default(),
		zoom: 1.0,
	});
	context.read_texture_rgba(&target, WINDOW).expect("the picture is read back")
}

#[test]
fn a_full_season_tint_leaves_the_picture_grey_and_none_leaves_its_colour() {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let at = (WINDOW.0 / 2, WINDOW.1 / 2);
	let [red, green, blue] = pixel(&shown(0.0, &context, &renderer), at.0, at.1);
	assert!(red > green && red > blue, "no tint: the floor is red {red} {green} {blue}");
	let [red, green, blue] = pixel(&shown(1.0, &context, &renderer), at.0, at.1).map(i32::from);
	assert!((red - green).abs() <= 1 && (green - blue).abs() <= 1, "a full tint: the floor is grey {red} {green} {blue}");
}

#[test]
fn half_the_tint_is_half_the_way_to_the_luminance() {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let at = (WINDOW.0 / 2, WINDOW.1 / 2);
	let [red0, ..] = pixel(&shown(0.0, &context, &renderer), at.0, at.1).map(i32::from);
	let [grey, ..] = pixel(&shown(1.0, &context, &renderer), at.0, at.1).map(i32::from);
	let [red, ..] = pixel(&shown(0.5, &context, &renderer), at.0, at.1).map(i32::from);
	assert!((red - (red0 + grey) / 2).abs() <= 2, "{red0} to {grey}, half way {red}");
}
