//! A body the window draws over the part of a held canvas (the canvas leaves it out while the camera moves) is hidden by the sprites of the canvas that
//! are nearer, as a body drawn in the canvas is (`spec/render/char-fence-depth.md` FD1 to FD4): the pixels the body shows are the same in both.
//! Invented pieces and a flat strip for a body; skipped, with a note, when the machine has no Vulkan adapter.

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
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::view::{CANVAS_FORMAT, PixelRegion, WorldPainter, make_canvas_textures};
use pz_render_shared::world::DrawPass;
use pz_render_vanilla::TileRenderer;

const BLUE: [u8; 4] = [0, 0, 255, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];
/// The body faces the viewer: its strip is seen full width.
const FACING_THE_VIEWER: f32 = std::f32::consts::FRAC_PI_4;
/// Keys in front of the feet: a piece this much nearer than the feet hides the body, one this much farther does not.
const IN_FRONT: f64 = 2.0;
const BEHIND: f64 = -2.0;
/// The piece covers the strip's middle and reaches beyond its sides.
const PIECE: (f64, f64, u32, u32) = (80.0, 150.0, 80, 60);

fn the_body() -> PosedBody {
	let model = strip(BLUE);
	posed(&model, SkinPalette::identity(2), placement(FACING_THE_VIEWER))
}

/// The least amount by which the strip's blue exceeds the other channels of a pixel that shows the strip: the pieces and the background are grey and
/// white, and the final pass softens the strip's edge by a pixel, which leaves a pixel less blue than this.
const BLUE_OVER_THE_REST: i32 = 100;

/// The pixels that show the strip.
fn blue_pixels(picture: &Picture) -> BTreeSet<(u32, u32)> {
	(0..picture.height)
		.flat_map(|row| (0..picture.width).map(move |column| (column, row)))
		.filter(|&(column, row)| {
			let [red, green, blue] = pixel(picture, column, row).map(i32::from);
			blue - red.max(green) >= BLUE_OVER_THE_REST
		})
		.collect()
}

/// The pixels the body shows when it is drawn in the world pass, among the sprites.
fn shown_in_the_picture(
	renderer: &TileRenderer,
	sprites: &[pz_render_shared::frame::PlacedSprite],
) -> BTreeSet<(u32, u32)> {
	blue_pixels(&draw(renderer, sprites, &[the_body()]))
}

/// The window's picture of the canvas of `sprites` (which holds no body) with `bodies` laid over it.
fn over_the_canvas(
	renderer: &TileRenderer,
	context: &pz_render_vanilla::GpuContext,
	sprites: &[pz_render_shared::frame::PlacedSprite],
	bodies: Vec<PosedBody>,
) -> Picture {
	over_the_canvas_drawn(renderer, context, sprites, bodies, None)
}

/// Like [`over_the_canvas`], the canvas made as a copy of a whole one with `region` of it drawn again when a region is given.
fn over_the_canvas_drawn(
	renderer: &TileRenderer,
	context: &pz_render_vanilla::GpuContext,
	sprites: &[pz_render_shared::frame::PlacedSprite],
	bodies: Vec<PosedBody>,
	region: Option<PixelRegion>,
) -> Picture {
	let (frame, smallest_key) = frame_of(sprites);
	let (mut colour, mut depth) =
		make_canvas_textures(&context.device, (frame.width, frame.height));
	renderer
		.paint(
			&frame,
			CanvasTextures {
				colour: &colour,
				depth: &depth,
			},
		)
		.expect("the canvas is painted");
	if let Some(region) = region {
		let (again_colour, again_depth) =
			make_canvas_textures(&context.device, (frame.width, frame.height));
		renderer
			.repaint(
				&frame,
				CanvasTextures {
					colour: &colour,
					depth: &depth,
				},
				CanvasTextures {
					colour: &again_colour,
					depth: &again_depth,
				},
				region,
			)
			.expect("the region is painted again");
		(colour, depth) = (again_colour, again_depth);
	}
	let target = context.device.create_texture(&wgpu::TextureDescriptor {
		label: Some("window picture"),
		size: wgpu::Extent3d {
			width: WINDOW.0,
			height: WINDOW.1,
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
		picture: WINDOW,
		window: WINDOW,
		phase: (0, 0),
		rules: RenderRules::FAITHFUL,
		target: target.clone(),
		polygon: None,
		marker: Vec::new(),
		bodies,
		weather: None,
		season_tint: 0.0,
		outlines: Default::default(),
		zoom: 1.0,
	});
	context.read_texture_rgba(&target, WINDOW).expect("the picture is read back")
}

fn shown_over_the_canvas(
	renderer: &TileRenderer,
	context: &pz_render_vanilla::GpuContext,
	sprites: &[pz_render_shared::frame::PlacedSprite],
) -> BTreeSet<(u32, u32)> {
	blue_pixels(&over_the_canvas(renderer, context, sprites, vec![the_body()]))
}

/// How many pixels the two ways may differ by: the final pass softens the edge of the strip, which moves the blue threshold across a pixel of it.
const EDGE_PIXELS_TOLERATED: usize = 4;

/// Fails with the sizes of the two sets and of what only one of them holds, not with the sets.
fn assert_same(
	shown: &BTreeSet<(u32, u32)>,
	wanted: &BTreeSet<(u32, u32)>,
) {
	let (extra, missing) = (shown.difference(wanted).count(), wanted.difference(shown).count());
	assert!(
		extra + missing <= EDGE_PIXELS_TOLERATED,
		"{} pixels shown, {} wanted: {extra} too many, {missing} missing",
		shown.len(),
		wanted.len()
	);
}

/// The pixels a body shows, from the picture and from over the canvas.
type ShownBothWays = (BTreeSet<(u32, u32)>, BTreeSet<(u32, u32)>);

fn both_ways(sprites: &[pz_render_shared::frame::PlacedSprite]) -> Option<ShownBothWays> {
	let (context, renderer) = gpu()?;
	Some((
		shown_in_the_picture(&renderer, sprites),
		shown_over_the_canvas(&renderer, &context, sprites),
	))
}

fn piece(
	rel: f64,
	pass: DrawPass,
) -> pz_render_shared::frame::PlacedSprite {
	common::body_world::piece(WHITE, rel, PIECE, pass)
}

#[test]
fn a_body_over_a_canvas_shows_whole_where_nothing_stands_in_front_of_it() {
	let Some((in_picture, over_canvas)) = both_ways(&[background()]) else {
		return;
	};
	assert!(in_picture.len() > 1000, "the strip is drawn: {}", in_picture.len());
	assert_same(&over_canvas, &in_picture);
}

#[test]
fn an_ordinary_sprite_in_front_of_the_body_hides_it_over_a_canvas_as_in_the_picture() {
	let Some((in_picture, over_canvas)) =
		both_ways(&[background(), piece(IN_FRONT, DrawPass::Ordinary)])
	else {
		return;
	};
	let whole = both_ways(&[background()]).expect("the same machine").0;
	assert!(in_picture.len() < whole.len(), "the piece hides part of the strip");
	assert_same(&over_canvas, &in_picture);
}

#[test]
fn a_late_sprite_in_front_of_the_body_hides_it_over_a_canvas_as_in_the_picture() {
	let Some((in_picture, over_canvas)) =
		both_ways(&[background(), piece(IN_FRONT, DrawPass::Late)])
	else {
		return;
	};
	let whole = both_ways(&[background()]).expect("the same machine").0;
	assert!(in_picture.len() < whole.len(), "the piece hides part of the strip");
	assert_same(&over_canvas, &in_picture);
}

#[test]
fn a_sprite_behind_the_body_does_not_hide_it_over_a_canvas() {
	for pass in [DrawPass::Ordinary, DrawPass::Late] {
		let Some((in_picture, over_canvas)) = both_ways(&[background(), piece(BEHIND, pass)])
		else {
			return;
		};
		let whole = both_ways(&[background()]).expect("the same machine").0;
		assert_same(&in_picture, &whole);
		assert_same(&over_canvas, &in_picture);
	}
}

/// How faint the late piece is: a shop rack near the player is drawn at about this alpha (cutaway C14).
const FAINT_ALPHA: f32 = 0.66;
/// How far the share of the body that shows through the faint piece may be from the share the piece's alpha leaves (1 minus the alpha): the final
/// pass bends the colours a little, and the edge of the strip is soft.
const SHARE_TOLERATED: f32 = 0.06;

fn faint_late_piece_in_front() -> pz_render_shared::frame::PlacedSprite {
	let mut sprite = piece(IN_FRONT, DrawPass::Late);
	sprite.alpha = FAINT_ALPHA;
	sprite
}

fn blueness(
	picture: &Picture,
	column: u32,
	row: u32,
) -> i32 {
	let [red, green, blue] = pixel(picture, column, row).map(i32::from);
	blue - red.max(green)
}

/// The share of the body's blue that shows through the piece, over the pixels where the plain picture (the body, no piece) shows the strip and the
/// piece lies: the blueness with the piece over the blueness without it, from the pictures of the same way of drawing.
fn share_shown(
	with_piece: &Picture,
	plain: &Picture,
) -> f32 {
	let (mut shown, mut whole) = (0, 0);
	let (left, top) = (PIECE.0 as u32, PIECE.1 as u32);
	for row in top..top + PIECE.3 {
		for column in left..left + PIECE.2 {
			if blueness(plain, column, row) >= BLUE_OVER_THE_REST {
				shown += blueness(with_piece, column, row);
				whole += blueness(plain, column, row);
			}
		}
	}
	assert!(whole > 0, "the plain picture shows the strip under the piece");
	shown as f32 / whole as f32
}

#[test]
fn a_faint_late_sprite_in_front_of_the_body_is_laid_over_it_over_a_canvas_as_in_the_picture() {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let sprites = [background(), faint_late_piece_in_front()];
	let in_picture = share_shown(
		&draw(&renderer, &sprites, &[the_body()]),
		&draw(&renderer, &[background()], &[the_body()]),
	);
	let over_canvas = share_shown(
		&over_the_canvas(&renderer, &context, &sprites, vec![the_body()]),
		&over_the_canvas(&renderer, &context, &[background()], vec![the_body()]),
	);
	let wanted = 1.0 - FAINT_ALPHA;
	assert!(
		(in_picture - wanted).abs() <= SHARE_TOLERATED,
		"in the picture {in_picture} of the body shows, {wanted} wanted"
	);
	assert!(
		(over_canvas - wanted).abs() <= SHARE_TOLERATED,
		"over the canvas {over_canvas} of the body shows, {wanted} wanted"
	);
}

/// A region of the canvas that holds the faint piece and the strip, drawn again over a copy of the whole canvas: the late layers of that region are made again.
const REGION_AGAIN: PixelRegion = PixelRegion {
	x: 40,
	y: 100,
	width: 160,
	height: 160,
};

#[test]
fn a_faint_late_sprite_still_lies_over_the_body_when_the_canvas_part_was_drawn_again() {
	let Some((context, renderer)) = gpu() else {
		return;
	};
	let sprites = [background(), faint_late_piece_in_front()];
	let again = |sprites: &[pz_render_shared::frame::PlacedSprite]| {
		over_the_canvas_drawn(&renderer, &context, sprites, vec![the_body()], Some(REGION_AGAIN))
	};
	let share = share_shown(&again(&sprites), &again(&[background()]));
	let wanted = 1.0 - FAINT_ALPHA;
	assert!(
		(share - wanted).abs() <= SHARE_TOLERATED,
		"{share} of the body shows, {wanted} wanted"
	);
}
