//! Showing a held canvas for a camera it was not drawn for: the whole-pixel move of the part the window shows.
//!
//! The canvas is a world picture larger than the window. The camera of a pass cuts its offsets to whole pixels, so the window's part of the
//! canvas for that camera is the canvas read from a whole-pixel origin: no sprite changes, only the place of the part. What the move cannot
//! give is what the canvas holds that depends on where the player stands (the character, the cut-away walls, the light); the scene thread
//! corrects those when it answers, and the character is drawn by the window itself (`body_at_show`).
//! spec: render.window.pacing.001 (WP7)

use pz_render_shared::frame::WorldRect;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::view::ViewDescription;

/// Whether the canvas of `canvas_area`, drawn for `made_for`, can be moved to show the picture of `now`: the same floor, window and light, and
/// the part lies inside the canvas. The zoom may differ: the canvas is a picture of the world at zoom 1 and the final pass applies the zoom to
/// the part it is given.
pub fn canvas_can_be_moved(
	canvas_area: &WorldRect,
	made_for: &ViewDescription,
	now: &ViewDescription,
) -> bool {
	// pzr:dev D237 a held canvas also stands in for a pass of another zoom (the picture area inside the canvas); trees beyond the canvas's window and the tie class of roof edges keep the canvas's state until the answer
	made_for.player == now.player
		&& made_for.target_size == now.target_size
		&& made_for.lighting == now.lighting
		&& same_floor(made_for, now)
		&& canvas_area.contains(&now.picture_area())
}

/// The floor the camera and the character stand on.
fn same_floor(
	made_for: &ViewDescription,
	now: &ViewDescription,
) -> bool {
	let floor = |view: &ViewDescription| {
		(view.camera.level.floor(), view.character_place.map(|place| place.level.floor()))
	};
	floor(made_for) == floor(now)
}

/// How close to the edge of the canvas the window may come before a new canvas, centred on the camera, is drawn: the passes that come before the
/// answer must still lie inside the canvas they are shown from (at a sprint a pass moves about 6 pixels and an answer takes a few passes).
pub const RECENTRE_SLACK_PIXELS: i64 = 96;

/// Whether the window has come so near the edge of the held canvas that a canvas centred on the camera should be drawn now, while the passes
/// before it is ready can still be shown from this one. Without a larger canvas to draw (`larger` is the window itself) there is nothing to
/// centre on. The slack is never more than half of the margin a larger canvas has.
pub fn window_is_near_the_canvas_edge(
	canvas: &WorldRect,
	window: &WorldRect,
	larger: &WorldRect,
) -> bool {
	if larger == window {
		return false;
	}
	let margin = (larger.width - window.width).min(larger.height - window.height) / 2;
	let slack = RECENTRE_SLACK_PIXELS.min(margin / 2);
	let inner = WorldRect {
		left: window.left - slack,
		top: window.top - slack,
		width: window.width + 2 * slack,
		height: window.height + 2 * slack,
	};
	!canvas.contains(&inner)
}

/// Where the part `picture` starts in a canvas of `canvas_area`, in canvas pixels (the part lies inside the canvas).
pub fn part_origin(
	canvas_area: &WorldRect,
	picture: &WorldRect,
) -> (u32, u32) {
	((picture.left - canvas_area.left) as u32, (picture.top - canvas_area.top) as u32)
}

/// Whether a canvas drawn for `made_for` has the played character in it: a character stands in the view and the picture draws one. The 3D body,
/// when the install has it, stands in for the capsule, and is in the canvas unless the window draws it; without the 3D body the capsule is
/// in the canvas if the rules draw it.
pub fn canvas_holds_character(
	made_for: &ViewDescription,
	body_left_to_the_window: bool,
	body_available: bool,
	rules: &RenderRules,
) -> bool {
	if made_for.character_place.is_none() {
		return false;
	}
	if rules.character_model_3d && body_available {
		return !body_left_to_the_window;
	}
	rules.placeholder_character
}

/// Whether the played character stands in `now` exactly where it stood in the view `made_for` and faces the same way (one floor is the
/// canvas move's own rule): the body a canvas holds is then right in place and only its pose is as old as the canvas.
pub fn character_stands_as_it_did(
	made_for: &ViewDescription,
	now: &ViewDescription,
) -> bool {
	made_for.character_place == now.character_place && made_for.facing == now.facing
}

#[cfg(test)]
mod tests {
	use pz_render_shared::projection::FollowedPosition;
	use pz_render_shared::scene::Facing;
	use pz_render_shared::view::Lighting;

	use super::*;

	fn view(x: f64) -> ViewDescription {
		let place = FollowedPosition {
			x,
			y: 20.5,
			level: 0.0,
		};
		ViewDescription {
			player: 0,
			camera: place,
			facing: Facing::South,
			zoom: 1.0,
			target_size: (1280, 720),
			lighting: Lighting::Off,
			character_place: Some(place),
			pose_serial: 0,
			flagged: None,
		}
	}

	/// A canvas centred on a camera is as large as the window plus a margin on every side.
	fn canvas_around(view: &ViewDescription) -> WorldRect {
		let window = view.picture_area();
		WorldRect {
			left: window.left - 300,
			top: window.top - 200,
			width: window.width + 600,
			height: window.height + 400,
		}
	}

	#[test]
	fn a_canvas_stands_in_for_a_camera_that_moved_inside_its_margin() {
		let made_for = view(10.5);
		let canvas = canvas_around(&made_for);
		assert!(canvas_can_be_moved(&canvas, &made_for, &view(10.9)));
	}

	/// A zoom step keeps showing the held canvas as long as the part the zoom shows lies inside it: a zoom value below 1 shows less of the world, above 1 more.
	#[test]
	fn a_canvas_stands_in_for_a_pass_of_another_zoom_while_the_part_lies_inside_it() {
		let made_for = view(10.5);
		let canvas = canvas_around(&made_for);
		let mut closer = view(10.5);
		closer.zoom = 0.8;
		assert!(canvas_can_be_moved(&canvas, &made_for, &closer));
		let mut farther = view(10.5);
		farther.zoom = 1.25;
		assert!(canvas_can_be_moved(&canvas, &made_for, &farther));
		farther.zoom = 2.0;
		assert!(
			!canvas_can_be_moved(&canvas, &made_for, &farther),
			"twice the window is more than the margin holds"
		);
	}

	#[test]
	fn a_part_beyond_the_canvas_is_not_shown_from_it() {
		let made_for = view(10.5);
		let canvas = canvas_around(&made_for);
		assert!(!canvas_can_be_moved(&canvas, &made_for, &view(15.5)));
	}

	#[test]
	fn another_floor_or_window_needs_its_own_canvas() {
		let made_for = view(10.5);
		let canvas = canvas_around(&made_for);
		let mut up = view(10.5);
		up.camera.level = 1.0;
		assert!(!canvas_can_be_moved(&canvas, &made_for, &up));
		let mut resized = view(10.5);
		resized.target_size = (1000, 700);
		assert!(!canvas_can_be_moved(&canvas, &made_for, &resized));
	}

	#[test]
	fn a_window_near_the_edge_of_the_canvas_asks_for_one_centred_on_the_camera() {
		let window = WorldRect {
			left: 1000,
			top: 1000,
			width: 1280,
			height: 720,
		};
		let larger = WorldRect {
			left: 360,
			top: 640,
			width: 2560,
			height: 1440,
		};
		assert!(!window_is_near_the_canvas_edge(&larger, &window, &larger));
		let shifted = WorldRect {
			left: window.left + 560,
			..window
		};
		assert!(
			window_is_near_the_canvas_edge(&larger, &shifted, &larger),
			"40 pixels from the edge"
		);
		let at_the_edge_of_the_world_limit = window;
		assert!(
			!window_is_near_the_canvas_edge(&window, &at_the_edge_of_the_world_limit, &window),
			"no larger canvas exists"
		);
	}

	#[test]
	fn the_part_starts_where_the_picture_lies_in_the_canvas() {
		let canvas = WorldRect {
			left: -500,
			top: 100,
			width: 2000,
			height: 1000,
		};
		let picture = WorldRect {
			left: -200,
			top: 250,
			width: 1280,
			height: 720,
		};
		assert_eq!(part_origin(&canvas, &picture), (300, 150));
	}

	/// A canvas that holds the body shows a pass in which the character has not moved or turned since the canvas was asked for.
	#[test]
	fn a_character_that_stands_as_it_did_is_where_the_canvas_holds_it() {
		let made_for = view(10.5);
		assert!(character_stands_as_it_did(&made_for, &view(10.5)));
		assert!(!character_stands_as_it_did(&made_for, &view(10.6)));
		let mut turned = view(10.5);
		turned.facing = Facing::East;
		assert!(!character_stands_as_it_did(&made_for, &turned));
		let mut nobody = view(10.5);
		nobody.character_place = None;
		assert!(!character_stands_as_it_did(&made_for, &nobody));
	}

	/// The canvas holds the body unless the window draws it, or the rules draw no character at all; the capsule is in it when there is no 3D body.
	#[test]
	fn the_canvas_holds_the_character_the_rules_draw_unless_the_window_draws_the_body() {
		let made_for = view(10.5);
		let drawn = RenderRules {
			character_model_3d: true,
			placeholder_character: true,
			..RenderRules::FAITHFUL
		};
		assert!(canvas_holds_character(&made_for, false, true, &drawn));
		assert!(!canvas_holds_character(&made_for, true, true, &drawn));
		assert!(
			canvas_holds_character(&made_for, true, false, &drawn),
			"the capsule stands in without the body"
		);
		assert!(!canvas_holds_character(&made_for, false, true, &RenderRules::FAITHFUL));
		let mut nobody = view(10.5);
		nobody.character_place = None;
		assert!(!canvas_holds_character(&nobody, false, true, &drawn));
	}
}
