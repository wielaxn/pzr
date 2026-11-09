//! The 3D pass on a GPU with invented bodies (a flat strip of two triangles on two bones): the skin palette moves the vertices, an identity
//! palette draws the mesh as stored, the facing turns the body, back faces are culled, and a body pixel wins or loses against a wall piece by the
//! depth rule of `spec/render/models-scene.md` MS6 (offset 0).
//! Skipped, with a note, when the machine has no Vulkan adapter.

mod common;

use std::f32::consts::FRAC_PI_4;

use common::body_world::*;
use pz_render_shared::character_model::SkinPalette;
use pz_render_shared::world::DrawPass;

const BLUE: [u8; 4] = [0, 0, 255, 255];
/// The strip is half a body unit wide; facing east a unit of mesh x is 96 pixels across (1.5 tiles, 64 pixels a tile).
const PIXELS_PER_MESH_X_FACING_EAST: f32 = 96.0;
/// A body unit of height is 117.6 pixels.
const BODY_UNIT_PIXELS: f32 = 117.57;

fn blue() -> [u8; 3] {
	[BLUE[0], BLUE[1], BLUE[2]]
}

fn strip_box(
	renderer: &pz_render_vanilla::TileRenderer,
	angle: f32,
	palette: SkinPalette,
) -> Option<(u32, u32, u32, u32)> {
	let model = strip(BLUE);
	let picture = draw(renderer, &[background()], &[posed(&model, palette, placement(angle))]);
	drawn_box(&picture, None)
}

/// Facing south-east the strip's plane is the picture's vertical: across the picture it is 96 pixels per unit of mesh x times the square root of
/// two, and up it is one body unit of 117.6 pixels.
const ACROSS_FACING_THE_VIEWER: f32 = 135.76;

#[test]
fn an_identity_palette_draws_the_mesh_as_it_is_stored_standing_on_the_feet_pixel() {
	let Some(renderer) = renderer() else {
		return;
	};
	let (left, top, right, bottom) =
		strip_box(&renderer, FRAC_PI_4, SkinPalette::identity(2)).expect("the strip is drawn");
	let half_width = 0.25 * ACROSS_FACING_THE_VIEWER;
	assert!((left as f32 - (FEET_PIXEL.0 - half_width)).abs() <= 1.5, "left {left}");
	assert!((right as f32 - (FEET_PIXEL.0 + half_width)).abs() <= 1.5, "right {right}");
	assert!((top as f32 - (FEET_PIXEL.1 - BODY_UNIT_PIXELS)).abs() <= 1.5, "top {top}");
	assert!((bottom as f32 - FEET_PIXEL.1).abs() <= 1.5, "bottom {bottom}");
}

#[test]
fn the_skin_palette_moves_the_vertices_of_its_bone() {
	let Some(renderer) = renderer() else {
		return;
	};
	let mut palette = SkinPalette::identity(2);
	// bone 1 (the upper pair of vertices) moves half a unit along mesh x, a quarter down
	palette.matrices[1][12] = 0.5;
	palette.matrices[1][13] = -0.25;
	let (left, top, right, _) =
		strip_box(&renderer, FRAC_PI_4, palette).expect("the strip is drawn");
	let shift = 0.5 * ACROSS_FACING_THE_VIEWER;
	assert!(
		(right as f32 - (FEET_PIXEL.0 + 0.25 * ACROSS_FACING_THE_VIEWER + shift)).abs() <= 2.0,
		"right {right}"
	);
	assert!(
		(left as f32 - (FEET_PIXEL.0 - 0.25 * ACROSS_FACING_THE_VIEWER)).abs() <= 1.5,
		"left {left}"
	);
	assert!((top as f32 - (FEET_PIXEL.1 - 0.75 * BODY_UNIT_PIXELS)).abs() <= 1.5, "top {top}");
}

/// The strip's width on the screen follows the facing: its plane holds the character's right-hand direction, so it is as wide as the ground
/// direction across the screen allows (east, south, west, north: 96 pixels per unit; the two diagonals facing the viewer or away: 135.8; the
/// other two diagonals look along the plane and show nothing). Only one side of a strip is a front face, so half of the facings cull it.
#[test]
fn the_facing_turns_the_body_and_back_faces_are_culled() {
	let Some(renderer) = renderer() else {
		return;
	};
	let mut widths = Vec::new();
	for eighth in 0..8 {
		let angle = eighth as f32 * FRAC_PI_4;
		let width = strip_box(&renderer, angle, SkinPalette::identity(2))
			.map_or(0, |(left, _, right, _)| right - left + 1);
		widths.push(width);
	}
	// angles in eighths of a turn from east towards south: the strip faces the viewer's side at some and its back at the opposite ones
	let across_east = (0.5 * PIXELS_PER_MESH_X_FACING_EAST) as u32;
	let across_diagonal = (0.5 * 135.76) as u32;
	for eighth in 0..8usize {
		let opposite = (eighth + 4) % 8;
		let (a, b) = (widths[eighth], widths[opposite]);
		assert!(
			a == 0 || b == 0,
			"the strip is seen from one side only: {eighth} {a}, {opposite} {b}"
		);
		let seen = a.max(b);
		let expected = match eighth % 4 {
			0 | 2 => across_east,
			1 => across_diagonal,
			_ => 0,
		};
		assert!(
			(seen as i32 - expected as i32).abs() <= 3,
			"{eighth}: width {seen}, expected {expected}; all {widths:?}"
		);
	}
}

/// The column of the body's axis and the winner there `rows` above the feet row, with a tall wall piece whose key is `rel` from the feet's `x + y`.
fn body_wins(
	renderer: &pz_render_vanilla::TileRenderer,
	rel: f64,
	rows: &[u32],
	pass: DrawPass,
) -> Vec<bool> {
	let model = strip(BLUE);
	let wall = piece(RED, rel, (90.0, f64::from(FEET_PIXEL.1) - 130.0, 60, 130), pass);
	let picture = draw(
		renderer,
		&[background(), wall],
		&[posed(&model, SkinPalette::identity(2), placement(0.0))],
	);
	rows.iter()
		.map(|&r| pixel(&picture, FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32 - r) == blue())
		.collect()
}

const ROWS: [u32; 5] = [8, 30, 60, 90, 110];

/// The depth rule (models-scene.md MS6, with the offset 0 the stock frames of a real house wall and of the grill and chairs show, runs `charwall-1`
/// and `charobj-1`): a body pixel `u` rows above the feet has the key `x + y + 0.069 + 2 u / 192` of the feet; a piece wins where its key is larger.
/// A wall two squares behind never covers the body, one a key behind does not, one a key in front always does.
#[test]
fn a_wall_behind_the_feet_never_covers_the_body_and_one_in_front_always_does() {
	let Some(renderer) = renderer() else {
		return;
	};
	for rel in [-2.8, -1.4, -0.5, -0.1] {
		assert_eq!(body_wins(&renderer, rel, &ROWS, DrawPass::Ordinary), [true; 5], "rel {rel}");
	}
	for rel in [1.4, 2.0] {
		assert_eq!(body_wins(&renderer, rel, &ROWS, DrawPass::Ordinary), [false; 5], "rel {rel}");
	}
}

/// Beside the feet plane the crossing is where the rows' own depth says: at +0.3 the rows up to 22 above the feet are behind the piece and the rows
/// above are in front of it.
#[test]
fn the_crossing_is_where_the_rows_depth_puts_it() {
	let Some(renderer) = renderer() else {
		return;
	};
	assert_eq!(
		body_wins(&renderer, 0.3, &[8, 15, 30, 60, 110], DrawPass::Ordinary),
		[false, false, true, true, true]
	);
	assert_eq!(
		body_wins(&renderer, 0.8, &[8, 30, 60, 90, 110], DrawPass::Ordinary),
		[false, false, false, true, true]
	);
}

#[test]
fn the_feet_show_over_a_piece_that_is_no_nearer_than_the_floor_they_stand_on() {
	let Some(renderer) = renderer() else {
		return;
	};
	assert_eq!(body_wins(&renderer, -0.3, &[5, 8], DrawPass::Ordinary), [true, true]);
	assert_eq!(body_wins(&renderer, 0.0, &[5, 8], DrawPass::Ordinary), [true, true]);
}

/// A tree is drawn in the late pass, tested against what the ordinary sprites left; its picture has one depth.
#[test]
fn a_late_piece_behind_the_body_stays_behind_it_and_one_in_front_covers_it() {
	let Some(renderer) = renderer() else {
		return;
	};
	assert_eq!(body_wins(&renderer, -2.5, &ROWS, DrawPass::Late), [true; 5]);
	assert_eq!(body_wins(&renderer, 1.5, &ROWS, DrawPass::Late), [false; 5]);
}

/// A sprite of the late pass that belongs to the wall's own tile (a pipe, a box, a shutter on the wall) is painted over the pixels its tile already
/// holds whatever their depth; a body that stands in front of the wall left the wall's pixels, so the late sprite must meet it by depth.
#[test]
fn a_late_sprite_of_the_wall_tile_does_not_paint_over_a_body_standing_in_front_of_the_wall() {
	let Some(renderer) = renderer() else {
		return;
	};
	let rect = (90.0, f64::from(FEET_PIXEL.1) - 130.0, 60, 130);
	let wall = piece(RED, -1.4, rect, DrawPass::Ordinary);
	let mut pipe = piece([0, 255, 0, 255], -1.4, (90.0, rect.1, 60, 130), DrawPass::Late);
	pipe.image = std::sync::Arc::new(pz_render_shared::sprites::SpriteImage {
		name: "pipe_on_the_wall".to_owned(),
		..(*pipe.image).clone()
	});
	assert_eq!(wall.tile, pipe.tile, "both belong to one tile");
	let model = strip(BLUE);
	let picture = draw(
		&renderer,
		&[background(), wall, pipe],
		&[posed(&model, SkinPalette::identity(2), placement(0.0))],
	);
	for rows in ROWS {
		assert_eq!(
			pixel(&picture, FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32 - rows),
			blue(),
			"row {rows}"
		);
	}
}

/// The body is drawn with four samples a pixel and resolved, so the slanted edge of the strip has pixels that are part body and part background
/// (the stock's silhouette has about two and a half times as many partly covered pixels as one sample gives).
#[test]
fn the_edge_of_a_slanted_body_blends_with_what_is_behind_it() {
	let Some(renderer) = renderer() else {
		return;
	};
	let model = strip(BLUE);
	let picture = draw(
		&renderer,
		&[background()],
		&[posed(&model, SkinPalette::identity(2), placement(0.0))],
	);
	let mut partial = 0;
	let mut whole = 0;
	for row in 0..picture.height {
		for column in 0..picture.width {
			let [r, g, b] = pixel(&picture, column, row);
			if [r, g, b] == blue() {
				whole += 1;
			} else if [r, g, b] != [GREY[0], GREY[1], GREY[2]] {
				partial += 1;
				assert!(b > GREY[2] && r < GREY[0], "a blend of blue and grey: {r} {g} {b}");
			}
		}
	}
	assert!(whole > 1000, "{whole}");
	assert!(partial > 60, "{partial} blended edge pixels");
}
