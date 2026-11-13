//! Where a viewer looks and how old the flags are (spec `spec/render/vision.md` V37).
//!
//! The look angle of an update is the animated pose's body angle plus its twist angle, both read from the animation (V37 a); this crate
//! keeps no twist of its own and does not read the head or shoulder bones, the pointer or the keys. The can-see flags of an update are
//! worked out from the place, look vector and cone value of the update [`LookTunables::sight_lag_updates`] earlier ([`ViewHistory`], V37 e).
//!
//! Angles here are degrees on the map, 0 east and 90 south ([`LookDirection::from_world_degrees`]).

use std::collections::VecDeque;

use crate::logic::tunables::LookTunables;
use crate::logic::viewer::{LookDirection, ViewPoint};

/// The look of a character this update, written by whoever owns its animation after the animation has stepped the twist: the body angle
/// plus the twist angle, in degrees on the map (V37 a).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookInputs {
	pub look_degrees: f64,
}

impl LookInputs {
	/// The look angle as a direction on the map.
	pub fn direction(self) -> LookDirection {
		LookDirection::from_world_degrees(self.look_degrees)
	}
}

/// The place, look direction and cone value of a viewer at one update.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewMoment {
	pub position: ViewPoint,
	pub axis: LookDirection,
	pub cone_degrees: f64,
}

/// The last few updates of a viewer's view, newest last: what the flags are worked out from some updates late (V37 c).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewHistory {
	moments: VecDeque<ViewMoment>,
}

impl ViewHistory {
	/// Notes this update's view and drops what is older than the lag needs.
	pub fn push(
		&mut self,
		moment: ViewMoment,
		t: &LookTunables,
	) {
		self.moments.push_back(moment);
		while self.moments.len() > t.sight_lag_updates + 1 {
			self.moments.pop_front();
		}
	}

	/// The view of the update the flags are worked out from: the lag before the newest, or the oldest there is while the history is
	/// shorter (the first updates after the start). `None` before any update.
	pub fn lagged(
		&self,
		t: &LookTunables,
	) -> Option<ViewMoment> {
		let newest = self.moments.len().checked_sub(1)?;
		self.moments.get(newest.saturating_sub(t.sight_lag_updates)).copied()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn moment(number: usize) -> ViewMoment {
		ViewMoment {
			position: ViewPoint {
				x: number as f64,
				y: 0.0,
			},
			axis: LookDirection::EAST,
			cone_degrees: 144.0,
		}
	}

	#[test]
	fn v37_a_the_look_angle_is_the_direction_the_inputs_give() {
		let look = LookInputs {
			look_degrees: 90.0,
		}
		.direction();
		assert!((look.x).abs() < 1e-12 && (look.y - 1.0).abs() < 1e-12);
	}

	#[test]
	fn v37_e_the_flags_of_an_update_come_from_the_view_6_updates_earlier() {
		let t = LookTunables::default();
		assert_eq!(t.sight_lag_updates, 6);
		let mut history = ViewHistory::default();
		assert_eq!(history.lagged(&t), None);
		for number in 0..20 {
			history.push(moment(number), &t);
			let expected = number.saturating_sub(6);
			assert_eq!(history.lagged(&t), Some(moment(expected)), "update {number}");
		}
	}

	#[test]
	fn v37_e_a_step_of_the_look_vector_reaches_the_flags_6_updates_later() {
		let t = LookTunables::default();
		let mut history = ViewHistory::default();
		let mut flagged_axis = Vec::new();
		for number in 0..20 {
			let axis = if number < 3 {
				LookDirection::EAST
			} else {
				LookDirection::SOUTH
			};
			history.push(
				ViewMoment {
					axis,
					..moment(number)
				},
				&t,
			);
			flagged_axis.push(history.lagged(&t).expect("a view").axis);
		}
		let first_south = flagged_axis.iter().position(|axis| *axis == LookDirection::SOUTH);
		assert_eq!(first_south, Some(3 + 6));
	}
}
