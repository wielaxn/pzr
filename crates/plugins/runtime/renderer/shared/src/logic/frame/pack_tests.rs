//! Pictures whose sprites need more than one atlas: they are packed in runs, in drawing order, and nothing fails.

use std::sync::Arc;

use super::build::PlacedSprite;
use super::{AtlasPacker, AtlasRect, AtlasSource, DepthRules, pack_sprites};
use crate::lighting::SpriteLight;
use crate::projection::PixelRect;
use crate::rules::RenderRules;
use crate::sprites::SpriteImage;
use crate::world::DrawPass;

/// The side of the small persistent atlas of these tests: two 200 by 100 sprites fit it, three do not.
const SMALL_SIDE: u32 = 256;

fn image(
	name: &str,
	width: u32,
	height: u32,
	grey: u8,
) -> Arc<SpriteImage> {
	Arc::new(SpriteImage {
		name: name.to_owned(),
		width,
		height,
		offset: (0, 0),
		frame: (width as i32, height as i32),
		rgba: [grey, grey, grey, 255].repeat((width * height) as usize),
		depth: None,
		drawn_at_zero: Vec::new(),
	})
}

fn placed(image: &Arc<SpriteImage>) -> PlacedSprite {
	PlacedSprite {
		image: image.clone(),
		tile: (0, 0, 0),
		first_in_tile: true,
		pass: DrawPass::Ordinary,
		alpha: 1.0,
		lamp_glow: false,
		late_shifted: false,
		rect: PixelRect {
			left: 0.0,
			top: 0.0,
			width: f64::from(image.width),
			height: f64::from(image.height),
		},
		light: SpriteLight::FULL,
		tree: None,
		depth_shift_levels: 0.0,
		model_signature: 0,
	}
}

/// The grey of the sprite at `rect` in the atlas of its run, read from the persistent upload or the run's own atlas.
fn grey_at(
	packing: &super::AtlasPacking,
	draw: usize,
	rect: AtlasRect,
) -> u8 {
	let run = packing.later.iter().rev().find(|run| run.first_draw <= draw);
	match (run, &packing.delta) {
		(Some(run), _) => run.atlas.rgba[((rect.y * run.atlas.width + rect.x) * 4) as usize],
		(None, Some(delta)) => {
			let upload = delta.uploads.iter().find(|u| u.rect == rect).expect("uploaded");
			upload.rgba[0]
		}
		(None, None) => packing.atlas.rgba[((rect.y * packing.atlas.width + rect.x) * 4) as usize],
	}
}

#[test]
fn sprites_that_need_more_than_one_atlas_are_packed_in_runs_and_keep_their_pixels() {
	let images: Vec<_> = (0..7).map(|i| image(&format!("s{i}"), 200, 100, 10 + i as u8)).collect();
	let sprites: Vec<PlacedSprite> = images.iter().chain(&images[..2]).map(placed).collect();
	let ordered: Vec<&PlacedSprite> = sprites.iter().collect();
	let mut packer = AtlasPacker::new(SMALL_SIDE, SMALL_SIDE);
	let packing = pack_sprites(
		&ordered,
		&DepthRules::of(&RenderRules::FAITHFUL),
		AtlasSource::Persistent(&mut packer),
	);
	assert!(!packing.later.is_empty(), "nine draws of 200x100 do not fit one 256x256 atlas");
	let starts: Vec<usize> = packing.later.iter().map(|run| run.first_draw).collect();
	assert!(starts.windows(2).all(|w| w[0] < w[1]), "runs follow the drawing order: {starts:?}");
	for (draw, rect) in packing.rect_of_sprite.iter().enumerate() {
		let rect = rect.expect("every sprite fits an empty atlas");
		let expected = 10 + (draw % 7) as u8;
		assert_eq!(grey_at(&packing, draw, rect), expected, "draw {draw}");
	}
}

#[test]
fn a_picture_of_a_frame_with_an_atlas_of_its_own_does_not_fail_when_its_sprites_do_not_fit() {
	// 17 sprites of 4000 by 1000 need 17 rows of 1002; one 4096 by 8192 atlas holds 8.
	let images: Vec<_> = (0..17).map(|i| image(&format!("big{i}"), 4000, 1000, i as u8)).collect();
	let sprites: Vec<PlacedSprite> = images.iter().map(placed).collect();
	let ordered: Vec<&PlacedSprite> = sprites.iter().collect();
	let packing =
		pack_sprites(&ordered, &DepthRules::of(&RenderRules::FAITHFUL), AtlasSource::PerFrame);
	assert!(packing.rect_of_sprite.iter().all(|r| r.is_some()));
	assert_eq!(packing.later.len(), 2, "8 sprites in each of three atlases, one short");
	assert_eq!(packing.later[0].first_draw, 8);
}

#[test]
fn a_sprite_larger_than_any_atlas_is_left_out_and_the_rest_is_drawn() {
	let wide = image("wide", 300, 20, 1);
	let small = image("small", 20, 20, 2);
	let sprites = [placed(&small), placed(&wide), placed(&small)];
	let ordered: Vec<&PlacedSprite> = sprites.iter().collect();
	let mut packer = AtlasPacker::new(SMALL_SIDE, SMALL_SIDE);
	let packing = pack_sprites(
		&ordered,
		&DepthRules::of(&RenderRules::FAITHFUL),
		AtlasSource::Persistent(&mut packer),
	);
	let drawn: Vec<bool> = packing.rect_of_sprite.iter().map(Option::is_some).collect();
	assert_eq!(drawn, [true, false, true]);
	assert!(!packer.note_skipped("wide"), "it was reported once already");
}

#[test]
fn a_picture_that_fits_one_atlas_is_packed_as_before() {
	let images: Vec<_> = (0..3).map(|i| image(&format!("t{i}"), 50, 40, i as u8)).collect();
	let sprites: Vec<PlacedSprite> = images.iter().map(placed).collect();
	let ordered: Vec<&PlacedSprite> = sprites.iter().collect();
	let packing =
		pack_sprites(&ordered, &DepthRules::of(&RenderRules::FAITHFUL), AtlasSource::PerFrame);
	assert!(packing.later.is_empty());
	assert_eq!(packing.atlas.width, 4096);
	assert!(packing.rect_of_sprite.iter().all(|r| r.is_some()));
}
