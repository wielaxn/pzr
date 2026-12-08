//! The outline round a highlighted object (spec `render/object-highlight.md` OH12, OH15), on a GPU, with invented flat sprites: the silhouette outside the object is thickened by
//! whole window pixels by the zoom (the pixel profile of the stock's pictures, within 0.1 alpha), drawn in the colour the stock draws for the colour a script set (within 2 of 255
//! for the 19 colours of the stock's colour sweep), over the finished picture, and leaves the object's own pixels as they are; the character is cut out of the outline of an object
//! that lies behind it and the outline covers it for an object in front. Skipped, with a note, when the machine has no Vulkan adapter.

#![recursion_limit = "256"]

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::Arc;

use common::body_world as world;
use pz_render_shared::character_model::SkinPalette;
use pz_render_shared::ecs::resources::gpu::Show;
use pz_render_shared::frame::{Atlas, AtlasEntry, Frame, SpriteQuad, TileDraw};
use pz_render_shared::lighting::{Light, ObjectTint, SpriteLight, drawn_outline_colour};
use pz_render_shared::output::Picture;
use pz_render_shared::projection::PixelRect;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::types::canvas_depth::CanvasDepth;
use pz_render_shared::types::canvas_textures::CanvasTextures;
use pz_render_shared::view::{CANVAS_FORMAT, WorldPainter, make_canvas_textures};
use pz_render_vanilla::{GpuContext, TileRenderer};
use pz_render_shared::world::{HighlightLook, OutlineLook};

/// The object: a square of this many window pixels whose top left corner is at `LEFT` and `TOP`.
const SIDE: u32 = 10;
const LEFT: u32 = 20;
const TOP: u32 = 20;
const SPRITE_COLOUR: [u8; 3] = [60, 90, 140];
/// How far the alpha of an outline pixel may be from the stock's (the gate of the task).
const ALPHA_TOLERANCE: f32 = 0.1;
/// How far a solid pixel's colour may be from the colour the stock draws, in 255ths.
const COLOUR_TOLERANCE: i32 = 2;

fn rules() -> RenderRules {
	RenderRules {
		zoom_filter_is_the_stocks: false,
		final_pass_blends_neighbours: false,
		..RenderRules::FAITHFUL
	}
}

fn outlined(
	rgba: [f32; 4],
	behind_character: bool,
) -> SpriteLight {
	let look = HighlightLook {
		tint: None,
		outline: Some(OutlineLook {
			rgba,
			attached: false,
		}),
	};
	SpriteLight::uniform(Light::FULL).tinted(ObjectTint::of_look(&look, behind_character))
}

/// A frame holding one flat opaque sprite whose window box is `LEFT`, `TOP`, `SIDE` square at `zoom`; the picture is the window's size over the zoom.
fn frame_at(
	zoom: f32,
	window: (u32, u32),
	light: SpriteLight,
) -> Frame {
	let picture = ((window.0 as f32 / zoom).round() as u32, (window.1 as f32 / zoom).round() as u32);
	let rgba: Vec<u8> = [SPRITE_COLOUR[0], SPRITE_COLOUR[1], SPRITE_COLOUR[2], 255]
		.iter()
		.copied()
		.cycle()
		.take((SIDE * SIDE * 4) as usize)
		.collect();
	let depth = vec![255u8; (SIDE * SIDE) as usize];
	let entry = AtlasEntry {
		width: SIDE,
		height: SIDE,
		rgba: &rgba,
		depth: Some(&depth),
		drawn_at_zero: &[],
	};
	let (atlas, rects) = Atlas::pack(&[entry]).expect("one small sprite fits");
	// the sprite is SIDE picture pixels square, so SIDE * zoom window pixels: the box is given in window pixels
	let side = f64::from(SIDE) / f64::from(zoom);
	let quad = SpriteQuad {
		rect: PixelRect {
			left: f64::from(LEFT) / f64::from(zoom),
			top: f64::from(TOP) / f64::from(zoom),
			width: side,
			height: side,
		},
		atlas: rects[0],
		frame_rows: (0.0, SIDE as f32),
		tile_key: 0.0,
		tie_bias_levels: 0.0,
		faint_tie_bias_levels: 0.0,
		single_depth: false,
		flat: false,
		light,
		alpha: 1.0,
		shift_down_pixels: 0.0,
		bilinear: false,
		tree: None,
	};
	Frame {
		width: picture.0,
		height: picture.1,
		window,
		atlas,
		atlas_delta: None,
		later_atlases: Vec::new(),
		rules: rules(),
		draws: vec![TileDraw {
			tile_id: 1,
			first_in_tile: true,
			level: 0,
			late_pass: false,
			drawn_one_by_one: false,
			lamp_glow: false,
			ground_cover_writes_no_depth: false,
			quad,
		}],
		body_after_draw: None,
		smallest_key: 0,
		tree_mask: None,
		vision_shadow: None,
		square_lights: None,
		weather: None,
	}
}

/// The window's picture of the canvas the frame paints, shown at `zoom`.
fn shown(
	context: &GpuContext,
	renderer: &TileRenderer,
	frame: &Frame,
	zoom: f32,
) -> Picture {
	let (colour, depth) = make_canvas_textures(&context.device, (frame.width, frame.height));
	renderer
		.paint(
			frame,
			CanvasTextures {
				colour: &colour,
				depth: &depth,
			},
		)
		.expect("the canvas is painted");
	let window = frame.window;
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
			smallest_key: 0,
		}),
		origin: (0, 0),
		picture: (frame.width, frame.height),
		window,
		phase: (0, 0),
		rules: rules(),
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: Vec::new(),
		weather: None,
		season_tint: 0.0,
		outlines: frame.outlines(),
		zoom,
	});
	context.read_texture_rgba(&target, window).expect("the picture is read back")
}

fn at(
	picture: &Picture,
	column: u32,
	row: u32,
) -> [i32; 3] {
	let at = ((row * picture.width + column) * 4) as usize;
	[i32::from(picture.rgba[at]), i32::from(picture.rgba[at + 1]), i32::from(picture.rgba[at + 2])]
}

/// The outline colour a script set, as bytes the stock draws it in.
fn drawn_bytes(set: [f32; 4]) -> [i32; 3] {
	drawn_outline_colour(set).map(|channel| (channel * 255.0).round() as i32)
}

/// The alpha of an outline pixel over a black picture, from its brightest channel.
fn alpha_of(
	pixel: [i32; 3],
	colour: [i32; 3],
) -> f32 {
	let channel = (0..3).max_by_key(|&c| colour[c]).expect("three channels");
	pixel[channel] as f32 / colour[channel] as f32
}

/// The stock's outline at each distance from the silhouette (1 first) at the zoom, as measured: three solid pixels and a faint one up to zoom 1, two and a faint
/// one up to 2.25, and at 2.5 a faint pixel next to the object, one solid pixel and a faint one.
fn stock_profile(zoom: f32) -> [f32; 4] {
	if zoom <= 1.0 {
		[1.0, 1.0, 1.0, 0.2]
	} else if zoom <= 2.25 {
		[1.0, 1.0, 0.2, 0.0]
	} else {
		[0.21, 1.0, 0.2, 0.0]
	}
}

// ledger: render.objects.highlight.outline.001
#[test]
fn the_outline_is_as_wide_as_the_stock_draws_it_at_each_zoom_and_leaves_the_object_alone() {
	let Some((context, renderer)) = world::gpu() else {
		return;
	};
	let set = [0.98, 0.56, 0.11, 1.0];
	let colour = drawn_bytes(set);
	for zoom in [0.5f32, 1.0, 2.0, 2.5] {
		let window = (60, 60);
		let plain = shown(&context, &renderer, &frame_at(zoom, window, SpriteLight::uniform(Light::FULL)), zoom);
		let picture = shown(&context, &renderer, &frame_at(zoom, window, outlined(set, false)), zoom);
		let middle = TOP + SIDE / 2;
		for (distance, expected) in stock_profile(zoom).into_iter().enumerate() {
			let column = LEFT - 1 - distance as u32;
			let alpha = alpha_of(at(&picture, column, middle), colour);
			assert!(
				(alpha - expected).abs() <= ALPHA_TOLERANCE,
				"zoom {zoom}: {} pixels from the object the alpha is {alpha}, the stock's {expected}",
				distance + 1
			);
		}
		for row in TOP..TOP + SIDE {
			for column in LEFT..LEFT + SIDE {
				assert_eq!(
					at(&picture, column, row),
					at(&plain, column, row),
					"zoom {zoom}: the object's own pixel ({column}, {row}) is left as it was"
				);
			}
		}
		let beyond = LEFT - 1 - stock_profile(zoom).iter().filter(|alpha| **alpha > 0.0).count() as u32;
		assert_eq!(at(&picture, beyond, middle), [0, 0, 0], "zoom {zoom}: nothing beyond the outline");
	}
}

// ledger: render.objects.highlight.outline.002
#[test]
fn a_solid_outline_pixel_is_the_colour_the_stock_draws_for_the_colour_set() {
	let Some((context, renderer)) = world::gpu() else {
		return;
	};
	let sets: [[f32; 4]; 12] = [
		[0.0, 0.0, 0.0, 1.0],
		[1.0, 1.0, 1.0, 1.0],
		[0.25, 0.25, 0.25, 1.0],
		[0.5, 0.5, 0.5, 1.0],
		[0.75, 0.75, 0.75, 1.0],
		[1.0, 0.0, 0.0, 1.0],
		[0.0, 1.0, 0.0, 1.0],
		[0.0, 0.0, 1.0, 1.0],
		[1.0, 1.0, 0.0, 1.0],
		[0.98, 0.56, 0.11, 1.0],
		[0.5, 1.0, 1.0, 1.0],
		[0.5, 0.0, 0.0, 0.5],
	];
	// what the stock drew for them (the stock's colour sweep, `.local/ui/outline_report/colours.json`; the grey ramp and the two loot window colours are in the spec)
	let stock: [[i32; 3]; 12] = [
		[0, 0, 0],
		[255, 255, 255],
		[55, 55, 55],
		[132, 132, 132],
		[209, 209, 209],
		[255, 0, 0],
		[8, 255, 8],
		[0, 0, 249],
		[255, 255, 16],
		[255, 152, 33],
		[148, 255, 255],
		[117, 0, 0],
	];
	for (set, stock) in sets.into_iter().zip(stock) {
		let frame = frame_at(1.0, (60, 60), outlined(set, false));
		let picture = shown(&context, &renderer, &frame, 1.0);
		let drawn = at(&picture, LEFT - 1, TOP + SIDE / 2);
		for channel in 0..3 {
			assert!(
				(drawn[channel] - stock[channel]).abs() <= COLOUR_TOLERANCE,
				"set {set:?}: the solid pixel is {drawn:?}, the stock's {stock:?}"
			);
		}
	}
}

#[test]
fn the_outline_alpha_thins_the_edge_and_leaves_the_solid_pixels() {
	let Some((context, renderer)) = world::gpu() else {
		return;
	};
	let set = [1.0, 1.0, 1.0, 0.25];
	let picture = shown(&context, &renderer, &frame_at(1.0, (60, 60), outlined(set, false)), 1.0);
	let middle = TOP + SIDE / 2;
	assert_eq!(at(&picture, LEFT - 1, middle), [255, 255, 255], "a solid pixel keeps the colour");
	assert_eq!(at(&picture, LEFT - 3, middle), [255, 255, 255]);
	let faint = alpha_of(at(&picture, LEFT - 4, middle), [255, 255, 255]);
	assert!((faint - 0.05).abs() <= 0.03, "the faint pixel is 0.2 of the outline's alpha: {faint}");
}

#[test]
fn a_corner_of_the_silhouette_has_an_outline_too_and_a_far_pixel_none() {
	let Some((context, renderer)) = world::gpu() else {
		return;
	};
	let set = [1.0, 1.0, 1.0, 1.0];
	let picture = shown(&context, &renderer, &frame_at(1.0, (60, 60), outlined(set, false)), 1.0);
	assert_eq!(at(&picture, LEFT - 2, TOP - 2), [255, 255, 255], "diagonally off a corner");
	assert_eq!(at(&picture, LEFT - 3, TOP - 3), [0, 0, 0], "the corner is round: 4.2 pixels from the object");
	assert_eq!(at(&picture, LEFT - 6, TOP - 6), [0, 0, 0]);
	assert_eq!(at(&picture, LEFT + SIDE / 2, TOP - 6), [0, 0, 0], "above the top edge beyond the reach");
}

#[test]
fn an_object_with_no_outline_draws_none_and_a_canvas_with_none_skips_the_pass() {
	let Some((context, renderer)) = world::gpu() else {
		return;
	};
	let frame = frame_at(1.0, (60, 60), SpriteLight::uniform(Light::FULL));
	assert!(!frame.outlines().any);
	let picture = shown(&context, &renderer, &frame, 1.0);
	assert_eq!(at(&picture, LEFT - 1, TOP + SIDE / 2), [0, 0, 0]);
}

/// The window's picture of the body-world canvas with a body and an outlined box left of it.
fn body_and_outline(
	context: &GpuContext,
	renderer: &TileRenderer,
	outline_behind: bool,
	box_beside_the_strip: Option<(u32, f64)>,
) -> Picture {
	let model = world::strip([0, 0, 255, 255]);
	let mut placement = world::placement(0.0);
	placement.feet_pixel = world::FEET_PIXEL;
	let body = world::posed(&model, SkinPalette::identity(2), placement);
	let mut sprites = vec![world::background()];
	if let Some((left_of_strip, box_top)) = box_beside_the_strip {
		let mut object = world::piece(
			world::RED,
			-40.0,
			(f64::from(left_of_strip) - 20.0, box_top, 20, 60),
			pz_render_shared::world::DrawPass::Ordinary,
		);
		object.light = outlined([1.0, 1.0, 1.0, 1.0], outline_behind);
		sprites.push(object);
	}
	let (frame, smallest_key) = world::frame_of(&sprites);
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
	let window = world::WINDOW;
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
		picture: window,
		window,
		phase: (0, 0),
		rules: rules(),
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies: vec![body],
		weather: None,
		season_tint: 0.0,
		outlines: frame.outlines(),
		zoom: 1.0,
	});
	context.read_texture_rgba(&target, window).expect("the picture is read back")
}

#[test]
fn the_character_is_cut_out_of_the_outline_of_an_object_behind_it_and_covered_by_that_of_one_in_front() {
	let Some((context, renderer)) = world::gpu() else {
		return;
	};
	let alone = body_and_outline(&context, &renderer, false, None);
	let is_strip = |column: u32, row: u32| {
		let [red, green, blue] = at(&alone, column, row);
		blue - red.max(green) > 150
	};
	let strip_pixels: Vec<(u32, u32)> = (0..alone.height)
		.flat_map(|row| (0..alone.width).map(move |column| (column, row)))
		.filter(|&(column, row)| is_strip(column, row))
		.collect();
	let (top, bottom) = (
		strip_pixels.iter().map(|&(_, row)| row).min().expect("the strip is drawn"),
		strip_pixels.iter().map(|&(_, row)| row).max().expect("the strip is drawn"),
	);
	let _ = bottom;
	let row = top + 5;
	let left = strip_pixels
		.iter()
		.filter(|&&(_, at_row)| at_row == row)
		.map(|&(column, _)| column)
		.min()
		.expect("the strip is drawn in its middle row");
	let strip_colour = at(&alone, left + 1, row);
	assert!(strip_colour[2] > 200 && strip_colour[0] < 60, "the strip is blue: {strip_colour:?}");
	let in_front = body_and_outline(&context, &renderer, false, Some((left, f64::from(top) - 50.0)));
	let behind = body_and_outline(&context, &renderer, true, Some((left, f64::from(top) - 50.0)));
	assert_eq!(at(&in_front, left + 1, row), [255, 255, 255], "the outline of an object in front covers the body");
	assert_eq!(at(&behind, left + 1, row), strip_colour, "the body cuts the outline of an object behind it");
	let bare_row = Some(top - 20).filter(|&at_row| !is_strip(left + 1, at_row)).expect("the box reaches above or below the strip");
	assert_eq!(at(&behind, left + 1, bare_row), [255, 255, 255], "where the body is not the outline is there");
}
