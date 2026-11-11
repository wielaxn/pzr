//! How far the reticle's four arcs stand from the centre (spec render.aimring.reticle.spread.001, AR17).

/// The distance the arcs are the first frame an aim starts from, in pixels. spec: aim-ring AR17.
pub const ARC_START_DISTANCE: f32 = 60.0;
/// The closest the arcs come to the centre: a certain hit. spec: aim-ring AR17.
const CLOSEST_ARC_DISTANCE: f32 = 5.0;
/// Each frame the distance moves this share of the way to its target. spec: aim-ring AR17.
const APPROACH_SHARE_PER_FRAME: f32 = 0.1;
const PERCENT: f32 = 100.0;
/// The chance the reticle is spread by when no weapon rule gave one: the stock's value with no target, so the arcs stand at their widest.
pub const NO_TARGET_HIT_CHANCE: f32 = 0.0;

/// The distance the arcs are moving to: the widest spread (the option's share of the window's width) for no chance, the closest for a
/// certain hit.
pub fn target_arc_distance(
	max_crosshair_offset_percent: u32,
	window_width: u32,
	hit_chance_percent: f32,
) -> f32 {
	let widest = max_crosshair_offset_percent as f32 / PERCENT * window_width as f32;
	let miss_share = 1.0 - hit_chance_percent.clamp(0.0, PERCENT) / PERCENT;
	CLOSEST_ARC_DISTANCE + (widest - CLOSEST_ARC_DISTANCE) * miss_share
}

/// The distance after one more frame: a tenth of the way to the target.
pub fn approach_arc_distance(
	current: f32,
	target: f32,
) -> f32 {
	current + (target - current) * APPROACH_SHARE_PER_FRAME
}

#[cfg(test)]
mod tests {
	use super::*;

	const WINDOW: u32 = 1280;
	const DEFAULT_OPTION: u32 = 5;

	#[test]
	fn the_target_follows_the_chance_to_hit() {
		assert_eq!(target_arc_distance(DEFAULT_OPTION, WINDOW, 0.0), 64.0);
		assert_eq!(target_arc_distance(DEFAULT_OPTION, WINDOW, 50.0), 34.5);
		assert_eq!(target_arc_distance(DEFAULT_OPTION, WINDOW, 100.0), 5.0);
	}

	#[test]
	fn the_measured_steady_distances_come_from_the_chances_of_the_three_firearms() {
		let steady = |chance: f32| target_arc_distance(DEFAULT_OPTION, WINDOW, chance).round();
		assert_eq!((steady(47.5), steady(45.8), steady(11.9)), (36.0, 37.0, 57.0));
	}

	#[test]
	fn ten_frames_of_approach_cover_all_but_a_tenth_to_the_power_ten() {
		let mut distance = ARC_START_DISTANCE;
		for _ in 0..10 {
			distance = approach_arc_distance(distance, 64.0);
		}
		let expected = 60.0 + (64.0 - 60.0) * (1.0 - 0.9f32.powi(10));
		assert!((distance - expected).abs() < 1e-4, "{distance} against {expected}");
	}

	#[test]
	fn a_chance_outside_zero_to_a_hundred_is_cut_to_it() {
		assert_eq!(target_arc_distance(DEFAULT_OPTION, WINDOW, 150.0), 5.0);
		assert_eq!(target_arc_distance(DEFAULT_OPTION, WINDOW, -3.0), 64.0);
	}
}
