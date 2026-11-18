//! The played character's body as the picture of one pass shows it: where its feet stand in the pass's own picture and how it is posed.
//!
//! While the camera moves the canvas leaves the 3D body out and the window draws it over the part of the canvas the pass shows, at the
//! place of the character in that pass, so the body keeps its place against the camera however old the canvas is. The same step can
//! carry the other player-attached layers (the vision polygon) later; they too depend on the exact place of the pass and not on the canvas.

use pz_render_shared::character_model::{BodyPlacement, BodyPose, BodySex};
use pz_render_shared::character_model::shadow_strength;
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::ecs::systems::collect_character_models::angle_of;
use pz_render_shared::frame::WorldRect;
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_render_shared::scene::Facing;
use pz_render_shared::types::body_shadow::BodyShadow;
use pz_render_shared::types::body_to_draw::BodyToDraw;
use pz_render_shared::types::posed_body::PosedBody;

/// Where the body stands in the part of the world `picture` that a pass shows when the character is at `place`: the feet on whole pixels, as the
/// sprites of the world are, the depth key of the feet's place, and the angle the body faces. `place.level` is the character's height, the
/// fraction a stairs or a fall gives included: the feet and the depth key are those of that height.
pub fn placement_for_pass(
	place: FollowedPosition,
	picture: &WorldRect,
	played: &PlayedBody,
	facing: Facing,
) -> BodyPlacement {
	placement_of_body(place, picture, played.angle.unwrap_or_else(|| angle_of(facing)), played.sex)
}

/// [`placement_for_pass`] for a body that has its own `angle` and `sex`.
pub fn placement_of_body(
	place: FollowedPosition,
	picture: &WorldRect,
	angle: f32,
	sex: BodySex,
) -> BodyPlacement {
	let part = Camera {
		offset_x: picture.left,
		offset_y: picture.top,
		zoom: 1.0,
		width: picture.width as u32,
		height: picture.height as u32,
	};
	let feet = part.exact_position(place.x, place.y, place.level);
	BodyPlacement {
		feet_pixel: (feet.0.round() as f32, feet.1.round() as f32),
		// pzr:dev D500 the character's depth against the world is that of its height above the level (a stairs, a fall), not of the whole level; no stock picture decides the rule
		feet_key: place.x + place.y + 2.0 * place.level,
		angle,
		sex,
		origin: (picture.left, picture.top),
	}
}

/// Where the body stands when the window draws it at its own resolution over the enlarged picture: the feet at the exact place, not on a whole pixel, in
/// picture pixels from the exact camera's corner (`remainder` is how far the exact camera lies from the picture's whole-pixel corner).
// pzr:dev D1290 zoomed in the body stands at its exact place at the window's resolution, not on a whole pixel of the zoom-1 picture
pub fn placement_at_window_scale(
	place: FollowedPosition,
	picture: &WorldRect,
	played: &PlayedBody,
	facing: Facing,
	remainder: (f64, f64),
) -> BodyPlacement {
	placement_of_body_at_window_scale(
		place,
		picture,
		played.angle.unwrap_or_else(|| angle_of(facing)),
		played.sex,
		remainder,
	)
}

/// [`placement_at_window_scale`] for a body that has its own `angle` and `sex`.
pub fn placement_of_body_at_window_scale(
	place: FollowedPosition,
	picture: &WorldRect,
	angle: f32,
	sex: BodySex,
	remainder: (f64, f64),
) -> BodyPlacement {
	let whole = placement_of_body(place, picture, angle, sex);
	let part = Camera {
		offset_x: picture.left,
		offset_y: picture.top,
		zoom: 1.0,
		width: picture.width as u32,
		height: picture.height as u32,
	};
	let feet = part.exact_position(place.x, place.y, place.level);
	BodyPlacement {
		feet_pixel: ((feet.0 - remainder.0) as f32, (feet.1 - remainder.1) as f32),
		..whole
	}
}

/// The body of `template` (its meshes, skeleton and footprint) posed as the game says and standing at `placement`.
pub fn body_for_pass(
	template: &BodyToDraw,
	place: FollowedPosition,
	placement: BodyPlacement,
	played: &PlayedBody,
) -> PosedBody {
	body_with_pose_for_pass(template, place, placement, played.pose.as_ref())
}

/// [`body_for_pass`] for a body that has its own `pose`.
pub fn body_with_pose_for_pass(
	template: &BodyToDraw,
	place: FollowedPosition,
	placement: BodyPlacement,
	pose: Option<&BodyPose>,
) -> PosedBody {
	let body = BodyToDraw {
		placement,
		own_tile: (place.x.floor() as i32, place.y.floor() as i32, place.level.floor() as i32),
		shadow: template.shadow.as_ref().map(|shadow| shadow_at(shadow, place.level)),
		..template.clone()
	};
	PosedBody::of(&body, pose)
}

/// The template's shadow for a character at height `level`: it lies on the floor of the level the character stands in, so it is as far below the body as the
/// character is above that floor.
// pzr:dev D1202 the light of the shadow is the one the template was collected with, held while the window draws the body over a held canvas
fn shadow_at(
	shadow: &BodyShadow,
	level: f64,
) -> BodyShadow {
	let height_levels = (level - level.floor()) as f32;
	BodyShadow {
		strength: shadow_strength(1.0, shadow.light, height_levels),
		height_levels,
		..shadow.clone()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn picture_at(left: i64) -> WorldRect {
		WorldRect {
			left,
			top: 200,
			width: 1280,
			height: 720,
		}
	}

	fn standing_at(x: f64) -> FollowedPosition {
		FollowedPosition {
			x,
			y: 10.5,
			level: 0.0,
		}
	}

	fn placed(
		x: f64,
		left: i64,
	) -> BodyPlacement {
		placement_for_pass(standing_at(x), &picture_at(left), &PlayedBody::default(), Facing::South)
	}

	/// The same character in two parts of the world that are `d` pixels apart stands `d` pixels apart in them: the body follows the camera of the
	/// pass, and moves a pixel for a pixel against the part.
	#[test]
	fn the_body_stands_where_the_character_is_in_the_part_of_its_pass() {
		let (here, there) = (placed(10.5, 100), placed(10.5, 130));
		assert_eq!(here.feet_pixel.0 - there.feet_pixel.0, 30.0);
		assert_eq!(here.feet_pixel.1, there.feet_pixel.1);
	}

	/// A step of the character of one tile along x is 64 pixels across and 32 down, and one key nearer, in the same part.
	#[test]
	fn a_step_of_the_character_moves_the_feet_with_the_projection() {
		let (first, second) = (placed(10.5, 100), placed(11.5, 100));
		assert_eq!(second.feet_pixel.0 - first.feet_pixel.0, 64.0);
		assert_eq!(second.feet_pixel.1 - first.feet_pixel.1, 32.0);
		assert_eq!(second.feet_key - first.feet_key, 1.0);
	}

	/// A character half a level up a stairs is drawn 96 units higher in the same part, and one key nearer (two keys a level).
	#[test]
	fn a_character_on_a_stairs_is_drawn_at_its_height() {
		let on_floor = placement_for_pass(
			standing_at(10.5),
			&picture_at(100),
			&PlayedBody::default(),
			Facing::South,
		);
		let lifted = FollowedPosition {
			level: 0.5,
			..standing_at(10.5)
		};
		let on_stairs =
			placement_for_pass(lifted, &picture_at(100), &PlayedBody::default(), Facing::South);
		assert_eq!(on_floor.feet_pixel.1 - on_stairs.feet_pixel.1, 96.0);
		assert_eq!(on_floor.feet_pixel.0, on_stairs.feet_pixel.0);
		assert_eq!(on_stairs.feet_key - on_floor.feet_key, 1.0);
	}

	#[test]
	fn the_played_angle_wins_over_the_facing() {
		let played = PlayedBody {
			angle: Some(1.25),
			..PlayedBody::default()
		};
		let angle_of_played =
			placement_for_pass(standing_at(10.5), &picture_at(100), &played, Facing::South);
		assert_eq!(angle_of_played.angle, 1.25);
		assert_eq!(placed(10.5, 100).angle, std::f32::consts::FRAC_PI_2);
	}
}
