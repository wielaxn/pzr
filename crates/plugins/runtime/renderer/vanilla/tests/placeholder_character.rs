//! The placeholder character against walls, fences and trees on a GPU: which of the two a pixel shows follows the stock body's depth
//! rule (spec models-scene.md MS6 with the offset 0 the stock frames of a real wall and furniture show). Skipped, with a note,
//! when the machine has no Vulkan adapter.

use std::sync::{Arc, Mutex};

use pz_render_shared::character::{PlaceholderPictures, placeholder_sprite};
use pz_render_shared::frame::{
	AtlasSource, DepthReferences, DepthRules, Frame, PlacedSprite, make_draws, pack_sprites,
	pass_order_of,
};
use pz_render_shared::lighting::SpriteLight;
use pz_render_shared::output::Picture;
use pz_render_shared::projection::{Camera, FollowedPosition, PixelRect};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::Facing;
use pz_render_shared::sprites::SpriteImage;
use pz_render_shared::world::DrawPass;
use pz_render_vanilla::{AdapterPreference, GpuContext, TileRenderer};

const FEET: (f64, f64) = (10.5, 20.5);
const WINDOW: (u32, u32) = (200, 300);
const RED: [u8; 4] = [255, 0, 0, 255];
const LEVELS_PER_KEY: f64 = 64.0;
/// The column of the body's axis: below the head, where no facing mark is.
const AXIS_COLUMN_OFFSET: u32 = 0;
const TREE_PICTURE: &str = "e_americanholly_1_2";

static OPENING: Mutex<()> = Mutex::new(());

fn render(frame: &Frame) -> Option<Picture> {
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
	Some(TileRenderer::new(&context).render_world_pass(frame).expect("the frame renders"))
}

fn camera() -> Camera {
	Camera::following(
		FollowedPosition {
			x: FEET.0,
			y: FEET.1,
			level: 0.0,
		},
		1.0,
		WINDOW.0,
		WINDOW.1,
	)
	.world_picture()
}

/// A red piece standing where the capsule is, whose every pixel has the key `feet_key + rel` (a wall piece, or the part of a fence), as
/// high as `rows_high` rows above the feet row.
fn piece(
	name: &str,
	rel: f64,
	rows_high: u32,
	pass: DrawPass,
) -> PlacedSprite {
	let capsule = capsule(Facing::South);
	let feet_key = FEET.0 + FEET.1;
	let key = feet_key + rel;
	let tile_key = key.floor() as i32;
	let tile = (tile_key - 1, 1, 0);
	let levels = ((key - f64::from(tile_key)) * LEVELS_PER_KEY).round() as u32;
	let (width, height) = (60_u32, rows_high);
	let image = Arc::new(SpriteImage {
		name: name.to_owned(),
		width,
		height,
		offset: (0, 0),
		frame: (width as i32, height as i32),
		rgba: RED.repeat((width * height) as usize),
		depth: Some(vec![(255 - levels) as u8; (width * height) as usize]),
	});
	let feet_row = capsule.rect.top + 113.0;
	PlacedSprite {
		image,
		tile,
		first_in_tile: true,
		pass,
		alpha: 1.0,
		lamp_glow: false,
		late_shifted: false,
		rect: PixelRect {
			left: capsule.rect.left - 9.0,
			top: feet_row - f64::from(rows_high),
			width: f64::from(width),
			height: f64::from(height),
		},
		light: SpriteLight::FULL,
		tree: None,
		depth_shift_levels: 0.0,
		model_signature: 0,
	}
}

fn capsule(facing: Facing) -> PlacedSprite {
	placeholder_sprite((FEET.0, FEET.1, 0), 0.0, facing, &camera(), &PlaceholderPictures::new())
}

fn frame_of(sprites: Vec<PlacedSprite>) -> Frame {
	let order = pass_order_of(&sprites);
	let ordered: Vec<&PlacedSprite> = order.iter().map(|&at| &sprites[at]).collect();
	let rules = RenderRules::FAITHFUL;
	let depth_rules = DepthRules::of(&rules);
	let packing = pack_sprites(&ordered, &depth_rules, AtlasSource::PerFrame);
	let smallest_key = ordered.iter().map(|s| s.tile.0 + s.tile.1 + 2 * s.tile.2).min().unwrap();
	let references = DepthReferences {
		smallest_key,
		northmost_row: 0,
	};
	make_draws(&ordered, packing, &camera(), WINDOW, &depth_rules, references)
}

/// Whether the pixel `rows` above the feet row, on the body's axis, shows the capsule (not the red piece).
fn capsule_shows(
	picture: &Picture,
	rows: u32,
) -> bool {
	let capsule = capsule(Facing::South);
	let column = capsule.rect.left as u32 + 21 + AXIS_COLUMN_OFFSET;
	let row = capsule.rect.top as u32 + 113 - rows;
	let at = ((row * picture.width + column) * 4) as usize;
	let pixel = [picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]];
	pixel != [RED[0], RED[1], RED[2]]
}

/// A piece in the ordinary pass tall enough to cover the whole body: the winner per body row for a key offset `rel` from the feet's `x + y`.
fn winners(
	rel: f64,
	rows: &[u32],
	pass: DrawPass,
	name: &str,
) -> Option<Vec<bool>> {
	let sprites = vec![piece(name, rel, 130, pass), capsule(Facing::South)];
	let picture = render(&frame_of(sprites))?;
	Some(rows.iter().map(|&r| capsule_shows(&picture, r)).collect())
}

const ROWS: [u32; 5] = [8, 30, 60, 90, 110];

/// The depth rule (models-scene.md MS6, with the offset 0 that the stock frames of a real house wall and of the grill and chairs show, runs
/// `charwall-1` and `charobj-1`): a body pixel `u` rows above the feet has the key `x + y + 0.069 + 2 u / 192`; a piece wins where its key is larger.
#[test]
fn a_wall_behind_the_feet_never_covers_the_body_and_one_in_front_always_does() {
	for rel in [-2.8, -1.4, -0.5, -0.1] {
		let Some(behind) = winners(rel, &ROWS, DrawPass::Ordinary, "wall_piece") else {
			return;
		};
		assert_eq!(behind, [true; 5], "rel {rel}");
	}
	for rel in [1.4, 2.0] {
		let ahead = winners(rel, &ROWS, DrawPass::Ordinary, "wall_piece").unwrap();
		assert_eq!(ahead, [false; 5], "rel {rel}");
	}
}

/// Beside the feet plane the crossing is where the rows' own depth puts it.
#[test]
fn the_crossing_is_where_the_rows_depth_puts_it() {
	let Some(at) = winners(0.8, &ROWS, DrawPass::Ordinary, "wall_piece") else {
		return;
	};
	assert_eq!(at, [false, false, false, true, true]);
}

/// The lowest rows are never behind the floor they stand on, so the feet show on any ground (here a piece lies as far in front as the
/// floor's own plane at the feet row).
#[test]
fn the_feet_show_over_a_piece_that_is_no_nearer_than_the_floor_they_stand_on() {
	let Some(feet) = winners(-0.3, &[5, 8], DrawPass::Ordinary, "floor_piece") else {
		return;
	};
	assert_eq!(feet, [true, true], "{feet:?}");
}

/// A fence is a low piece: only the rows up to its height are covered, the rest of the body shows above it.
#[test]
fn a_fence_in_front_covers_the_legs_and_leaves_the_head() {
	let sprites = vec![piece("fence_piece", 0.8, 40, DrawPass::Ordinary), capsule(Facing::South)];
	let Some(picture) = render(&frame_of(sprites)) else {
		return;
	};
	assert!(!capsule_shows(&picture, 20), "the legs are behind the fence");
	assert!(capsule_shows(&picture, 90), "the head is above it");
}

/// A tree has one depth for its whole picture, its square's key plus 3 (draw-order.md O4c), and is drawn after the ordinary sprites, tested
/// against what they left: it covers the body when `key + 3` is at least the body's key.
#[test]
fn a_tree_covers_the_body_by_its_square_key_plus_three() {
	// The tree's key: tile key is the feet's x + y plus `rel`; its pixels sit at that key plus 3.
	let behind_the_body = winners(-4.5, &ROWS, DrawPass::Late, TREE_PICTURE);
	let Some(behind_the_body) = behind_the_body else {
		return;
	};
	assert_eq!(
		behind_the_body, [true; 5],
		"a tree whose key + 3 is 1.5 behind the feet is behind the body"
	);
	let in_front = winners(-0.5, &ROWS, DrawPass::Late, TREE_PICTURE).unwrap();
	assert_eq!(
		in_front, [false; 5],
		"a tree whose key + 3 is 2 in front of the feet covers the body"
	);
}
