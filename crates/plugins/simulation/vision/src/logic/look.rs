//! Where a viewer looks and how old the flags are (spec `spec/render/vision.md` V37, `spec/render/vision-smooth.md` VS1, VS2).
//!
//! The look angle of an update is the animated pose's body angle plus its twist angle, both read from the animation (V37 a); this crate
//! keeps no twist of its own and does not read the head or shoulder bones, the pointer or the keys. The flags are renewed by a timer
//! ([`crate::logic::refresh::FlagTimer`]) from the place, look vector and cone value a fixed time earlier ([`ViewHistory`]).
//!
//! Angles here are degrees on the map, 0 east and 90 south ([`LookDirection::from_world_degrees`]).

use std::collections::VecDeque;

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

/// The last few updates of a viewer's view, newest last: what a renewal of the flags is worked out from some updates late (VS1 b).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewHistory {
	moments: VecDeque<ViewMoment>,
}

impl ViewHistory {
	/// Notes this update's view and drops what is older than `age_updates` updates.
	pub fn push(
		&mut self,
		moment: ViewMoment,
		age_updates: usize,
	) {
		self.moments.push_back(moment);
		while self.moments.len() > age_updates + 1 {
			self.moments.pop_front();
		}
	}

	/// The view of the update `updates_ago` before the newest, or the oldest there is while the history is shorter (the first updates after
	/// the start). `None` before any update.
	pub fn before(
		&self,
		updates_ago: usize,
	) -> Option<ViewMoment> {
		let newest = self.moments.len().checked_sub(1)?;
		self.moments.get(newest.saturating_sub(updates_ago)).copied()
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
	fn vs1_b_the_view_is_the_one_of_the_updates_before_and_the_oldest_while_the_history_is_short() {
		let mut history = ViewHistory::default();
		assert_eq!(history.before(5), None);
		for number in 0..20 {
			history.push(moment(number), 5);
			assert_eq!(
				history.before(5),
				Some(moment(number.saturating_sub(5))),
				"update {number}"
			);
		}
		assert_eq!(history.before(0), Some(moment(19)));
	}

	#[test]
	fn vs1_b_a_step_of_the_look_vector_is_seen_by_a_renewal_5_updates_after_it() {
		let mut history = ViewHistory::default();
		let mut seen_by_a_renewal = Vec::new();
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
				5,
			);
			seen_by_a_renewal.push(history.before(5).expect("a view").axis);
		}
		let first_south = seen_by_a_renewal.iter().position(|axis| *axis == LookDirection::SOUTH);
		assert_eq!(first_south, Some(3 + 5));
	}
}
