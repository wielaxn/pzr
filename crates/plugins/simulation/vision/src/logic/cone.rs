//! The field of view: the cone value, how it moves, the near circle and the test of one square (spec
//! `spec/render/vision.md` V15 to V19, V26, V27).
//!
//! A square is in view when it is inside the near circle, or when the cosine of the angle between the look direction and the
//! direction to its centre is at least `1.0688 - value / 180` (V27, measured). The cone value depends on the viewer's state
//! (V16) and moves towards its target a few percent per update (V17).

use crate::logic::look::ViewMoment;
use crate::logic::tunables::{CircleTunables, ConeTunables, VisionTunables};
use crate::logic::viewer::{LookDirection, ViewPoint, ViewerState};

/// The cone value (degrees) the viewer's state asks for, before smoothing, with the smoothed darkness term `darkness` (0 to 1).
pub fn target_cone_degrees(
	viewer: &ViewerState,
	darkness: f64,
	t: &ConeTunables,
) -> f64 {
	let value = match viewer.vehicle {
		Some(seat) => vehicle_cone_degrees(viewer, seat.headlights_on, t),
		None => on_foot_cone_degrees(viewer, darkness, t),
	};
	(value * viewer.worn.vision_factor).clamp(t.final_range.0, t.final_range.1)
}

/// V16, on foot: 144, less tiredness, intoxication, panic and the darkness term, held to 18 to 180, then Eagle Eyed by the
/// daylight share and Night Vision by the night share.
fn on_foot_cone_degrees(
	viewer: &ViewerState,
	darkness: f64,
	t: &ConeTunables,
) -> f64 {
	let narrowed = t.on_foot_degrees
		- tiredness_loss(viewer.tiredness, t)
		- intoxication_loss(viewer, t)
		- panic_loss(viewer, t)
		- t.darkness_loss * darkness;
	let held = narrowed.min(t.on_foot_degrees).clamp(t.on_foot_range.0, t.on_foot_range.1);
	held + trait_bonus(viewer, t)
}

/// V16, in a vehicle: 324, less 540 times the night share, tiredness at the top, intoxication and panic; Night Vision gains
/// back by the night share; with the headlights on at least 36. `unconfirmed`: no scene seats a player in a vehicle (V28).
fn vehicle_cone_degrees(
	viewer: &ViewerState,
	headlights_on: bool,
	t: &ConeTunables,
) -> f64 {
	let exhausted_loss = if viewer.tiredness >= t.exhausted_at {
		t.exhausted_extra_loss
	} else {
		0.0
	};
	let night_vision_gain = if viewer.traits.night_vision {
		t.trait_bonus * viewer.night_share
	} else {
		0.0
	};
	let value = t.vehicle_degrees
		- t.vehicle_night_loss * viewer.night_share
		- exhausted_loss
		- intoxication_loss(viewer, t)
		- panic_loss(viewer, t)
		+ night_vision_gain;
	if headlights_on {
		value.max(t.vehicle_headlight_floor)
	} else {
		value
	}
}

/// 72 degrees per unit of tiredness and 36 more at the top (V26, measured).
fn tiredness_loss(
	tiredness: f64,
	t: &ConeTunables,
) -> f64 {
	let extra = if tiredness >= t.exhausted_at {
		t.exhausted_extra_loss
	} else {
		0.0
	};
	t.tiredness_loss_per_unit * tiredness + extra
}

/// 0.36 degrees per unit of intoxication, once the drunk moodle is at level 2 (V26 measured, the level unconfirmed).
fn intoxication_loss(
	viewer: &ViewerState,
	t: &ConeTunables,
) -> f64 {
	if viewer.drunk_level >= t.drunk_level_that_narrows {
		t.intoxication_loss_per_unit * viewer.intoxication
	} else {
		0.0
	}
}

/// 36 degrees at the highest panic level and nothing below it (V26, measured).
fn panic_loss(
	viewer: &ViewerState,
	t: &ConeTunables,
) -> f64 {
	if viewer.panic_level >= t.panic_top_level {
		t.panic_loss
	} else {
		0.0
	}
}

/// Eagle Eyed adds 36 times the daylight share, Night Vision 36 times the night share (V26, measured).
fn trait_bonus(
	viewer: &ViewerState,
	t: &ConeTunables,
) -> f64 {
	let eagle = if viewer.traits.eagle_eyed {
		t.trait_bonus * viewer.daylight_share
	} else {
		0.0
	};
	let night = if viewer.traits.night_vision {
		t.trait_bonus * viewer.night_share
	} else {
		0.0
	};
	eagle + night
}

/// The darkness term the viewer's light asks for, 0 to 1 (V16): in a room one minus the brighter of the viewer's square and
/// the square in front; outside the smaller of that and the night share. Unconfirmed: the oracle's night never darkens the
/// squares (V28).
pub fn target_darkness(viewer: &ViewerState) -> f64 {
	let unlit = 1.0 - viewer.brightness_here.max(viewer.brightness_ahead);
	let darkness = if viewer.in_room {
		unlit
	} else {
		unlit.min(viewer.night_share)
	};
	darkness.clamp(0.0, 1.0)
}

/// One step of the smoothing: the value moves `share` of the way to its target, and does not move once within `dead_band`.
fn move_towards(
	value: f64,
	target: f64,
	share: f64,
	dead_band: f64,
) -> f64 {
	if (target - value).abs() <= dead_band {
		value
	} else {
		value + (target - value) * share
	}
}

/// The cone value and the darkness term of one viewer, moving towards their targets (V17).
///
/// Both start at 0 when the game starts, so the cone is narrowest and opens over a few hundred updates; the stored values stay
/// while the player stays (a second player or a seat change does not reset them).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ConeState {
	degrees: f64,
	darkness: f64,
}

impl ConeState {
	/// The state at game start: both values 0 (V17).
	pub fn at_start() -> ConeState {
		ConeState::default()
	}

	/// The smoothed cone value, in degrees.
	pub fn degrees(&self) -> f64 {
		self.degrees
	}

	/// The smoothed darkness term, 0 to 1.
	pub fn darkness(&self) -> f64 {
		self.darkness
	}

	/// One update: the darkness term moves first, then the cone value moves towards the target that term gives.
	pub fn update(
		&mut self,
		viewer: &ViewerState,
		t: &ConeTunables,
	) {
		self.darkness = move_towards(
			self.darkness,
			target_darkness(viewer),
			t.darkness_smoothing,
			t.darkness_dead_band,
		);
		let target = target_cone_degrees(viewer, self.darkness, t);
		self.degrees = move_towards(self.degrees, target, t.value_smoothing, t.value_dead_band);
	}

	/// Updates until neither value moves any more: what a player who has stood a while has. Stops after `MAX_UPDATES` in case a
	/// state keeps moving.
	pub fn settle(
		&mut self,
		viewer: &ViewerState,
		t: &ConeTunables,
	) {
		const MAX_UPDATES: usize = 5_000;
		for _ in 0..MAX_UPDATES {
			let before = *self;
			self.update(viewer, t);
			if *self == before {
				return;
			}
		}
	}
}

/// The radius of the near circle in squares (V18, measured at the 16 tiredness levels): the detection range times one minus the effective
/// fatigue. The range is 3.5, or 2 for a Deaf player, plus 3 with Keen Hearing and minus 1 with Hard of Hearing, never below 2; the part
/// above 2 times the worn hearing factor; then minus the tiredness and 0.01 times the intoxication (these terms `unconfirmed`).
pub fn near_circle_radius(
	viewer: &ViewerState,
	t: &CircleTunables,
) -> f64 {
	detection_range(viewer, t) * (1.0 - effective_fatigue(viewer.tiredness, t))
}

/// V18: 2.5 times the tiredness above 0.6, 0 up to it and 1 at full tiredness.
pub fn effective_fatigue(
	tiredness: f64,
	t: &CircleTunables,
) -> f64 {
	t.effective_fatigue_slope * (tiredness - t.effective_fatigue_from).max(0.0)
}

/// V18: how far a viewer hears or sees at close range, before the effective fatigue.
fn detection_range(
	viewer: &ViewerState,
	t: &CircleTunables,
) -> f64 {
	let base = if viewer.traits.deaf {
		t.deaf_radius
	} else {
		t.radius
	};
	let hearing = if viewer.traits.keen_hearing {
		t.keen_hearing_bonus
	} else {
		0.0
	} - if viewer.traits.hard_of_hearing {
		t.hard_of_hearing_loss
	} else {
		0.0
	};
	let at_least_floor = (base + hearing).max(t.floor);
	let heard = t.floor + (at_least_floor - t.floor) * viewer.worn.hearing_factor;
	heard
		- t.tiredness_loss_per_unit * viewer.tiredness
		- t.intoxication_loss_per_unit * viewer.intoxication
}

/// The smallest cosine of the angle from the look direction at which a square's centre is inside the cone (V27).
pub fn cone_cosine_threshold(
	cone_degrees: f64,
	t: &ConeTunables,
) -> f64 {
	t.cosine_offset - cone_degrees / t.cosine_degrees_per_unit
}

/// What the viewer's field of view is this update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewShape {
	pub origin: ViewPoint,
	pub axis: LookDirection,
	pub cone_degrees: f64,
	pub circle_radius: f64,
}

impl ViewShape {
	/// The shape for a viewer with a smoothed cone value.
	pub fn of(
		viewer: &ViewerState,
		cone: &ConeState,
		t: &VisionTunables,
	) -> ViewShape {
		ViewShape {
			origin: viewer.position,
			axis: viewer.cone_axis(),
			cone_degrees: cone.degrees(),
			circle_radius: near_circle_radius(viewer, &t.circle),
		}
	}

	/// The shape the flags of this update are worked out from: the place, axis and cone value of an earlier update (V37 c), with the circle
	/// as it is now.
	pub fn lagged_to(
		self,
		moment: ViewMoment,
	) -> ViewShape {
		ViewShape {
			origin: moment.position,
			axis: moment.axis,
			cone_degrees: moment.cone_degrees,
			..self
		}
	}

	/// Whether the centre of the square at (x, y) is inside the near circle or the cone. The viewer's own square is always in
	/// view (V7): the caller handles it, since it depends on the square and not on the point.
	pub fn contains_centre_of(
		&self,
		x: i32,
		y: i32,
		t: &ConeTunables,
	) -> bool {
		let dx = f64::from(x) + 0.5 - self.origin.x;
		let dy = f64::from(y) + 0.5 - self.origin.y;
		let distance = dx.hypot(dy);
		if distance <= self.circle_radius {
			return true;
		}
		let cosine = (dx * self.axis.x + dy * self.axis.y) / distance;
		cosine >= cone_cosine_threshold(self.cone_degrees, t)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::LocalPlayerId;
	use pz_world::SquarePos;

	fn viewer() -> ViewerState {
		ViewerState::on_foot(LocalPlayerId::FIRST, SquarePos::new(100, 100, 0))
	}

	fn target(viewer: &ViewerState) -> f64 {
		target_cone_degrees(viewer, 0.0, &ConeTunables::default())
	}

	fn assert_close(
		value: f64,
		expected: f64,
	) {
		assert!((value - expected).abs() < 1e-9, "{value} is not {expected}");
	}

	#[test]
	fn v15_the_default_viewer_has_a_cone_of_144_degrees() {
		assert_close(target(&viewer()), 144.0);
	}

	#[test]
	fn v26_tiredness_narrows_by_72_per_unit_and_36_more_at_the_top() {
		for (tiredness, expected) in [(0.25, 126.0), (0.5, 108.0), (0.75, 90.0), (1.0, 36.0)] {
			let mut tired = viewer();
			tired.tiredness = tiredness;
			assert_close(target(&tired), expected);
		}
	}

	#[test]
	fn v26_intoxication_narrows_by_0_36_per_unit_once_the_drunk_moodle_is_at_level_2() {
		for (intoxication, expected) in [(40.0, 129.6), (80.0, 115.2), (100.0, 108.0)] {
			let mut drunk = viewer();
			drunk.intoxication = intoxication;
			drunk.drunk_level = 2;
			assert_close(target(&drunk), expected);
		}
		let mut sober_moodle = viewer();
		sober_moodle.intoxication = 100.0;
		assert_close(target(&sober_moodle), 144.0);
	}

	#[test]
	fn v26_panic_narrows_by_36_at_the_highest_level_only() {
		let mut panicking = viewer();
		panicking.panic_level = 4;
		assert_close(target(&panicking), 108.0);
		panicking.panic_level = 3;
		assert_close(target(&panicking), 144.0);
	}

	#[test]
	fn v26_eagle_eyed_adds_36_times_the_daylight_and_night_vision_36_times_the_night() {
		let mut eagle = viewer();
		eagle.traits.eagle_eyed = true;
		eagle.daylight_share = 0.851;
		assert!((target(&eagle) - 174.636).abs() < 1e-9);
		eagle.daylight_share = 1.0;
		assert_close(target(&eagle), 180.0);
		eagle.daylight_share = 0.0;
		assert_close(target(&eagle), 144.0);
		let mut owl = viewer();
		owl.traits.night_vision = true;
		owl.night_share = 0.5;
		assert_close(target(&owl), 162.0);
	}

	#[test]
	fn v16_the_value_is_held_between_18_and_360_and_scaled_by_the_worn_gear() {
		let mut hooded = viewer();
		hooded.tiredness = 1.0;
		hooded.worn.vision_factor = 0.25;
		assert_close(target(&hooded), 18.0);
		let mut keen = viewer();
		keen.traits.eagle_eyed = true;
		keen.worn.vision_factor = 3.0;
		assert_close(target(&keen), 360.0);
	}

	#[test]
	fn v16_darkness_narrows_the_cone_by_126_times_the_term() {
		assert_close(target_cone_degrees(&viewer(), 0.5, &ConeTunables::default()), 81.0);
	}

	#[test]
	fn v16_the_darkness_target_is_the_unlit_share_in_a_room_and_held_by_the_night_outside() {
		let mut dim = viewer();
		dim.brightness_here = 0.4;
		dim.brightness_ahead = 0.25;
		dim.in_room = true;
		assert_close(target_darkness(&dim), 0.6);
		dim.in_room = false;
		dim.night_share = 0.0;
		assert_close(target_darkness(&dim), 0.0);
		dim.night_share = 0.3;
		assert_close(target_darkness(&dim), 0.3);
	}

	#[test]
	fn v16_a_vehicle_cone_starts_wide_and_loses_540_per_unit_of_night() {
		use crate::logic::viewer::VehicleSeat;
		let mut driver = viewer();
		driver.vehicle = Some(VehicleSeat {
			is_driver: true,
			..VehicleSeat::default()
		});
		assert_close(target(&driver), 324.0);
		driver.night_share = 0.4;
		assert_close(target(&driver), 108.0);
		driver.tiredness = 1.0;
		assert_close(target(&driver), 72.0);
		driver.night_share = 1.0;
		assert_close(target(&driver), 18.0);
		driver.vehicle = Some(VehicleSeat {
			is_driver: true,
			headlights_on: true,
			..VehicleSeat::default()
		});
		driver.night_share = 1.0;
		driver.tiredness = 0.0;
		driver.panic_level = 4;
		driver.intoxication = 100.0;
		driver.drunk_level = 2;
		// 324 - 540 - 36 - 36 is below the floor of 36, which the headlights hold.
		assert_close(target(&driver), 36.0);
	}

	#[test]
	fn v17_the_cone_starts_at_zero_and_opens_by_3_3_percent_of_the_distance_per_update() {
		let t = ConeTunables::default();
		let mut state = ConeState::at_start();
		state.update(&viewer(), &t);
		assert_close(state.degrees(), 144.0 * 0.033);
		let mut updates = 1;
		while (state.degrees() - 144.0).abs() > 0.033 + 1e-9 {
			state.update(&viewer(), &t);
			updates += 1;
		}
		assert!((240..=260).contains(&updates), "{updates} updates");
	}

	#[test]
	fn v17_the_darkness_term_moves_10_percent_and_stops_within_a_tenth() {
		let t = ConeTunables::default();
		let mut dim = viewer();
		dim.in_room = true;
		dim.brightness_here = 0.0;
		dim.brightness_ahead = 0.0;
		let mut state = ConeState::at_start();
		state.update(&dim, &t);
		assert_close(state.darkness(), 0.1);
		for _ in 0..200 {
			state.update(&dim, &t);
		}
		assert!(state.darkness() >= 0.9 && state.darkness() < 1.0);
	}

	#[test]
	fn a_settled_state_does_not_move_any_more() {
		let t = ConeTunables::default();
		let mut state = ConeState::at_start();
		state.settle(&viewer(), &t);
		let settled = state;
		state.update(&viewer(), &t);
		assert_eq!(state, settled);
		assert!((state.degrees() - 144.0).abs() <= t.value_dead_band);
	}

	#[test]
	fn v27_the_cosine_law_gives_the_measured_half_angles() {
		let t = ConeTunables::default();
		for (value, half_angle) in [(36.0, 29.5), (90.0, 55.2), (144.0, 74.4), (180.0, 86.0)] {
			let angle = cone_cosine_threshold(value, &t).acos().to_degrees();
			assert!((angle - half_angle).abs() < 0.6, "{value}: {angle}");
		}
	}

	#[test]
	fn v18_the_near_circle_is_3_5_squares_and_shrinks_with_tiredness_and_hard_hearing() {
		let t = CircleTunables::default();
		assert_close(near_circle_radius(&viewer(), &t), 3.5);
		let mut tired = viewer();
		tired.tiredness = 0.5;
		assert_close(near_circle_radius(&tired, &t), 3.0);
		let mut deaf = viewer();
		deaf.traits.deaf = true;
		assert_close(near_circle_radius(&deaf, &t), 2.0);
		let mut keen = viewer();
		keen.traits.keen_hearing = true;
		assert_close(near_circle_radius(&keen, &t), 6.5);
		let mut muffled = viewer();
		muffled.worn.hearing_factor = 0.5;
		assert_close(near_circle_radius(&muffled, &t), 2.75);
	}

	/// V18: per tiredness level the largest centre distance of a seen square (where the table has it), the smallest of an unseen one, and
	/// the radius D x (1 - e) the stock's brackets were fitted by.
	const CIRCLE_BRACKETS: [(f64, Option<f64>, f64, f64); 16] = [
		(0.000, Some(3.482), 3.538, 3.500),
		(0.500, Some(2.953), 3.000, 3.000),
		(0.600, Some(2.885), 2.953, 2.900),
		(0.650, Some(2.475), 2.561, 2.494),
		(0.675, Some(2.264), 2.372, 2.295),
		(0.700, Some(2.088), 2.126, 2.100),
		(0.725, Some(1.904), 1.980, 1.908),
		(0.750, None, 1.721, 1.719),
		(0.775, None, 1.600, 1.533),
		(0.800, None, 1.400, 1.350),
		(0.825, None, 1.275, 1.170),
		(0.850, None, 1.000, 0.994),
		(0.875, None, 0.848, 0.820),
		(0.900, None, 0.721, 0.650),
		(0.950, None, 0.600, 0.319),
		(1.000, None, 0.600, 0.000),
	];

	#[test]
	fn v18_the_near_circle_radius_is_in_each_of_the_16_measured_brackets() {
		let t = CircleTunables::default();
		for (tiredness, seen_up_to, unseen_from, product) in CIRCLE_BRACKETS {
			let mut tired = viewer();
			tired.tiredness = tiredness;
			let radius = near_circle_radius(&tired, &t);
			assert!((radius - product).abs() < 1e-3, "{tiredness}: {radius} against {product}");
			assert!(
				radius <= unseen_from,
				"{tiredness}: {radius} reaches an unseen square at {unseen_from}"
			);
			if let Some(seen) = seen_up_to {
				assert!(radius >= seen, "{tiredness}: {radius} misses a seen square at {seen}");
			}
		}
	}

	#[test]
	fn v18_at_full_tiredness_nothing_but_the_own_square_is_inside_the_circle() {
		let mut exhausted = viewer();
		exhausted.tiredness = 1.0;
		assert_close(near_circle_radius(&exhausted, &CircleTunables::default()), 0.0);
	}

	#[test]
	fn v18_the_effective_fatigue_is_2_5_times_the_tiredness_above_0_6() {
		let t = CircleTunables::default();
		assert_close(effective_fatigue(0.5, &t), 0.0);
		assert_close(effective_fatigue(0.6, &t), 0.0);
		assert_close(effective_fatigue(0.7, &t), 0.25);
		assert_close(effective_fatigue(1.0, &t), 1.0);
	}

	#[test]
	fn v38_the_cone_does_not_use_the_effective_fatigue() {
		let t = ConeTunables::default();
		for (tiredness, half_angle) in [(0.5, 62.2), (0.7, 56.3), (0.85, 52.0), (1.0, 29.3)] {
			let mut tired = viewer();
			tired.tiredness = tiredness;
			let value = target_cone_degrees(&tired, 0.0, &t);
			let angle = cone_cosine_threshold(value, &t).acos().to_degrees();
			assert!((angle - half_angle).abs() < 1.0, "{tiredness}: {angle} against {half_angle}");
		}
	}

	fn shape_facing_east(origin: (f64, f64)) -> ViewShape {
		ViewShape {
			origin: ViewPoint {
				x: origin.0,
				y: origin.1,
			},
			axis: LookDirection::EAST,
			cone_degrees: 144.0,
			circle_radius: 3.5,
		}
	}

	#[test]
	fn v15_squares_inside_the_circle_are_in_view_whatever_the_cone_says() {
		let shape = shape_facing_east((100.5, 100.5));
		let t = ConeTunables::default();
		assert!(shape.contains_centre_of(97, 100, &t), "3 squares behind");
		assert!(!shape.contains_centre_of(96, 100, &t), "4 squares behind");
	}

	#[test]
	fn v15_the_cone_of_144_reaches_74_degrees_either_side_of_the_look_direction() {
		let shape = shape_facing_east((100.5, 100.5));
		let t = ConeTunables::default();
		// Ten squares east, and a row of squares north: atan(dy / 10) at most 74.4 degrees means dy up to 35, far beyond
		// the 29 by 29 box, so test close to the axis and behind the viewer instead.
		assert!(shape.contains_centre_of(110, 100, &t));
		assert!(!shape.contains_centre_of(90, 100, &t));
		// Seven squares east and seven squares south is 45 degrees: inside. Two east and eight south is 76 degrees: outside.
		assert!(shape.contains_centre_of(107, 107, &t));
		assert!(!shape.contains_centre_of(102, 108, &t));
	}
}
