//! The invisible sprite that stands for the body in the picture's map.
//!
//! A canvas keeps a map of the sprites it holds and draws again the part of the picture whose sprites changed. The body is not a sprite, so a
//! fully transparent sprite stands in the map where the body can reach: it is as large as the body can be in any pose and has a signature
//! of the body's exact place, facing and pose. When the signature changes, the map's changed region holds the old and the new place of the
//! body, and the part is drawn again: the tiles first, then the body over them. The sprite draws nothing itself.

use std::sync::Arc;

use super::body_model::BodyModel;
use super::placement::{BODY_UNIT_TILES, BodyPlacement};
use crate::frame::PlacedSprite;
use crate::lighting::SpriteLight;
use crate::projection::PixelRect;
use crate::sprites::SpriteImage;
use crate::world::DrawPass;

/// The sprite name of the footprint; the atlas keeps one entry per name.
const FOOTPRINT_NAME: &str = "pzr_body_footprint";
/// Pixels a tile along x or y moves a point across and down, and a body unit's lift (`placement.rs`).
const ACROSS_PER_TILE: f32 = 64.0;
const DOWN_PER_TILE: f32 = 32.0;
const LIFT_PIXELS_PER_UNIT: f32 = 117.57;
/// Room around the body's reach for a pose that stretches a little farther than the bind pose, as a share of the reach, and in pixels.
const REACH_MARGIN_SHARE: f32 = 0.25;
const MARGIN_PIXELS: f32 = 4.0;
/// How far from the feet the ground shadow may reach, in tiles, and how far it can lie below them (a character half a level up casts it on the floor
/// 96 pixels lower): the footprint holds the shadow too, so the canvas draws it again when it changes.
const SHADOW_REACH_TILES: f32 = 1.5;
const SHADOW_DROP_PIXELS: f32 = 96.0;
/// The footprint is not lit or faded: it draws nothing.
const NEUTRAL: f32 = 1.0;
/// How far the footprint's tile is moved along the diagonal, as the capsule's is (`character::sprite::STENCIL_SHIFT_SQUARES`).
const STENCIL_SHIFT_SQUARES: i32 = crate::character::sprite::STENCIL_SHIFT_SQUARES;

/// The size of the footprint: how far the body reaches from its feet in the world picture, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootprintExtent {
	pub half_width: u32,
	pub above_feet: u32,
	pub below_feet: u32,
}

fn extent_of(model: &BodyModel) -> FootprintExtent {
	let (_, high) = model.bounds();
	let reach = model
		.vertices
		.iter()
		.map(|v| (v.position[0].powi(2) + v.position[2].powi(2)).sqrt())
		.fold(0.0, f32::max)
		* (1.0 + REACH_MARGIN_SHARE)
		+ MARGIN_PIXELS / (ACROSS_PER_TILE * BODY_UNIT_TILES);
	// pzr:dev D1201 the invisible footprint that tells a canvas where the body can change is wider and deeper than the body, so that the ground shadow lies inside it
	let ground_tiles = (reach * BODY_UNIT_TILES * std::f32::consts::SQRT_2).max(SHADOW_REACH_TILES);
	let below = ground_tiles * DOWN_PER_TILE + MARGIN_PIXELS;
	FootprintExtent {
		half_width: (ground_tiles * ACROSS_PER_TILE + MARGIN_PIXELS).ceil() as u32,
		above_feet: (high[1].max(0.0) * LIFT_PIXELS_PER_UNIT * (1.0 + REACH_MARGIN_SHARE) + below)
			.ceil() as u32,
		below_feet: (below + SHADOW_DROP_PIXELS).ceil() as u32,
	}
}

/// The transparent picture of the footprint of a body and how far it reaches.
#[derive(Debug, Clone)]
pub struct BodyFootprint {
	pub image: Arc<SpriteImage>,
	pub extent: FootprintExtent,
}

/// The footprint of `model`.
pub fn body_footprint(model: &BodyModel) -> BodyFootprint {
	let extent = extent_of(model);
	let (width, height) = (2 * extent.half_width, extent.above_feet + extent.below_feet);
	let pixels = (width * height) as usize;
	let image = Arc::new(SpriteImage {
		name: FOOTPRINT_NAME.to_owned(),
		width,
		height,
		offset: (0, 0),
		frame: (width as i32, height as i32),
		rgba: vec![0; pixels * 4],
		depth: Some(vec![0; pixels]),
		drawn_at_zero: Vec::new(),
	});
	BodyFootprint {
		image,
		extent,
	}
}

/// The footprint at a placement: the sprite of the tile the capsule would stand on (so the picture's depth references and stencil numbers behave as
/// they do for the capsule), with the signature of everything that changes how the body is drawn.
pub fn footprint_sprite(
	footprint: &BodyFootprint,
	placement: &BodyPlacement,
	own_tile: (i32, i32, i32),
	signature: u64,
) -> PlacedSprite {
	let extent = footprint.extent;
	PlacedSprite {
		image: footprint.image.clone(),
		tile: (own_tile.0 - STENCIL_SHIFT_SQUARES, own_tile.1 + STENCIL_SHIFT_SQUARES, own_tile.2),
		first_in_tile: true,
		pass: DrawPass::Ordinary,
		alpha: NEUTRAL,
		lamp_glow: false,
		late_shifted: false,
		rect: PixelRect {
			left: f64::from(placement.feet_pixel.0) - f64::from(extent.half_width),
			top: f64::from(placement.feet_pixel.1) - f64::from(extent.above_feet),
			width: f64::from(2 * extent.half_width),
			height: f64::from(extent.above_feet + extent.below_feet),
		},
		light: SpriteLight::FULL,
		tree: None,
		depth_shift_levels: 0.0,
		model_signature: signature,
	}
}
