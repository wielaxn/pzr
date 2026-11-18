//! The vision polygon laid over a finished picture (`spec/render/vision-darkening.md` VD7, D223) on a GPU, with invented sprites: the floors it
//! darkens lose its share of their colour, objects do not, and the polygon laid over the window's part of a canvas gives the picture the whole frame
//! gives. Skipped, with a note, when the machine has no Vulkan adapter at all.

// wgpu's handle types are checked for `Send` and `Sync` through a long chain of types.
#![recursion_limit = "256"]

use std::sync::{Arc, Mutex};

use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::frame::{Atlas, AtlasEntry, AtlasRect, Frame, SpriteQuad, TileDraw};
use pz_render_shared::lighting::SpriteLight;
use pz_render_shared::lighting::vision_shadow::VisionShadow;
use pz_render_shared::output::Picture;
use pz_render_shared::projection::PixelRect;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{WorldPainter, make_canvas_textures};
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const SIZE: u32 = 16;
const SPRITE: u32 = 8;
const FLOOR_COLOUR: [u8; 4] = [200, 100, 50, 255];
const OBJECT_COLOUR: [u8; 4] = [0, 0, 255, 255];
const FAR_END: u8 = 255;
/// The black's strength of the polygon in these tests: a tenth.
const STRENGTH: f32 = 0.1;
/// Window pixels to a texel of the mask.
const TEXEL: u32 = 2;
/// The columns of the picture left of this one are inside the polygon.
const SHADOW_EDGE: u32 = 8;

static OPENING: Mutex<()> = Mutex::new(());

fn open_context() -> Result<GpuContext, String> {
	let _one_at_a_time = OPENING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
	GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())
}

fn solid(colour: [u8; 4]) -> Vec<u8> {
	colour.iter().copied().cycle().take((SPRITE * SPRITE * 4) as usize).collect()
}

/// A floor sprite and an object sprite, both 8 by 8, in one atlas.
fn floor_and_object() -> (Atlas, AtlasRect, AtlasRect) {
	let (floor, object) = (solid(FLOOR_COLOUR), solid(OBJECT_COLOUR));
	let depth = vec![FAR_END; (SPRITE * SPRITE) as usize];
	let entries = [
		AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba: &floor,
			depth: Some(&depth),
		},
		AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba: &object,
			depth: Some(&depth),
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
	light: SpriteLight,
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
		light,
		alpha: 1.0,
		shift_down_pixels: 0.0,
		bilinear: false,
		tree: None,
	}
}

fn draw(
	tile_id: u8,
	quad: SpriteQuad,
) -> TileDraw {
	TileDraw {
		tile_id,
		first_in_tile: true,
		level: 0,
		late_pass: false,
		drawn_one_by_one: false,
		lamp_glow: false,
		ground_cover_writes_no_depth: false,
		quad,
	}
}

/// The polygon's mask over the picture: the columns left of [`SHADOW_EDGE`] are inside.
fn polygon() -> Arc<VisionShadow> {
	let (width, height) = (SIZE / TEXEL, SIZE / TEXEL);
	let coverage = (0..height)
		.flat_map(|_| {
			(0..width).map(|column| {
				if column * TEXEL < SHADOW_EDGE {
					255
				} else {
					0
				}
			})
		})
		.collect();
	Arc::new(VisionShadow {
		width,
		height,
		coverage,
		picture_pixels_per_texel: TEXEL as f32,
		grid_shift: (0.0, 0.0),
		alpha: STRENGTH,
	})
}

fn frame(
	atlas: Atlas,
	draws: Vec<TileDraw>,
	vision_shadow: Option<Arc<VisionShadow>>,
) -> Frame {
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
		vision_shadow,
		square_lights: None,
		weather: None,
	}
}

fn pixel(
	picture: &Picture,
	x: u32,
	y: u32,
) -> [u8; 3] {
	let at = ((y * picture.width + x) * 4) as usize;
	[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

fn within_one_level(
	got: [u8; 3],
	wanted: [f32; 3],
) -> bool {
	got.iter().zip(wanted).all(|(got, wanted)| (f32::from(*got) - wanted).abs() <= 1.0)
}

/// The colour of a pixel of the floor picture after the polygon's black of strength `STRENGTH` has taken its share.
fn darkened(colour: [u8; 4]) -> [f32; 3] {
	[0, 1, 2].map(|channel| f32::from(colour[channel]) * (1.0 - STRENGTH))
}

/// The floor at the left half of the picture, in the polygon's shadow, and at the right, outside it, with the object over the floor's middle.
fn lit_scene(vision_shadow: Option<Arc<VisionShadow>>) -> Frame {
	let (atlas, floor, object) = floor_and_object();
	let marked = SpriteLight::FULL.darkened_by_vision();
	let draws = vec![
		draw(1, quad(0.0, 0.0, floor, 0.0, marked)),
		draw(2, quad(8.0, 0.0, floor, 0.0, marked)),
		// the object stands over the left floor's lower right corner, nearer than the floor
		draw(3, quad(4.0, 4.0, object, 1.0, SpriteLight::FULL)),
	];
	frame(atlas, draws, vision_shadow)
}

#[test]
fn a_floor_in_the_polygon_loses_its_share_of_the_colour_and_one_outside_keeps_it() {
	let Ok(context) = open_context() else {
		eprintln!("skipped: no GPU");
		return;
	};
	let renderer = TileRenderer::new(&context);
	let picture = renderer.render_world_pass(&lit_scene(Some(polygon()))).expect("renders");
	assert!(
		within_one_level(pixel(&picture, 1, 1), darkened(FLOOR_COLOUR)),
		"the floor inside the polygon is darkened: {:?}",
		pixel(&picture, 1, 1)
	);
	assert_eq!(pixel(&picture, 14, 1), [200, 100, 50], "the floor outside it is as it was drawn");
	let without = renderer.render_world_pass(&lit_scene(None)).expect("renders");
	assert_eq!(pixel(&without, 1, 1), [200, 100, 50], "with no polygon nothing is darkened");
}

#[test]
fn an_object_over_a_floor_in_the_polygon_is_not_darkened() {
	let Ok(context) = open_context() else {
		eprintln!("skipped: no GPU");
		return;
	};
	let renderer = TileRenderer::new(&context);
	let picture = renderer.render_world_pass(&lit_scene(Some(polygon()))).expect("renders");
	assert_eq!(pixel(&picture, 5, 5), [0, 0, 255], "the object keeps its colour inside the shadow");
	assert!(within_one_level(pixel(&picture, 1, 5), darkened(FLOOR_COLOUR)));
}

#[test]
fn the_polygon_laid_over_the_part_of_a_canvas_gives_the_picture_the_whole_frame_gives() {
	let Ok(context) = open_context() else {
		eprintln!("skipped: no GPU");
		return;
	};
	let renderer = TileRenderer::new(&context);
	let whole = renderer.render(&lit_scene(Some(polygon()))).expect("renders");

	let (canvas, depth) = make_canvas_textures(&context.device, (SIZE, SIZE));
	renderer
		.paint(
			&lit_scene(None),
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
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("shown part"),
		size: wgpu::Extent3d {
			width: SIZE,
			height: SIZE,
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
		depth: depth.clone(),
		origin: (0, 0),
		picture: (SIZE, SIZE),
		window: (SIZE, SIZE),
		phase: (0, 0),
		rules: RenderRules::FAITHFUL,
		target: target.clone(),
		polygon: Some(polygon()),
		marker: Vec::new(),
		bodies: Vec::new(),
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	let shown = context.read_texture_rgba(&target, (SIZE, SIZE)).expect("the part is read back");
	assert_eq!(shown.rgba, whole.rgba, "the polygon over the part is the polygon of the frame");
	let plain = context
		.read_texture_rgba(&canvas_part(&context, &renderer, &canvas, depth), (SIZE, SIZE))
		.expect("the part is read back");
	assert_ne!(
		plain.rgba, shown.rgba,
		"the canvas holds no polygon: without it the shadow is missing"
	);
}

/// The same part shown with no polygon: what the canvas itself holds.
fn canvas_part(
	context: &GpuContext,
	renderer: &TileRenderer,
	canvas: &wgpu::Texture,
	depth: Arc<CanvasDepth>,
) -> wgpu::Texture {
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("shown part without the polygon"),
		size: wgpu::Extent3d {
			width: SIZE,
			height: SIZE,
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
		window: (SIZE, SIZE),
		phase: (0, 0),
		rules: RenderRules::FAITHFUL,
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: Vec::new(),
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	target
}
