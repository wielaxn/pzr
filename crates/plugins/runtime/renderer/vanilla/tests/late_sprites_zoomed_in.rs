//! The sprites the stock draws one by one (furniture, windows, whatever fades) shown zoomed in by a whole number (`spec/render/edges-and-shadows.md`
//! E3a, E4; rule `late_objects_are_smooth_when_zoomed_in`) on a GPU, with invented sprites: their edge is smooth at the window's resolution while the
//! floor stays square pixels, the rule off gives square pixels everywhere, and at zoom 1 nothing changes. Skipped, with a note, when the machine has
//! no Vulkan adapter at all.

// wgpu's handle types are checked for `Send` and `Sync` through a long chain of types.
#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

use std::sync::Arc;

use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::frame::{Atlas, AtlasEntry, AtlasRect, Frame, SpriteQuad, TileDraw};
use pz_render_shared::lighting::SpriteLight;
use pz_render_shared::projection::PixelRect;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{WorldPainter, make_canvas_textures};
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const SIZE: u32 = 16;
const SPRITE: u32 = 8;
const MAGNIFICATION: u32 = 2;
const FLOOR_COLOUR: [u8; 4] = [200, 100, 50, 255];
const OBJECT_COLOUR: [u8; 4] = [0, 0, 255, 255];
const FAR_END: u8 = 255;
/// Where the object's left edge is in the picture; the window shows it at `MAGNIFICATION` times that.
const EDGE_COLUMN: u32 = 4;
/// A window row inside the object and the floor, away from every other edge.
const ROW: u32 = 12;


fn open_context() -> Result<GpuContext, String> {
	crate::gpu_lock::take_the_gpu_for_this_test();
	GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())
}

fn solid(colour: [u8; 4]) -> Vec<u8> {
	colour.iter().copied().cycle().take((SPRITE * SPRITE * 4) as usize).collect()
}

fn floor_and_object() -> (Atlas, AtlasRect, AtlasRect) {
	let (floor, object) = (solid(FLOOR_COLOUR), solid(OBJECT_COLOUR));
	let depth = vec![FAR_END; (SPRITE * SPRITE) as usize];
	let entries = [
		AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba: &floor,
			depth: Some(&depth),
			drawn_at_zero: &[],
		},
		AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba: &object,
			depth: Some(&depth),
			drawn_at_zero: &[],
		},
	];
	let (atlas, rects) = Atlas::pack(&entries).expect("two small sprites fit");
	(atlas, rects[0], rects[1])
}

fn quad(
	left: f64,
	top: f64,
	atlas: AtlasRect,
	tile_key: f32,
) -> SpriteQuad {
	SpriteQuad {
		rect: PixelRect {
			left,
			top,
			width: f64::from(SPRITE),
			height: f64::from(SPRITE),
		},
		atlas,
		frame_rows: (0.0, SPRITE as f32),
		tile_key,
		tie_bias_levels: 0.0,
		faint_tie_bias_levels: 0.0,
		single_depth: false,
		flat: false,
		light: SpriteLight::FULL,
		alpha: 1.0,
		shift_down_pixels: 0.0,
		bilinear: false,
		tree: None,
	}
}

fn draw(
	tile_id: u8,
	quad: SpriteQuad,
	drawn_one_by_one: bool,
) -> TileDraw {
	TileDraw {
		tile_id,
		first_in_tile: true,
		level: 0,
		late_pass: false,
		drawn_one_by_one,
		lamp_glow: false,
		ground_cover_writes_no_depth: false,
		quad,
	}
}

/// A floor over the whole picture and an object of 8 by 8 pixels standing on it, nearer than the floor.
fn scene(object_is_drawn_one_by_one: bool) -> Frame {
	let (atlas, floor, object) = floor_and_object();
	let draws = vec![
		draw(1, quad(0.0, 0.0, floor, 0.0), false),
		draw(2, quad(8.0, 0.0, floor, 0.0), false),
		draw(3, quad(0.0, 8.0, floor, 0.0), false),
		draw(4, quad(8.0, 8.0, floor, 0.0), false),
		draw(5, quad(f64::from(EDGE_COLUMN), 4.0, object, 1.0), object_is_drawn_one_by_one),
	];
	Frame {
		width: SIZE,
		height: SIZE,
		window: (SIZE, SIZE),
		atlas,
		atlas_delta: None,
		later_atlases: Vec::new(),
		rules: RenderRules::FAITHFUL,
		draws,
		body_after_draw: None,
		smallest_key: 0,
		tree_mask: None,
		vision_shadow: None,
		square_lights: None,
		weather: None,
	}
}

/// The rules of the player's window zoomed in: the picture is read by nearest, and the late objects are smooth or not as asked.
fn rules(smooth_late_objects: bool) -> RenderRules {
	RenderRules {
		zoom_filter_is_the_stocks: false,
		final_pass_blends_neighbours: false,
		late_objects_are_smooth_when_zoomed_in: smooth_late_objects,
		..RenderRules::FAITHFUL
	}
}

/// The row of the window picture `ROW` when the canvas of `frame` is shown in a window `magnification` times as large.
fn shown_row(
	context: &GpuContext,
	frame: &Frame,
	magnification: u32,
	rules: RenderRules,
) -> Vec<[u8; 3]> {
	let renderer = TileRenderer::new(context);
	let (canvas, depth) = make_canvas_textures(&context.device, (SIZE, SIZE));
	renderer
		.paint(
			frame,
			CanvasTextures {
				colour: &canvas,
				depth: &depth,
			},
		)
		.expect("the canvas is painted");
	let depth = Arc::new(CanvasDepth {
		texture: depth,
		smallest_key: 0,
	});
	let window = (SIZE * magnification, SIZE * magnification);
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("shown part"),
		size: wgpu::Extent3d {
			width: window.0,
			height: window.1,
			depth_or_array_layers: 1,
		},
		mip_level_count: 1,
		sample_count: 1,
		dimension: wgpu::TextureDimension::D2,
		format: wgpu::TextureFormat::Rgba8Unorm,
		usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
		view_formats: &[],
	});
	renderer.show(&Show {
		canvas: canvas.clone(),
		depth,
		origin: (0, 0),
		picture: (SIZE, SIZE),
		window,
		phase: (0, 0),
		rules,
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: Vec::new(),
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	let shown = context.read_texture_rgba(&target, window).expect("the part is read back");
	let at = |x: u32| {
		let start = ((ROW * window.0 + x) * 4) as usize;
		[shown.rgba[start], shown.rgba[start + 1], shown.rgba[start + 2]]
	};
	(0..window.0).map(at).collect()
}

fn distinct_colours(row: &[[u8; 3]]) -> usize {
	let mut seen: Vec<[u8; 3]> = Vec::new();
	for colour in row {
		if !seen.contains(colour) {
			seen.push(*colour);
		}
	}
	seen.len()
}

#[test]
fn zoomed_in_the_edge_of_a_late_object_is_smooth_and_the_floor_stays_square() {
	let Ok(context) = open_context() else {
		eprintln!("skipped: no GPU");
		return;
	};
	let square = shown_row(&context, &scene(true), MAGNIFICATION, rules(false));
	let smooth = shown_row(&context, &scene(true), MAGNIFICATION, rules(true));
	assert_eq!(
		distinct_colours(&square),
		2,
		"square pixels: the floor and the object, nothing between"
	);
	assert!(
		distinct_colours(&smooth) > 2,
		"the object's edge blends with the floor over the window's own pixels: {smooth:?}"
	);
	assert_eq!(smooth[0], square[0], "the floor far from the object is unchanged");
	let middle = (SIZE * MAGNIFICATION - 2) as usize;
	assert_eq!(smooth[middle], square[middle], "so is the floor at the far side");
}

#[test]
fn an_object_that_is_not_drawn_one_by_one_stays_square_whatever_the_rule_says() {
	let Ok(context) = open_context() else {
		eprintln!("skipped: no GPU");
		return;
	};
	let on = shown_row(&context, &scene(false), MAGNIFICATION, rules(true));
	let off = shown_row(&context, &scene(false), MAGNIFICATION, rules(false));
	assert_eq!(on, off, "a wall or a floor tile is a chunk's square pixels");
}

#[test]
fn at_zoom_one_the_rule_changes_nothing() {
	let Ok(context) = open_context() else {
		eprintln!("skipped: no GPU");
		return;
	};
	let on = shown_row(&context, &scene(true), 1, rules(true));
	let off = shown_row(&context, &scene(true), 1, rules(false));
	assert_eq!(on, off, "nothing is magnified, so every pixel is its own source pixel");
}
