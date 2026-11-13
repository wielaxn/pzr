//! The body angle turning towards the facing the keys ask for (spec player-locomotion PL-T1 to PL-T3, PL-T6; client-rates T1).
//!
//! Two angles exist. The facing the rules read jumps to the direction of the keys at once (PL-T6); the body angle, which the step
//! follows, turns after it: at a steady rate up to 65 degrees off, and by a turning clip that eases in and out above that. Angles are
//! radians of the direction `(east, south)`, east 0 and south a quarter turn.

use super::gait::Gait;
use super::shortest_angle::closest;

/// PL-T3: a turn of more than this many degrees is done by a turning clip (the turn-around clip passes 110 degrees; the measured turns
/// of 90 degrees and less ran at the steady rate with no ease, client-rates T1). Only the modelled turn, which stands in for the clips when
/// the animation plugin does not play them, uses this.
const TURN_CLIP_FROM_DEGREES: f64 = 110.0;
/// PL-T2: the steady step is `0.15 rad` times the frame multiplier (0.5 at 60 updates a second) times 0.8, which the walking player's
/// `anglestepdelta` of 0.5 and the factor of 1.6 the stock applies to it make: 3.4377 degrees an update (206 a second) walking and
/// standing. Measured: the golden reversals (`reversal_walk_da`, `reversal_run_da`) step 3.437 to 3.438 an update through 20 updates of
/// every turn, and client-rates T1 had 3.45.
const STEADY_DEGREES_PER_UPDATE: f64 = 3.4377;
/// PL-T2: the turn delta of the gaits; running and sprinting turn slower. Measured for the sprint: the golden sprint reversal steps 2.578
/// degrees an update (0.75 times the walking step) through the whole turn of 180 degrees, with no turning clip. Run: source only (the golden's
/// "run" reversal walked, so it measured the walking step).
const WALK_TURN_DELTA: f64 = 1.0;
const RUN_TURN_DELTA: f64 = 0.8;
const SPRINT_TURN_DELTA: f64 = 0.75;
/// PL-T3: a body within this many degrees of the facing takes no steady step (the stock's `isTurning` threshold: its step delta is 0 there).
/// The walking body of the golden stopped 0.62 and 0.30 degrees short of the facing after a turn that left less than a step, and snapped onto
/// it when a step was enough. The stop short is also why a body that ended 0.3 degrees short of a facing 180 degrees away turns the way
/// that is shorter. Clips that still turn the body (the aim turn's last updates) carry it onto the facing.
const STOPS_WITHIN_DEGREES: f64 = 1.0;
/// Client-rates T1 and PL-T6: a modelled turning clip starts at 3 degrees an update, gains 1.5 degrees an update on each update, is at most 9
/// (540 a second), and eases out at one degree plus a fifth of what is left. Fitted so that a turn of 135 and one of 180 degrees take
/// 19 and 24 updates to come within 5 degrees (measured: 20 and 24).
const CLIP_START_DEGREES: f64 = 3.0;
const CLIP_RAMP_DEGREES: f64 = 1.5;
const CLIP_TOP_DEGREES: f64 = 9.0;
const CLIP_EASE_OUT_BASE_DEGREES: f64 = 1.0;
const CLIP_EASE_OUT_SHARE: f64 = 0.2;
/// AIM-F5a: a standing player that aims begins to turn the body only when the aim is more than this many degrees off the body; the
/// stock's body did not turn at 5.0 and 10.3 degrees and turned at 16.1 and more. The number is a point of that gap, not measured
/// (open question `sim.player.aim.standturn.001`).
const AIM_TURN_STARTS_OVER_DEGREES: f64 = 13.2;
/// The rates above are per update at this many updates a second.
const RATE_REFERENCE_UPDATES_PER_SECOND: f64 = 60.0;

/// The signed angle from `from` to `to` the short way round, in radians, from -pi up to but not including pi, in single precision
/// (animation-state AS25a, `shortest_angle::closest`). A turn of exactly half a turn is negative: the stock's body turned the negative way
/// in every reversal of the golden, the two keys opposite and the body exactly on the facing, and the turn flags and the turn nodes read the
/// same angle.
pub fn shortest_turn(
	from: f64,
	to: f64,
) -> f64 {
	f64::from(closest(from as f32, to as f32))
}

/// The body angle and the state of the turning clip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyAngle {
	pub angle: f64,
	in_clip: bool,
	clip_updates: f64,
	/// A standing aimer's body is turning to the aim (AIM-F5a).
	aim_turning: bool,
	/// The angle the body had before the last turn step, for a step the animation takes back.
	angle_before_step: f64,
}

impl BodyAngle {
	/// A body facing `angle`.
	pub fn facing(angle: f64) -> BodyAngle {
		BodyAngle {
			angle,
			in_clip: false,
			clip_updates: 0.0,
			aim_turning: false,
			angle_before_step: angle,
		}
	}

	/// Takes back the last turn step: the body is where it was before the update's step. The animation does this for an update in which it
	/// plays nothing, which turns no body (locomotion matrix LM2, QUESTIONS `anim.state.nonode.reset.001`).
	pub fn take_back_last_step(&mut self) {
		self.angle = self.angle_before_step;
	}

	/// Whether a standing aimer's body is turning to the aim (the stock's turning flag for the aim turn clips): it begins past
	/// [`AIM_TURN_STARTS_OVER_DEGREES`] and ends where the body reaches the aim.
	pub fn is_turning_to_aim(&self) -> bool {
		self.aim_turning
	}

	/// AIM-F5a: the body angle after one update of a standing player that aims at `target`. A body less than the start threshold off the
	/// aim does not turn and stays where it is. A turn is the ordinary clip-driven one (`turn_towards_with_clips`) up to the aim.
	///
	/// Not modelled: the stock's body ends 1.4 to 17 degrees past the aim, the aim turn clip carrying it on after the steady step has
	/// ended (open question `sim.player.aim.standturn.001`).
	pub fn turn_towards_standing_aim(
		&mut self,
		target: f64,
		seconds: f64,
		clip_turn: Option<(f64, f64)>,
	) {
		self.angle_before_step = self.angle;
		let remaining = shortest_turn(self.angle, target).to_degrees().abs();
		if !self.aim_turning && remaining > AIM_TURN_STARTS_OVER_DEGREES {
			self.aim_turning = true;
		}
		if self.aim_turning {
			self.turn_towards_with_clips(target, None, seconds, clip_turn);
			self.aim_turning =
				shortest_turn(self.angle, target).to_degrees().abs() > STOPS_WITHIN_DEGREES;
		}
	}

	/// The aim is over: a turn to it is not carried on.
	pub fn stop_aim_turn(&mut self) {
		self.aim_turning = false;
	}

	/// Whether a turning clip is playing.
	pub fn is_turning_with_clip(&self) -> bool {
		self.in_clip
	}

	/// PL-T2, PL-T3: the body angle after one update of `seconds` towards `target`.
	pub fn turn_towards(
		&mut self,
		target: f64,
		gait: Option<Gait>,
		seconds: f64,
	) {
		self.turn_towards_with_clips(target, gait, seconds, None);
	}

	/// Like [`BodyAngle::turn_towards`], with the turn the playing clips give (animation-state AS23, animation-clips AC20c): `clip_turn` is the
	/// rotation of the clips that turn the body by their own motion, in radians (positive towards south), and the weight of those clips, 0 to 1,
	/// as the update before gave them. The step is the steady step towards the facing for the share of the weight the clips do not turn and the
	/// clip's own rotation, with its sign, for the rest: `(1 - w) steady + w rotation` (the stock's body went on turning the way its clip
	/// turned for the two updates after the keys asked for the other way: `circle_owner` 126 and 127). A step as long as the angle that is left
	/// puts the body on the facing whichever way it points (the aim turn's last update). Measured to three decimals in the stock's aim turn of 100 degrees (`anim_loco2`, every update from the
	/// first weight of 0.056 to the full weight 1, where the step is the rotation of the update before exactly). With no clips playing (`None`)
	/// the step is the steady one, or the modelled turning clip of a body without animation.
	pub fn turn_towards_with_clips(
		&mut self,
		target: f64,
		gait: Option<Gait>,
		seconds: f64,
		clip_turn: Option<(f64, f64)>,
	) {
		self.angle_before_step = self.angle;
		let scale = seconds * RATE_REFERENCE_UPDATES_PER_SECOND;
		let remaining = shortest_turn(self.angle, target).to_degrees();
		let clips_turn = clip_turn.is_some_and(|(_, weight)| weight > 0.0);
		if remaining.abs() <= STOPS_WITHIN_DEGREES && !clips_turn {
			// Close enough: the steady step is off, and with it the turn (clips that still turn the body carry it the rest of the way).
			self.in_clip = false;
			return;
		}
		self.begin_turning_clip_when_far(remaining.abs());
		let toward = remaining.signum();
		let step = match clip_turn {
			Some((radians, weight)) => {
				let weight = weight.clamp(0.0, 1.0);
				weight * radians.to_degrees() + (1.0 - weight) * toward * steady_step(gait, scale)
			}
			None => toward * self.modelled_step(remaining.abs(), gait, scale),
		};
		if step.abs() >= remaining.abs() {
			self.angle = target;
			self.in_clip = false;
		} else {
			self.angle += step.to_radians();
		}
	}

	/// PL-T3: a turn of more than 110 degrees begins a turning clip, which the animation plugin reads (`is_turning_with_clip`) to play its
	/// turn-around. The flag is the same at a sprint, which turns by the steady step all the same.
	fn begin_turning_clip_when_far(
		&mut self,
		remaining_degrees: f64,
	) {
		if !self.in_clip && remaining_degrees > TURN_CLIP_FROM_DEGREES {
			self.in_clip = true;
			self.clip_updates = 0.0;
		}
	}

	/// The step of a body with no animation: steady, and by the modelled turning clip while one has begun (not at a sprint, which has none).
	fn modelled_step(
		&mut self,
		remaining_degrees: f64,
		gait: Option<Gait>,
		scale: f64,
	) -> f64 {
		if self.in_clip && gait != Some(Gait::Sprint) {
			self.clip_step(remaining_degrees, scale)
		} else {
			steady_step(gait, scale)
		}
	}

	fn clip_step(
		&mut self,
		remaining_degrees: f64,
		scale: f64,
	) -> f64 {
		let ease_in = CLIP_START_DEGREES + CLIP_RAMP_DEGREES * self.clip_updates;
		let ease_out = CLIP_EASE_OUT_BASE_DEGREES + CLIP_EASE_OUT_SHARE * remaining_degrees;
		self.clip_updates += scale;
		ease_in.min(CLIP_TOP_DEGREES).min(ease_out) * scale
	}
}

/// PL-T2: the steady step of a gait in degrees for an update of `scale` times the reference one.
fn steady_step(
	gait: Option<Gait>,
	scale: f64,
) -> f64 {
	STEADY_DEGREES_PER_UPDATE * turn_delta(gait) * scale
}

fn turn_delta(gait: Option<Gait>) -> f64 {
	match gait {
		None | Some(Gait::Walk) => WALK_TURN_DELTA,
		Some(Gait::Run) => RUN_TURN_DELTA,
		Some(Gait::Sprint) => SPRINT_TURN_DELTA,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::keys::MoveKeys;

	const TICK: f64 = 1.0 / 60.0;

	/// The seconds a turn of `degrees` takes to come within 5 degrees of the target (how client-rates T1 reads it).
	fn seconds_to_turn(
		degrees: f64,
		gait: Option<Gait>,
		tick: f64,
	) -> f64 {
		let mut body = BodyAngle::facing(0.0);
		let target = degrees.to_radians();
		let mut seconds = 0.0;
		while shortest_turn(body.angle, target).to_degrees().abs() > 5.0 {
			body.turn_towards(target, gait, tick);
			seconds += tick;
			assert!(seconds < 5.0, "never arrives");
		}
		seconds
	}

	/// Client-rates T1, standing: 45 degrees 0.183 s, 90 degrees 0.400 s, 135 degrees 0.333 s, 180 degrees 0.400 s.
	#[test]
	fn the_turns_take_the_measured_time_standing() {
		let table = [(45.0, 0.183), (90.0, 0.400), (135.0, 0.333), (180.0, 0.400)];
		for (degrees, measured) in table {
			let got = seconds_to_turn(degrees, None, TICK);
			assert!((got - measured).abs() < 0.04, "{degrees}: {got} against {measured}");
		}
	}

	/// Client-rates T1, running: a turn of 90 degrees took 0.567 s, 180 degrees 0.583 to 0.683 s.
	#[test]
	fn running_turns_slower() {
		assert!(seconds_to_turn(90.0, Some(Gait::Run), TICK) > seconds_to_turn(90.0, None, TICK));
		let ninety = seconds_to_turn(90.0, Some(Gait::Run), TICK);
		assert!((ninety - 0.567).abs() < 0.08, "{ninety}");
	}

	/// PL-M2: the turn does not depend on the update rate.
	#[test]
	fn the_turn_is_the_same_at_30_and_144_updates_a_second() {
		for degrees in [45.0, 90.0, 180.0] {
			let at_sixty = seconds_to_turn(degrees, None, TICK);
			for tick in [1.0 / 30.0, 1.0 / 144.0] {
				let got = seconds_to_turn(degrees, None, tick);
				assert!(
					(got - at_sixty).abs() < 0.05,
					"{degrees} at {tick}: {got} against {at_sixty}"
				);
			}
		}
	}

	/// PL-T6: a turn of 135 degrees. The golden body angle read -139.5, -130.5, -106.9, -79.4, -52.4, -26.3, -3.8, 0 every third update:
	/// the first steps are small, the middle ones near 9 degrees an update, and it is over in about 21 updates.
	#[test]
	fn a_large_turn_eases_in_runs_near_nine_degrees_an_update_and_eases_out() {
		let mut body = BodyAngle::facing(0.0);
		let target = 135.0_f64.to_radians();
		let mut steps = Vec::new();
		let mut last = 0.0;
		for _ in 0..30 {
			body.turn_towards(target, None, TICK);
			steps.push((body.angle - last).to_degrees());
			last = body.angle;
		}
		assert!(steps[0] < 4.0 && steps[1] > steps[0]);
		let fastest = steps.iter().copied().fold(0.0, f64::max);
		assert!((8.5..=9.01).contains(&fastest), "{fastest}");
		assert!(steps[18] < 4.0, "eases out: {steps:?}");
		assert!(shortest_turn(body.angle, target).to_degrees().abs() <= STOPS_WITHIN_DEGREES);
	}

	#[test]
	fn a_turn_the_short_way_round_goes_the_short_way() {
		let mut body = BodyAngle::facing(170.0_f64.to_radians());
		body.turn_towards((-170.0_f64).to_radians(), None, TICK);
		assert!(body.angle > 170.0_f64.to_radians(), "turns through 180");
	}

	/// A half turn between opposite key sets is turned the negative way, from either side (the stock's reversals, walking and sprinting).
	#[test]
	fn a_half_turn_between_opposite_key_sets_goes_the_negative_way() {
		let sets = [
			MoveKeys {
				forward: true,
				..MoveKeys::default()
			},
			MoveKeys {
				right: true,
				..MoveKeys::default()
			},
			MoveKeys {
				forward: true,
				right: true,
				..MoveKeys::default()
			},
			MoveKeys {
				forward: true,
				left: true,
				..MoveKeys::default()
			},
		];
		let opposite = [
			MoveKeys {
				backward: true,
				..MoveKeys::default()
			},
			MoveKeys {
				left: true,
				..MoveKeys::default()
			},
			MoveKeys {
				backward: true,
				left: true,
				..MoveKeys::default()
			},
			MoveKeys {
				backward: true,
				right: true,
				..MoveKeys::default()
			},
		];
		for (keys, other) in sets.into_iter().zip(opposite) {
			let angle = |keys: MoveKeys| f64::from(keys.wanted_angle(false).expect("a direction"));
			for (from, to) in [(angle(keys), angle(other)), (angle(other), angle(keys))] {
				assert_eq!(
					shortest_turn(from, to),
					-f64::from(std::f32::consts::PI),
					"{from} to {to}"
				);
				let mut body = BodyAngle::facing(from);
				body.turn_towards(to, None, TICK);
				assert!(body.angle < from, "{from} to {to} turns to the negative side");
			}
		}
	}

	/// A sprint turns by the steady sprint step through a turn of 180 degrees, with no turning clip: 2.578 degrees an update.
	#[test]
	fn a_sprint_arcs_at_the_sprint_step() {
		let mut body = BodyAngle::facing(0.0);
		let target = 180.0_f64.to_radians();
		let mut last = 0.0;
		for update in 0..20 {
			body.turn_towards(target, Some(Gait::Sprint), TICK);
			let step = (body.angle - last).to_degrees().abs();
			assert!((step - 2.578).abs() < 0.01, "update {update}: {step}");
			last = body.angle;
		}
	}

	/// The animation takes back the step of an update in which it plays nothing: the body is where the update began.
	#[test]
	fn a_step_can_be_taken_back() {
		let mut body = BodyAngle::facing(0.0);
		body.turn_towards(1.0, None, TICK);
		assert!(body.angle > 0.0);
		body.take_back_last_step();
		assert_eq!(body.angle, 0.0);
	}

	/// A body less than a degree off the facing takes no steady step and stops there; one more step than is left snaps onto the facing.
	#[test]
	fn the_body_stops_short_of_the_facing_by_under_a_degree() {
		let mut body = BodyAngle::facing(0.0);
		body.turn_towards(0.8_f64.to_radians(), None, TICK);
		assert_eq!(body.angle, 0.0);
		body.turn_towards(3.0_f64.to_radians(), None, TICK);
		assert_eq!(body.angle, 3.0_f64.to_radians());
	}
}
