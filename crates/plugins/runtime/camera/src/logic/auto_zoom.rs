//! The automatic zoom's choice of target (spec `camera.zoom.auto.001`, rule Z4 of `spec/render/camera.md`).
pub use crate::types::auto_zoom_facts::AutoZoomFacts;

use crate::logic::zoom_list::ZoomList;

/// Z4: the pan length at which the extra zoom-out is complete.
const EXTRA_PAN_UNITS: f32 = 300.0;

/// Z4: the target level the automatic zoom aims for: the smallest level indoors, near a hunting zombie or after one targeted the player,
/// otherwise the largest (running or sprinting outdoors always gives the largest, and so does a vehicle); plus `min(1, |pan| / 300)`,
/// capped at the largest level.
pub fn automatic_target(
	facts: &AutoZoomFacts,
	list: &ZoomList,
) -> f32 {
	let largest = list.max();
	if facts.in_vehicle {
		return largest;
	}
	let wants_close = facts.indoors || facts.hunting_zombie_near || facts.targeted_recently;
	let running_outdoors = facts.running_or_sprinting && !facts.indoors;
	let base = if wants_close && !running_outdoors {
		list.min()
	} else {
		largest
	};
	let pan_length = (facts.pan.0 as f32).hypot(facts.pan.1 as f32);
	let extra = (pan_length / EXTRA_PAN_UNITS).min(1.0);
	(base + extra).min(largest)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Oracle `az_idle_out`: outdoors idle the target is the largest level of the list (2.5).
	#[test]
	fn outdoors_the_target_is_the_largest_level_running_or_not() {
		let list = ZoomList::built_in();
		assert_eq!(automatic_target(&AutoZoomFacts::default(), &list), 2.5);
		let running = AutoZoomFacts {
			running_or_sprinting: true,
			..AutoZoomFacts::default()
		};
		assert_eq!(automatic_target(&running, &list), 2.5);
	}

	/// Oracle `az_idle_in`: indoors idle the target is the smallest level (0.25).
	#[test]
	fn indoors_the_target_is_the_smallest_level() {
		let indoors = AutoZoomFacts {
			indoors: true,
			..AutoZoomFacts::default()
		};
		assert_eq!(automatic_target(&indoors, &ZoomList::built_in()), 0.25);
	}

	/// Oracle `az_in_aim`: indoors, the aim pan adds `|pan| / 300` up to 1: the target rose from 0.25 to 1.25 as the pan reached 300.
	#[test]
	fn the_pan_adds_to_the_zoomed_in_level() {
		let list = ZoomList::built_in();
		let target_at = |pan: i32| {
			automatic_target(
				&AutoZoomFacts {
					indoors: true,
					pan: (pan, 0),
					..AutoZoomFacts::default()
				},
				&list,
			)
		};
		assert!((target_at(150) - 0.75).abs() < 1e-6);
		assert!((target_at(300) - 1.25).abs() < 1e-6);
		assert!((target_at(1000) - 1.25).abs() < 1e-6);
	}

	#[test]
	fn the_sum_is_capped_at_the_largest_level_and_a_vehicle_zooms_out() {
		let list = ZoomList::built_in();
		let panned = AutoZoomFacts {
			pan: (3000, 0),
			..AutoZoomFacts::default()
		};
		assert_eq!(automatic_target(&panned, &list), 2.5);
		let driving = AutoZoomFacts {
			in_vehicle: true,
			indoors: true,
			..AutoZoomFacts::default()
		};
		assert_eq!(automatic_target(&driving, &list), 2.5);
	}

	#[test]
	fn a_hunting_zombie_or_a_recent_target_zooms_in_unless_running_outdoors() {
		let list = ZoomList::built_in();
		for facts in [
			AutoZoomFacts {
				hunting_zombie_near: true,
				..AutoZoomFacts::default()
			},
			AutoZoomFacts {
				targeted_recently: true,
				..AutoZoomFacts::default()
			},
		] {
			assert_eq!(automatic_target(&facts, &list), 0.25);
			let running = AutoZoomFacts {
				running_or_sprinting: true,
				..facts
			};
			assert_eq!(automatic_target(&running, &list), 2.5);
		}
	}
}
