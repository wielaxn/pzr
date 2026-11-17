//! The dissolving fade of a tree (Q297) on a GPU, with an invented sprite: the set of whole pixels grows as the value rises, the end values are
//! the settled looks, and the pattern is the same from one frame to the next. Skipped, with a note, when the machine has no Vulkan adapter.

use std::sync::Mutex;

use pz_render_shared::frame::{Atlas, AtlasEntry, AtlasRect, Frame, SpriteQuad, TileDraw};
use pz_render_shared::lighting::SpriteLight;
use pz_render_shared::projection::PixelRect;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::world::trees::fade::{Piece, TreeLook};
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const SIDE: u32 = 64;
const FADED: u8 = 13; // 0.05 of 255, rounded
static OPENING: Mutex<()> = Mutex::new(());

fn sprite_atlas() -> (Atlas, AtlasRect) {
	let rgba: Vec<u8> =
		[255u8, 255, 255, 255].iter().copied().cycle().take((SIDE * SIDE * 4) as usize).collect();
	let depth = vec![128u8; (SIDE * SIDE) as usize];
	let entry = AtlasEntry {
		width: SIDE,
		height: SIDE,
		rgba: &rgba,
		depth: Some(&depth),
	};
	let (atlas, rects) = Atlas::pack(&[entry]).expect("one small sprite fits");
	(atlas, rects[0])
}

/// A tree of a new object (crown value `crown`, the dissolve on or off) over a black picture.
fn picture_of(
	crown: f32,
	dissolve: bool,
) -> Option<Vec<u8>> {
	let (atlas, rect) = sprite_atlas();
	let quad = SpriteQuad {
		rect: PixelRect {
			left: 0.0,
			top: 0.0,
			width: f64::from(SIDE),
			height: f64::from(SIDE),
		},
		atlas: rect,
		frame_rows: (0.0, SIDE as f32),
		tile_key: 0.0,
		tie_bias_levels: 0.0,
		faint_tie_bias_levels: 0.0,
		single_depth: false,
		flat: false,
		light: SpriteLight::FULL,
		alpha: 1.0,
		shift_down_pixels: 0.0,
		bilinear: false,
		tree: Some(TreeLook {
			fade: 1.0,
			crown,
			zone: false,
			outline: false,
			piece: Piece::Whole,
			zone_centre: (0.0, 0.0),
			dissolve,
		}),
	};
	let frame = Frame {
		width: SIDE,
		height: SIDE,
		window: (SIDE, SIDE),
		atlas,
		atlas_delta: None,
		later_atlases: Vec::new(),
		rules: RenderRules::FAITHFUL,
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
	};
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
	let picture = TileRenderer::new(&context).render_world_pass(&frame).expect("the frame renders");
	Some(picture.rgba.chunks(4).map(|pixel| pixel[0]).collect())
}

fn whole_pixels(red: &[u8]) -> Vec<bool> {
	red.iter().map(|&value| value == 255).collect()
}

#[test]
fn a_dissolving_tree_gains_whole_pixels_as_its_value_rises_and_loses_none() {
	let mut previous: Option<Vec<bool>> = None;
	let mut counts = Vec::new();
	for step in 0..=10 {
		let crown = 0.05 + 0.095 * step as f32;
		let Some(red) = picture_of(crown.min(1.0), true) else {
			return;
		};
		let whole = whole_pixels(&red);
		if let Some(before) = &previous {
			assert!(
				before.iter().zip(&whole).all(|(was, is)| !was || *is),
				"a pixel that was whole went back at {crown}"
			);
		}
		counts.push(whole.iter().filter(|w| **w).count());
		previous = Some(whole);
	}
	assert!(counts.windows(2).all(|pair| pair[0] <= pair[1]), "{counts:?}");
	assert!(counts[0] == 0, "no pixel is whole at the floor");
	assert_eq!(*counts.last().unwrap(), (SIDE * SIDE) as usize, "every pixel is whole at 1");
}

#[test]
fn the_dissolve_mixes_whole_pixels_and_floor_pixels_in_the_ratio_of_the_value() {
	let Some(red) = picture_of(0.5, true) else {
		return;
	};
	let whole = whole_pixels(&red).iter().filter(|w| **w).count() as f32 / (SIDE * SIDE) as f32;
	let floor =
		red.iter().filter(|&&value| value <= FADED + 1).count() as f32 / (SIDE * SIDE) as f32;
	assert!((whole - 0.4737).abs() < 0.08, "{whole}");
	assert!((whole + floor - 1.0).abs() < 1e-6, "every pixel is whole or at the floor");
}

#[test]
fn without_the_dissolve_the_whole_picture_is_one_alpha() {
	let Some(red) = picture_of(0.5, false) else {
		return;
	};
	let first = red[0];
	assert!(red.iter().all(|&value| value == first), "one value everywhere");
	assert!((i32::from(first) - 128).abs() <= 2, "{first}");
}
