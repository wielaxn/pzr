//! The ground shadow under a body on a GPU with an invented shadow picture (a black disc that fades to nothing at its edge): the ground under and
//! round the feet darkens, nothing far from it does, the body's own pixels are not changed, a sprite nearer than the floor covers the shadow, and a
//! shadow with no strength draws nothing (`spec/render/models-scene.md` MS13).
//! Skipped, with a note, when the machine has no Vulkan adapter.

#[path = "common/gpu_lock.rs"]
mod gpu_lock;

mod common;

use std::sync::Arc;

use common::body_world::*;
use pz_assets::RgbaImage;
use pz_render_shared::character_model::{ShadowReach, SkinPalette};
use pz_render_shared::types::body_shadow::BodyShadow;
use pz_render_shared::types::posed_body::PosedBody;
use pz_render_shared::world::DrawPass;

const BLUE: [u8; 4] = [0, 0, 255, 255];
const SIDE: u32 = 64;

/// A black picture whose alpha is 1 in the middle and falls to 0 at the edge of its inscribed circle.
fn disc() -> Arc<RgbaImage> {
	let mut pixels = Vec::new();
	let middle = (SIDE as f32 - 1.0) / 2.0;
	for row in 0..SIDE {
		for column in 0..SIDE {
			let distance = ((column as f32 - middle).powi(2) + (row as f32 - middle).powi(2)).sqrt();
			let alpha = (1.0 - distance / middle).clamp(0.0, 1.0);
			pixels.extend_from_slice(&[0, 0, 0, (alpha * 255.0) as u8]);
		}
	}
	Arc::new(RgbaImage {
		width: SIDE,
		height: SIDE,
		pixels,
	})
}

fn with_shadow(
	mut body: PosedBody,
	strength: f32,
) -> PosedBody {
	body.shadow = Some(BodyShadow {
		texture: disc(),
		reach: ShadowReach::MINIMUM,
		light: 1.0,
		strength,
		height_levels: 0.0,
	});
	body
}

fn standing() -> PosedBody {
	posed(&strip(BLUE), SkinPalette::identity(2), placement(0.0))
}

fn grey() -> [u8; 3] {
	[GREY[0], GREY[1], GREY[2]]
}

#[test]
fn the_ground_under_the_feet_darkens_and_the_ground_far_away_does_not() {
	let Some(renderer) = renderer() else {
		return;
	};
	let picture = draw(&renderer, &[background()], &[with_shadow(standing(), 0.8)]);
	let (x, y) = (FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32);
	let beside = pixel(&picture, x - 30, y);
	assert!(beside[0] < grey()[0] - 20, "beside the feet: {beside:?}");
	assert_eq!(pixel(&picture, 5, 5), grey());
	assert_eq!(pixel(&picture, x + 100, y + 4), grey(), "outside the disc the ground is as it was");
}

#[test]
fn the_shadow_is_darkest_in_the_middle_and_keeps_the_ground_s_colour() {
	let Some(renderer) = renderer() else {
		return;
	};
	let picture = draw(&renderer, &[background()], &[with_shadow(standing(), 0.8)]);
	let (x, y) = (FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32);
	let near = pixel(&picture, x - 30, y);
	let far = pixel(&picture, x - 50, y);
	assert!(near[0] < far[0], "darker towards the middle: {near:?} against {far:?}");
	assert!(near[0] == near[1] && near[1] == near[2], "a grey ground stays grey: {near:?}");
}

#[test]
fn the_shadow_does_not_change_a_pixel_of_the_body() {
	let Some(renderer) = renderer() else {
		return;
	};
	let plain = draw(&renderer, &[background()], &[standing()]);
	let shadowed = draw(&renderer, &[background()], &[with_shadow(standing(), 0.8)]);
	let (x, y) = (FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32);
	for row in (y - 100)..(y - 10) {
		assert_eq!(pixel(&plain, x, row), pixel(&shadowed, x, row), "row {row}");
	}
}

#[test]
fn a_sprite_nearer_than_the_floor_covers_the_shadow() {
	let Some(renderer) = renderer() else {
		return;
	};
	let wall = piece(RED, 6.0, (FEET_PIXEL.0 as f64 - 80.0, FEET_PIXEL.1 as f64 - 20.0, 70, 40), DrawPass::Ordinary);
	let picture = draw(&renderer, &[background(), wall], &[with_shadow(standing(), 0.8)]);
	let (x, y) = (FEET_PIXEL.0 as u32, FEET_PIXEL.1 as u32);
	assert_eq!(pixel(&picture, x - 30, y), [RED[0], RED[1], RED[2]], "the nearer sprite is not shadowed");
}

#[test]
fn a_shadow_with_no_strength_draws_nothing() {
	let Some(renderer) = renderer() else {
		return;
	};
	let plain = draw(&renderer, &[background()], &[standing()]);
	let faint = draw(&renderer, &[background()], &[with_shadow(standing(), 0.0)]);
	assert_eq!(plain.rgba, faint.rgba);
}
