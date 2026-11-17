//! The soft shadow on the ground under a character (`spec/render/models-scene.md` MS13, `characters.md` CH3, `edges-and-shadows.md` E7).
//!
//! The shadow is a picture of a dark soft disc laid flat on the floor of the character's square, before the body. The quad it covers is
//! centred on the character's place with half width `w` across the facing, `front` ahead of it and `back` behind it, all in tiles; none is
//! smaller than [`SHADOW_MIN_EXTENT_TILES`]. The stock's pictures confirm the smallest quad: a standing character's shadow is the same disc
//! for every facing and every zoom (the dark region is 90 pixels wide at zoom 1, a disc of 0.5 tile, inside a 1.3 tile square).
//! The extents of a posed body come from where its feet and head are against the line through the character's place along its facing.

use pz_skeleton::{Mat4, Skeleton};

use super::placement::{BodyPlacement, PixelsAndKey};

/// No half extent of the quad is smaller than this, in tiles (CH3: the quad is at least 1.3 tiles wide and long).
pub const SHADOW_MIN_EXTENT_TILES: f32 = 0.65;
/// The darkness of the shadow's centre against a fully lit ground and a fully opaque character: the picture's own alpha (0.99 at the middle) times
/// this. fitted: 0.72 on the nine zooms of the stock's standing body (run `char-g1`, scene `r_char_zoom`, lighting off, 18 frames of one run: the darkness
/// summed over the shadow is within 1 percent at every zoom; least squares of the ratio alone gave 0.76). CH3's 0.66 times the light colour is lower
/// where the light colour is 1; the stock's lit pictures are the hold-out.
pub const SHADOW_PEAK_ALPHA: f32 = 0.72;
/// The shadow is gone when the character is this high above the floor of its square, in levels (CH3: half a square), and fades linearly to it.
pub const SHADOW_GONE_HEIGHT_LEVELS: f32 = 0.5;
/// Pixels one level lifts a point (`placement.rs`).
const LEVEL_PIXELS: f32 = 192.0;
/// The keys one level adds to a point's depth key (`draw-order.md` O2).
const KEYS_PER_LEVEL: f32 = 2.0;
/// The bones whose place sets the quad: the feet and the head.
const REACH_BONES: [&str; 3] = ["Bip01_L_Foot", "Bip01_R_Foot", "Bip01_Head"];

/// How far the quad of a shadow reaches from the character's place, in tiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowReach {
	/// Across the facing, on each side.
	pub half_width: f32,
	/// Along the facing, ahead of the place.
	pub front: f32,
	/// Along the facing, behind the place.
	pub back: f32,
}

impl ShadowReach {
	/// The smallest quad: the one a character standing still has.
	pub const MINIMUM: ShadowReach = ShadowReach {
		half_width: SHADOW_MIN_EXTENT_TILES,
		front: SHADOW_MIN_EXTENT_TILES,
		back: SHADOW_MIN_EXTENT_TILES,
	};

	/// A reach that holds the point `(across, along)` of the ground, in tiles from the place (`along` is positive ahead of the character).
	fn holding(
		self,
		across: f32,
		along: f32,
	) -> ShadowReach {
		ShadowReach {
			half_width: self.half_width.max(across.abs()),
			front: self.front.max(along),
			back: self.back.max(-along),
		}
	}
}

/// The reach of the shadow of a body posed with `model_space` (the bones' places in the body's own space): the smallest quad, grown to hold the
/// ground under the feet and the head.
// pzr:dev D1200 the quad grows to the ground under the feet and the head at once, where the stock's smooths toward them over updates, and its extents in a vault and a tumble are smaller than the stock's (measured 1.3 to 1.8 times wider)
pub fn reach_of_pose(
	skeleton: &Skeleton,
	model_space: &[Mat4],
	placement: &BodyPlacement,
) -> ShadowReach {
	REACH_BONES
		.iter()
		.filter_map(|name| skeleton.index_of(name))
		.filter_map(|bone| model_space.get(bone))
		.fold(ShadowReach::MINIMUM, |reach, bone| {
			let point = bone.w_axis;
			let (across, along) = placement.ground_across_and_along([point.x, point.y, point.z]);
			reach.holding(across, along)
		})
}

/// The darkness of the shadow centre of a character `height_levels` above its floor with `alpha` and the floor's `light` (0 to 1): nothing when
/// the character is [`SHADOW_GONE_HEIGHT_LEVELS`] or more above the floor.
pub fn shadow_strength(
	alpha: f32,
	light: f32,
	height_levels: f32,
) -> f32 {
	let rising = (1.0 - height_levels.max(0.0) / SHADOW_GONE_HEIGHT_LEVELS).max(0.0);
	SHADOW_PEAK_ALPHA * alpha.clamp(0.0, 1.0) * light.clamp(0.0, 1.0) * rising
}

/// One corner of the shadow's quad in the world picture: where it is, how deep, and which texel of the shadow picture it shows (0 to 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadowCorner {
	pub place: PixelsAndKey,
	pub texel: (f32, f32),
}

/// The four corners of the quad on the floor under a character `height_levels` above it, in the order top-left, top-right, bottom-left,
/// bottom-right of the shadow picture (the picture's rows run from the back to the front of the character).
pub fn shadow_corners(
	placement: &BodyPlacement,
	reach: ShadowReach,
	height_levels: f32,
	smallest_key: i32,
) -> [ShadowCorner; 4] {
	let (sin, cos) = placement.angle.sin_cos();
	let (front, right) = ((cos, sin), (-sin, cos));
	let at = |across: f32, along: f32, texel: (f32, f32)| {
		let east = front.0 * along + right.0 * across;
		let south = front.1 * along + right.1 * across;
		ShadowCorner {
			place: floor_point(placement, (east, south), height_levels, smallest_key),
			texel,
		}
	};
	[
		at(-reach.half_width, -reach.back, (0.0, 0.0)),
		at(reach.half_width, -reach.back, (1.0, 0.0)),
		at(-reach.half_width, reach.front, (0.0, 1.0)),
		at(reach.half_width, reach.front, (1.0, 1.0)),
	]
}

/// The pixel and key of the floor point `offset` tiles (east, south) from the character's place, `height_levels` below the feet.
fn floor_point(
	placement: &BodyPlacement,
	offset: (f32, f32),
	height_levels: f32,
	smallest_key: i32,
) -> PixelsAndKey {
	let feet = placement.project([0.0; 3], smallest_key);
	PixelsAndKey {
		x: feet.x + 64.0 * (offset.0 - offset.1),
		y: feet.y + 32.0 * (offset.0 + offset.1) + LEVEL_PIXELS * height_levels,
		key: feet.key + offset.0 + offset.1 - KEYS_PER_LEVEL * height_levels,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::character_model::BodySex;

	fn standing(angle: f32) -> BodyPlacement {
		BodyPlacement {
			feet_pixel: (640.0, 416.0),
			feet_key: 300.0,
			angle,
			sex: BodySex::Male,
			origin: (0, 0),
		}
	}

	#[test]
	fn a_standing_shadow_is_the_same_square_for_every_facing() {
		let reach = ShadowReach::MINIMUM;
		for angle in [0.0, 0.7, 1.57, 3.0] {
			let corners = shadow_corners(&standing(angle), reach, 0.0, 0);
			let width = corners.iter().map(|c| c.place.x).fold(f32::MIN, f32::max)
				- corners.iter().map(|c| c.place.x).fold(f32::MAX, f32::min);
			// a 1.3 tile square seen along its diagonal is 1.3 * 128 = 166 pixels wide at most and 1.3 * 90.5 at the least
			assert!(width >= 1.3 * 90.5 - 0.5 && width <= 1.3 * 128.0 + 0.5, "{angle}: {width}");
		}
	}

	#[test]
	fn the_quad_is_centred_on_the_feet_when_front_and_back_are_equal() {
		let corners = shadow_corners(&standing(0.4), ShadowReach::MINIMUM, 0.0, 0);
		let mean_x: f32 = corners.iter().map(|c| c.place.x).sum::<f32>() / 4.0;
		let mean_y: f32 = corners.iter().map(|c| c.place.y).sum::<f32>() / 4.0;
		assert!((mean_x - 640.0).abs() < 1e-3 && (mean_y - 416.0).abs() < 1e-3);
	}

	#[test]
	fn a_character_above_the_floor_casts_its_shadow_down_the_screen() {
		let low = shadow_corners(&standing(0.0), ShadowReach::MINIMUM, 0.0, 0);
		let high = shadow_corners(&standing(0.0), ShadowReach::MINIMUM, 0.25, 0);
		assert_eq!(high[0].place.y - low[0].place.y, 48.0);
	}

	#[test]
	fn the_shadow_fades_with_the_height_and_is_gone_at_half_a_level() {
		let full = shadow_strength(1.0, 1.0, 0.0);
		assert_eq!(full, SHADOW_PEAK_ALPHA);
		assert!((shadow_strength(1.0, 1.0, 0.25) - full / 2.0).abs() < 1e-6);
		assert_eq!(shadow_strength(1.0, 1.0, 0.5), 0.0);
		assert_eq!(shadow_strength(0.5, 0.5, 0.0), full / 4.0);
	}

	#[test]
	fn a_point_ahead_grows_the_front_and_a_point_to_the_side_grows_the_width() {
		let reach = ShadowReach::MINIMUM.holding(0.2, 0.9).holding(-0.8, -0.3);
		assert_eq!(reach.front, 0.9);
		assert_eq!(reach.back, SHADOW_MIN_EXTENT_TILES);
		assert_eq!(reach.half_width, 0.8);
	}
}
