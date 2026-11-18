//! The model door at rest equals the flat sprite of the same door (objects.md D1, D2a): the mesh of the install, skinned with the west open
//! picture of its group, is the picture the artists made of a closed north-edge door; that fixes the mesh's placement, scale and texture frame.
//! Needs the local install; says so and passes without.

use pz_core::local_config::oracle_install;
use pz_render_shared::models::ModelPicture;
use pz_render_shared::sprites::{SpriteImage, SpriteLibrary};
use pz_render_shared::world::SwingModels;

/// The door sprites of the stock run: a standard door of `fixtures_doors_01` (west closed, north closed, west open, north open).
const NORTH_CLOSED: &str = "fixtures_doors_01_45";
const WEST_OPEN_SKIN: &str = "fixtures_doors_01_46";
const NORTH_OPEN: &str = "fixtures_doors_01_47";
/// The clip length of a standard door's mesh: the swing's last picture is the open door's own pose.
const STANDARD_CLIP_SECONDS: f32 = 2200.0 / 4800.0;
/// The mean absolute difference per channel of the pixels both pictures cover, in 255 levels, and the share of the flat sprite's pixels the model
/// covers (spec D1: error 2 to 6 of 255 for the closed north door).
const MAX_MEAN_ERROR: f64 = 9.0;
const MIN_COVERED: f64 = 0.9;
/// The open sprite was shaded by hand, a little darker than its skin (objects.md D2a): a wider bound for its shape and place.
const MAX_OPEN_ERROR: f64 = 32.0;

fn library() -> Option<(SpriteLibrary, SwingModels)> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return None;
	};
	let mut library = SpriteLibrary::open(&install);
	library.load([NORTH_CLOSED, WEST_OPEN_SKIN, "fixtures_doors_01_44", NORTH_OPEN]);
	Some((library, SwingModels::open(&install)))
}

/// The flat sprite and the model picture in the same whole frame: the mean error where both are opaque and the share of the sprite the model covers.
fn compare(
	flat: &SpriteImage,
	model: &ModelPicture,
) -> (f64, f64) {
	let (mut sum, mut both, mut flat_pixels) = (0.0, 0usize, 0usize);
	for row in 0..flat.height as i32 {
		for column in 0..flat.width as i32 {
			let at = (row * flat.width as i32 + column) as usize * 4;
			if flat.rgba[at + 3] < 128 {
				continue;
			}
			flat_pixels += 1;
			let (frame_x, frame_y) = (flat.offset.0 + column, flat.offset.1 + row);
			let (mx, my) = (frame_x - model.offset.0, frame_y - model.offset.1);
			if !(0..model.width as i32).contains(&mx) || !(0..model.height as i32).contains(&my) {
				continue;
			}
			let at_model = (my as usize * model.width as usize + mx as usize) * 4;
			if model.rgba[at_model + 3] < 128 {
				continue;
			}
			both += 1;
			sum += (0..3)
				.map(|c| (f64::from(flat.rgba[at + c]) - f64::from(model.rgba[at_model + c])).abs())
				.sum::<f64>()
				/ 3.0;
		}
	}
	(sum / both.max(1) as f64, both as f64 / flat_pixels.max(1) as f64)
}

// spec: objects.md D1: the closed north door equals its flat sprite.
#[test]
fn the_north_door_model_at_rest_is_its_flat_sprite() {
	let Some((library, models)) = library() else {
		return;
	};
	let flat = library.get(NORTH_CLOSED).expect("the sprite");
	let skin = library.get(WEST_OPEN_SKIN).expect("the skin");
	let picture =
		models.picture_at(NORTH_CLOSED, Some(&skin), "Open", 0.0).expect("the model draws");
	let (error, covered) = compare(&flat, &picture);
	eprintln!("north closed: error {error:.2} covered {covered:.3}");
	assert!(error < MAX_MEAN_ERROR && covered > MIN_COVERED, "error {error}, covered {covered}");
}

// spec: objects.md D9, object-animations.md OA4: the swing ends on the open door's own picture (the sheet's open sprite), so the flat sprite that takes over
// when the swing is over shows the pose the swing ended in.
#[test]
fn the_swing_ends_where_the_open_sprite_begins() {
	let Some((library, models)) = library() else {
		return;
	};
	let flat = library.get(NORTH_OPEN).expect("the sprite");
	let skin = library.get(WEST_OPEN_SKIN).expect("the skin");
	let picture = models
		.picture_at(NORTH_OPEN, Some(&skin), "Open", STANDARD_CLIP_SECONDS)
		.expect("the model draws");
	let (error, covered) = compare(&flat, &picture);
	eprintln!("north open: error {error:.2} covered {covered:.3}");
	assert!(error < MAX_OPEN_ERROR && covered > MIN_COVERED, "error {error}, covered {covered}");
}

// spec: OA3: shutting plays the clip `Close`, which starts on the open pose and ends on the closed one.
#[test]
fn shutting_ends_on_the_closed_sprite() {
	let Some((library, models)) = library() else {
		return;
	};
	let flat = library.get(NORTH_CLOSED).expect("the sprite");
	let skin = library.get(WEST_OPEN_SKIN).expect("the skin");
	let picture = models
		.picture_at(NORTH_CLOSED, Some(&skin), "Close", STANDARD_CLIP_SECONDS)
		.expect("the model draws");
	let (error, covered) = compare(&flat, &picture);
	eprintln!("north closed after Close: error {error:.2} covered {covered:.3}");
	assert!(error < MAX_MEAN_ERROR && covered > MIN_COVERED, "error {error}, covered {covered}");
}
