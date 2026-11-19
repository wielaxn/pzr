//! A standing zombie through the whole 3D path at two zoom levels: the zombie skin and outfit of the client's `zombie_look` test (the look files written with
//! `PZR_LOOK_DUMP`, read from `PZR_LOOK_DIR` or `.local/renders/looks`), the idle clip's pose, and the window's pass over a held canvas, at the picture's own
//! resolution (magnification 1) and zoomed in twice (the body at the window's resolution). The pictures are saved under `.local/renders/zombie/`. Skipped, with
//! a note, when the machine has no Vulkan adapter, the install or the look file is missing.

#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use common::body_world::*;
use common::look_files::looks_of_folder;
use pz_render_shared::character_model::{BodySex, clip_start_pose};
use pz_render_shared::ecs::resources::character_models::CharacterModels;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::output::Picture;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{CANVAS_FORMAT, WorldPainter, make_canvas_textures};
use pz_render_vanilla::TileRenderer;

const IDLE_CLIP: &str = "Zombie/Zombie_Idle";
const LOOK_NAME: &str = "zombie_Generic01";
/// A body this many pixels tall or more is a drawn standing person at the picture's resolution (the clothed-character test uses the same bound).
const LEAST_HEIGHT: u32 = 80;
/// The zoom levels: the window shows the picture this many times larger.
const MAGNIFICATIONS: [u32; 2] = [1, 2];
/// The feet of the body in the picture of magnification 1.
const FEET_AT_ONE: (f32, f32) = (120.0, 240.0);
/// How far the sum of the three channels of a pixel must be from the background's, for the pixel to belong to the body (the window's pass
/// changes the grey a little).
const BODY_PIXEL_DISTANCE: i32 = 30;

fn rules() -> RenderRules {
	RenderRules {
		zoom_filter_is_the_stocks: false,
		final_pass_blends_neighbours: false,
		late_objects_are_smooth_when_zoomed_in: true,
		..RenderRules::FAITHFUL
	}
}

fn look_folder() -> PathBuf {
	std::env::var("PZR_LOOK_DIR")
		.map(PathBuf::from)
		.unwrap_or_else(|_| pz_core::local_config::repo_root().join(".local/renders/looks"))
}

/// The rows of the picture that hold pixels unlike the background (the pixel at the top left): the first and the last.
fn body_rows(picture: &Picture) -> Option<(u32, u32)> {
	let background = pixel(picture, 0, 0).map(i32::from);
	let differs = |column: u32, row: u32| {
		let colour = pixel(picture, column, row).map(i32::from);
		colour.iter().zip(background).map(|(a, b)| (a - b).abs()).sum::<i32>() > BODY_PIXEL_DISTANCE
	};
	let rows: Vec<u32> = (0..picture.height)
		.filter(|&row| (0..picture.width).any(|column| differs(column, row)))
		.collect();
	Some((*rows.first()?, *rows.last()?))
}

/// The window's picture of a canvas that holds only the grey floor, with `body` laid over its top-left part at `magnification`.
fn shown(
	body: PosedBody,
	magnification: u32,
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
	let window = (WINDOW.0, WINDOW.1);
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
		picture: (window.0 / magnification, window.1 / magnification),
		window,
		phase: (0, 0),
		rules: rules(),
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: vec![body],
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	context.read_texture_rgba(&target, window).expect("the picture is read back")
}

#[test]
fn the_idle_zombie_is_drawn_at_two_zoom_levels() {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let Ok(install) = pz_core::local_config::oracle_install() else {
		return;
	};
	if !install.join("media/anims_X/Zombie/Zombie_Idle.X").is_file() {
		eprintln!("skipped: no zombie clips in the install");
		return;
	}
	let looks = looks_of_folder(&look_folder());
	let Some((_, look)) = looks.into_iter().find(|(name, _)| name == LOOK_NAME) else {
		eprintln!("skipped: no look file {LOOK_NAME} in {}", look_folder().display());
		return;
	};
	let look = Arc::new(look);
	let mut models = CharacterModels::at(install.clone());
	let loaded = models.dressed(BodySex::Male, &look).expect("the zombie body loads");
	assert!(loaded.skipped.is_empty(), "left out {:?}", loaded.skipped);
	let pose = clip_start_pose(&install, IDLE_CLIP).expect("the idle clip reads");
	let out = pz_core::local_config::repo_root().join(".local/renders/zombie");
	std::fs::create_dir_all(&out).unwrap();
	let mut heights = Vec::new();
	for magnification in MAGNIFICATIONS {
		let mut place = placement(std::f32::consts::FRAC_PI_4);
		place.feet_pixel =
			(FEET_AT_ONE.0 / magnification as f32, FEET_AT_ONE.1 / magnification as f32);
		let to_draw = BodyToDraw {
			meshes: loaded.meshes.clone(),
			rest: loaded.rest.clone(),
			placement: place,
			footprint: loaded.footprint.clone(),
			own_tile: (10, 20, 0),
			shadow: None,
		};
		let picture =
			shown(PosedBody::of(&to_draw, Some(&pose)), magnification, &context, &renderer);
		let (top, bottom) = body_rows(&picture).expect("the zombie is drawn");
		heights.push(bottom - top);
		std::fs::write(
			out.join(format!("zombie_body_x{magnification}.png")),
			picture.to_png().unwrap(),
		)
		.unwrap();
	}
	assert!(heights[0] > LEAST_HEIGHT, "the zombie stands tall: {heights:?}");
	assert!(
		heights[1] >= heights[0] * 3 / 2,
		"zoomed in twice the zombie is about twice as tall: {heights:?}"
	);
}
