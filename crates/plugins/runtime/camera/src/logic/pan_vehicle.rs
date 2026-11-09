//! The vehicle pan (rule P7 of `spec/render/camera.md`). **Unconfirmed**: a driven run never passed 2.2 km/h in the stock client, so
//! this follows the spec's source-only text; the numbers are not checked against any oracle trace.

pub use crate::types::vehicle_pan_facts::VehiclePanFacts;
pub use crate::types::vehicle_pan_move::VehiclePanMove;

/// P7: the pan target grows with the speed in km/h over this, times the zoom; below 5 of these it only returns toward the centre.
const SPEED_DIVISOR: f32 = 10.0;
/// P7: below this scaled speed the pan returns toward the centre instead of approaching a target.
const MIN_SCALED_SPEED: f32 = 5.0;
/// P7: the smoothed heading moves this fraction of the way to the real heading per update when they differ by more than a degree.
const HEADING_SMOOTHING: f32 = 0.1;
/// P7: the heading is smoothed only when the angle between the two headings is more than this many degrees.
const HEADING_SMOOTHING_MIN_DEGREES: f32 = 1.0;
/// P7: the constant approach speed, `1.875 * 55` units per second per unit of zoom.
const APPROACH_UNITS_PER_ZOOM_SECOND: f32 = 1.875 * 55.0;
/// P7: the pan target keeps the view centre this far (per unit of zoom) inside the picture's edge.
const EDGE_MARGIN_PER_ZOOM: f32 = 150.0;
/// P7: the approach slows to a quarter when the player's screen position is within this many units (per zoom) of the picture's edge.
const NEAR_EDGE_PER_ZOOM: f32 = 75.0;
/// P7: the screen step of one world unit along each axis and the level lift, as in the projection.
const HALF_TILE_WIDTH_UNITS: f32 = 64.0;
const HALF_TILE_HEIGHT_UNITS: f32 = 32.0;
const LEVEL_HEIGHT_UNITS: f32 = 192.0;

/// P7: the heading kept for the next update. While the vehicle is no faster than 1 km/h it is the real heading; faster, it moves a tenth
/// of the way toward the real one when the two differ by more than a degree, and is not renormalised.
pub fn smooth_heading(
	smoothed: (f32, f32),
	real: (f32, f32),
	speed_kmh: f32,
) -> (f32, f32) {
	if speed_kmh <= 1.0 {
		return real;
	}
	let cosine = (smoothed.0 * real.0 + smoothed.1 * real.1)
		/ (smoothed.0.hypot(smoothed.1) * real.0.hypot(real.1)).max(f32::MIN_POSITIVE);
	let degrees = cosine.clamp(-1.0, 1.0).acos().to_degrees();
	if degrees <= HEADING_SMOOTHING_MIN_DEGREES {
		return smoothed;
	}
	(
		smoothed.0 + (real.0 - smoothed.0) * HEADING_SMOOTHING,
		smoothed.1 + (real.1 - smoothed.1) * HEADING_SMOOTHING,
	)
}

/// P7: the scaled speed `s = km/h * factor / 10 * zoom`.
pub fn scaled_speed(
	facts: &VehiclePanFacts,
	zoom: f32,
) -> f32 {
	facts.speed_kmh * facts.speed_factor.max(0.0) / SPEED_DIVISOR * zoom
}

/// P7: the pan the vehicle asks for. The target is the smoothed heading scaled by the speed and projected like a world offset, each
/// axis held so that the view centre plus the target stays inside the picture with a margin of 150 zoom units.
pub fn vehicle_pan_move(
	facts: &VehiclePanFacts,
	zoom: f32,
	offscreen: (i32, i32),
	player_level: f32,
) -> VehiclePanMove {
	let speed = scaled_speed(facts, zoom);
	if speed.abs() < MIN_SCALED_SPEED {
		return VehiclePanMove::ReturnSlowly {
			strength: 1.0 - speed.abs() / MIN_SCALED_SPEED,
		};
	}
	let (heading_x, heading_z) = facts.smoothed_heading;
	let across = (HALF_TILE_WIDTH_UNITS * speed * (heading_x - heading_z)).trunc();
	let down = (HALF_TILE_HEIGHT_UNITS * speed * (heading_x + heading_z)
		- LEVEL_HEIGHT_UNITS * player_level)
		.trunc();
	let target = (keep_inside(across, offscreen.0, zoom), keep_inside(down, offscreen.1, zoom));
	VehiclePanMove::Approach {
		target,
		near_picture_edge: facts.near_picture_edge,
	}
}

fn keep_inside(
	target: f32,
	picture_size: i32,
	zoom: f32,
) -> f32 {
	let reach = picture_size as f32 / 2.0 - EDGE_MARGIN_PER_ZOOM * zoom;
	target.clamp(-reach.max(0.0), reach.max(0.0))
}

/// P7: the length the pan moves per update toward its target: a constant `103.125 * zoom * seconds`, a quarter when the player is near
/// the picture's edge.
pub fn approach_length(
	zoom: f32,
	seconds: f32,
	near_picture_edge: bool,
) -> f32 {
	let length = APPROACH_UNITS_PER_ZOOM_SECOND * zoom * seconds;
	if near_picture_edge {
		length * 0.25
	} else {
		length
	}
}

/// P7: whether the player's screen position is within 75 zoom units of the picture's edge.
pub fn is_near_picture_edge(
	screen_position: (f32, f32),
	offscreen: (i32, i32),
	zoom: f32,
) -> bool {
	let margin = NEAR_EDGE_PER_ZOOM * zoom;
	screen_position.0 < margin
		|| screen_position.1 < margin
		|| screen_position.0 > offscreen.0 as f32 - margin
		|| screen_position.1 > offscreen.1 as f32 - margin
}

#[cfg(test)]
mod tests {
	use super::*;

	fn driving(speed_kmh: f32) -> VehiclePanFacts {
		VehiclePanFacts {
			speed_kmh,
			heading: (1.0, 0.0),
			smoothed_heading: (1.0, 0.0),
			speed_factor: 1.0,
			near_picture_edge: false,
		}
	}

	#[test]
	fn the_scaled_speed_is_kmh_over_ten_times_the_zoom() {
		assert_eq!(scaled_speed(&driving(20.0), 2.5), 5.0);
	}

	/// P7: under a scaled speed of 5 the pan returns toward the centre with the fraction `6.875 dt (1 - |s| / 5)`.
	#[test]
	fn a_slow_vehicle_only_returns_toward_the_centre() {
		let VehiclePanMove::ReturnSlowly {
			strength,
		} = vehicle_pan_move(&driving(10.0), 2.5, (3200, 1800), 0.0)
		else {
			panic!("a scaled speed of 2.5 returns");
		};
		assert!((strength - 0.5).abs() < 1e-6);
	}

	#[test]
	fn a_fast_vehicle_pans_toward_the_heading_projected_like_a_world_offset() {
		let VehiclePanMove::Approach {
			target,
			..
		} = vehicle_pan_move(&driving(20.0), 2.5, (3200, 1800), 0.0)
		else {
			panic!("a scaled speed of 5 approaches");
		};
		assert_eq!(target, (64.0 * 5.0, 32.0 * 5.0));
	}

	#[test]
	fn the_target_keeps_the_view_centre_inside_the_picture() {
		let VehiclePanMove::Approach {
			target,
			..
		} = vehicle_pan_move(&driving(200.0), 1.0, (1280, 720), 0.0)
		else {
			panic!("a fast vehicle approaches");
		};
		assert_eq!(target, (490.0, 210.0));
	}

	#[test]
	fn the_approach_is_a_constant_length_a_quarter_near_the_edge() {
		assert!((approach_length(1.0, 1.0, false) - 103.125).abs() < 1e-4);
		assert!((approach_length(1.0, 1.0, true) - 25.78125).abs() < 1e-4);
		assert!(is_near_picture_edge((50.0, 300.0), (1280, 720), 1.0));
		assert!(!is_near_picture_edge((640.0, 360.0), (1280, 720), 1.0));
	}

	#[test]
	fn the_heading_follows_a_tenth_of_the_way_only_when_fast_and_apart() {
		assert_eq!(smooth_heading((1.0, 0.0), (0.0, 1.0), 1.0), (0.0, 1.0));
		let moved = smooth_heading((1.0, 0.0), (0.0, 1.0), 30.0);
		assert!((moved.0 - 0.9).abs() < 1e-6 && (moved.1 - 0.1).abs() < 1e-6);
		assert_eq!(smooth_heading((1.0, 0.0), (1.0, 0.001), 30.0), (1.0, 0.0));
	}
}
