//! A picture whose sprites are in several atlases (read run by run in the one world pass) equals the same picture with all sprites in one
//! atlas, on a GPU, for the depth rule, the same-tile rule and the late pass. Skipped, with a note, when the machine has no Vulkan adapter.

use std::sync::Mutex;

use pz_render_shared::frame::{
	Atlas, AtlasEntry, AtlasRect, Frame, LaterAtlas, SpriteQuad, TileDraw,
};
use pz_render_shared::lighting::SpriteLight;
use pz_render_shared::output::Picture;
use pz_render_shared::projection::PixelRect;
use pz_render_shared::rules::RenderRules;
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const SIZE: u32 = 16;
const SPRITE: u32 = 8;
const COLOURS: [[u8; 4]; 3] = [[255, 0, 0, 255], [0, 0, 255, 255], [0, 255, 0, 255]];
const FAR_END: u8 = 255;

/// One sprite to draw: which colour, where, its tile and its tile's depth key.
struct Spec {
	colour: usize,
	left: f64,
	tile_id: u8,
	tile_key: f32,
	first_in_tile: bool,
	late: bool,
}

fn spec(
	colour: usize,
	left: f64,
	tile_id: u8,
	tile_key: f32,
) -> Spec {
	Spec {
		colour,
		left,
		tile_id,
		tile_key,
		first_in_tile: true,
		late: false,
	}
}

fn pixels(colour: [u8; 4]) -> Vec<u8> {
	colour.iter().copied().cycle().take((SPRITE * SPRITE * 4) as usize).collect()
}

/// An atlas holding the sprites of the given colours, and where each is.
fn atlas_of(colours: &[usize]) -> (Atlas, Vec<AtlasRect>) {
	let images: Vec<Vec<u8>> = colours.iter().map(|&c| pixels(COLOURS[c])).collect();
	let depth = vec![FAR_END; (SPRITE * SPRITE) as usize];
	let entries: Vec<AtlasEntry<'_>> = images
		.iter()
		.map(|rgba| AtlasEntry {
			width: SPRITE,
			height: SPRITE,
			rgba,
			depth: Some(&depth),
		})
		.collect();
	Atlas::pack(&entries).expect("a few small sprites fit")
}

fn draw(
	spec: &Spec,
	atlas: AtlasRect,
) -> TileDraw {
	TileDraw {
		tile_id: spec.tile_id,
		first_in_tile: spec.first_in_tile,
		level: 0,
		late_pass: spec.late,
		drawn_one_by_one: false,
		lamp_glow: false,
		ground_cover_writes_no_depth: false,
		quad: SpriteQuad {
			rect: PixelRect {
				left: spec.left,
				top: 4.0,
				width: f64::from(SPRITE),
				height: f64::from(SPRITE),
			},
			atlas,
			frame_rows: (0.0, SPRITE as f32),
			tile_key: spec.tile_key,
			tie_bias_levels: 0.0,
			faint_tie_bias_levels: 0.0,
			single_depth: false,
			flat: false,
			light: SpriteLight::FULL,
			alpha: 1.0,
			shift_down_pixels: 0.0,
			bilinear: false,
			tree: None,
		},
	}
}

fn frame(
	atlas: Atlas,
	later_atlases: Vec<LaterAtlas>,
	draws: Vec<TileDraw>,
) -> Frame {
	Frame {
		width: SIZE,
		height: SIZE,
		window: (SIZE, SIZE),
		atlas,
		atlas_delta: None,
		later_atlases,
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

/// All sprites in one atlas.
fn one_atlas(specs: &[Spec]) -> Frame {
	let colours: Vec<usize> = specs.iter().map(|s| s.colour).collect();
	let (atlas, rects) = atlas_of(&colours);
	let draws = specs.iter().zip(&rects).map(|(s, &rect)| draw(s, rect)).collect();
	frame(atlas, Vec::new(), draws)
}

/// Every sprite in an atlas of its own: the first draw reads the frame's atlas, each later one a later atlas.
fn atlas_each(specs: &[Spec]) -> Frame {
	let mut first = None;
	let mut later = Vec::new();
	let mut draws = Vec::new();
	for (index, s) in specs.iter().enumerate() {
		let (atlas, rects) = atlas_of(&[s.colour]);
		draws.push(draw(s, rects[0]));
		if index == 0 {
			first = Some(atlas);
		} else {
			later.push(LaterAtlas {
				first_draw: index,
				atlas,
			});
		}
	}
	frame(first.expect("a sprite"), later, draws)
}

static OPENING: Mutex<()> = Mutex::new(());

/// Both pictures of the same sprites, or `None` (with a note) when there is no GPU.
fn pictures(specs: &[Spec]) -> Option<(Picture, Picture)> {
	let context = {
		let _one_at_a_time = OPENING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
		match GpuContext::open(AdapterPreference::Automatic) {
			Ok(context) => context,
			Err(e) => {
				eprintln!("skipped: {e}");
				return None;
			}
		}
	};
	let renderer = TileRenderer::new(&context);
	let single = renderer.render_world_pass(&one_atlas(specs)).expect("the frame renders");
	let split = renderer.render_world_pass(&atlas_each(specs)).expect("the split frame renders");
	Some((single, split))
}

fn pixel(
	picture: &Picture,
	x: u32,
	y: u32,
) -> [u8; 3] {
	let at = ((y * picture.width + x) * 4) as usize;
	[picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

const OVERLAP: (u32, u32) = (8, 8);

#[test]
fn the_nearer_tile_wins_across_atlases_whatever_is_drawn_last() {
	for blue_first in [false, true] {
		let (red, blue) = (spec(0, 2.0, 1, 0.0), spec(1, 8.0, 2, 1.0));
		let specs = if blue_first {
			vec![blue, red]
		} else {
			vec![red, blue]
		};
		let Some((single, split)) = pictures(&specs) else {
			return;
		};
		assert_eq!(single.rgba, split.rgba, "blue first: {blue_first}");
		assert_eq!(pixel(&split, OVERLAP.0, OVERLAP.1), [0, 0, 255]);
	}
}

#[test]
fn a_sprite_of_the_same_tile_paints_over_the_earlier_one_in_another_atlas() {
	let red = spec(0, 2.0, 1, 5.0);
	let blue = Spec {
		first_in_tile: false,
		..spec(1, 8.0, 1, 5.0)
	};
	let Some((single, split)) = pictures(&[red, blue]) else {
		return;
	};
	assert_eq!(single.rgba, split.rgba);
	assert_eq!(pixel(&split, OVERLAP.0, OVERLAP.1), [0, 0, 255]);
}

#[test]
fn the_late_pass_reads_the_depth_the_earlier_atlases_wrote() {
	let specs = vec![
		spec(0, 2.0, 1, 1.0),
		Spec {
			late: true,
			..spec(1, 8.0, 2, 0.0)
		},
		spec(2, 5.0, 3, 2.0),
	];
	let Some((single, split)) = pictures(&specs) else {
		return;
	};
	assert_eq!(single.rgba, split.rgba);
}

#[test]
fn many_sprites_in_many_atlases_make_the_picture_of_one_atlas() {
	let specs: Vec<Spec> = (0..12)
		.map(|i| Spec {
			first_in_tile: i % 3 != 2,
			late: i % 5 == 4,
			..spec(i % 3, f64::from((i * 3) as u32 % 9), (1 + i / 2) as u8, (i % 4) as f32)
		})
		.collect();
	let Some((single, split)) = pictures(&specs) else {
		return;
	};
	assert_eq!(single.rgba, split.rgba);
}
