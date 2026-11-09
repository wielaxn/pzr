//! Where the player stands and walks: a straight line at walking speed to a target, with the facing and moving
//! flags the player update carries (spec packets-first-set P1.1; numbers from capture cap12 as the bot uses them).

use std::f64::consts::FRAC_PI_4;

use crate::logic::client_session::report::PlayerReport;

/// Walking speed in tiles per second: the mean over the walking packets of cap12 (1.5 to 2.0).
pub const WALK_SPEED_TILES_PER_SECOND: f64 = 1.6;
/// The facing angle takes the eight compass values, multiples of a quarter pi (cap12: +-0.785, +-2.356).
const FACING_STEP: f64 = FRAC_PI_4;
/// Facing before the first move (south-east on the screen, 0.785 in cap12).
const INITIAL_FACING: f64 = FRAC_PI_4;
/// Targets closer than this need no step.
const ARRIVED_DISTANCE: f64 = 1e-9;

/// A change of the walking state that must be announced with a state packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveChange {
	/// The player started walking.
	Started,
	/// The player stopped.
	Stopped,
}

/// The player's position and walking state.
#[derive(Debug, Clone)]
pub struct Movement {
	/// Tile x.
	pub x: f64,
	/// Tile y.
	pub y: f64,
	/// Floor.
	pub z: f64,
	/// Facing angle in radians.
	pub facing: f64,
	/// Direction of travel in radians while walking.
	pub move_direction: f64,
	/// True while walking.
	pub moving: bool,
	target: Option<(f64, f64)>,
	speed: f64,
	/// The host's own report of the player: while there is one the player does not walk itself.
	pub reported: Option<PlayerReport>,
}

impl Movement {
	/// Standing at a position.
	pub fn at(
		x: f64,
		y: f64,
		z: f64,
		speed_tiles_per_second: f64,
	) -> Self {
		Self {
			x,
			y,
			z,
			facing: INITIAL_FACING,
			move_direction: 0.0,
			moving: false,
			target: None,
			speed: speed_tiles_per_second,
			reported: None,
		}
	}

	/// Takes the place and movement the host simulated. Returns the change of walking state, if any.
	pub fn place(
		&mut self,
		report: PlayerReport,
	) -> Option<MoveChange> {
		self.target = None;
		(self.x, self.y, self.z) = (report.x, report.y, report.z);
		self.facing = report.facing;
		if report.moving {
			self.move_direction = report.move_direction;
		}
		self.reported = Some(report);
		self.set_moving(report.moving)
	}

	/// Starts walking to a tile position.
	pub fn walk_to(
		&mut self,
		x: f64,
		y: f64,
	) {
		self.target = Some((x, y));
	}

	/// Sets how fast the player walks from now on, in tiles per second (the client changes gait while it walks).
	pub fn set_speed(
		&mut self,
		speed_tiles_per_second: f64,
	) {
		self.speed = speed_tiles_per_second;
	}

	/// Stops where the player is.
	pub fn stand(&mut self) {
		self.target = None;
	}

	/// The target, while walking toward one.
	pub fn target(&self) -> Option<(f64, f64)> {
		self.target
	}

	/// Walks for `seconds`. Returns the change of walking state, if any.
	pub fn advance(
		&mut self,
		seconds: f64,
	) -> Option<MoveChange> {
		if self.reported.is_some() {
			return None;
		}
		let Some((target_x, target_y)) = self.target else {
			return self.set_moving(false);
		};
		let (dx, dy) = (target_x - self.x, target_y - self.y);
		let distance = dx.hypot(dy);
		if distance < ARRIVED_DISTANCE {
			self.target = None;
			return self.set_moving(false);
		}
		let reach = self.speed * seconds;
		if distance <= reach {
			(self.x, self.y) = (target_x, target_y);
			self.target = None;
			return self.set_moving(false);
		}
		self.move_direction = dy.atan2(dx);
		self.facing = (self.move_direction / FACING_STEP).round() * FACING_STEP;
		self.x += dx / distance * reach;
		self.y += dy / distance * reach;
		self.set_moving(true)
	}

	fn set_moving(
		&mut self,
		moving: bool,
	) -> Option<MoveChange> {
		if moving == self.moving {
			return None;
		}
		self.moving = moving;
		Some(if moving {
			MoveChange::Started
		} else {
			MoveChange::Stopped
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn walking_covers_the_speed_times_the_time_and_stops_at_the_target() {
		let mut player = Movement::at(0.0, 0.0, 0.0, 2.0);
		player.walk_to(3.0, 0.0);
		assert_eq!(player.advance(1.0), Some(MoveChange::Started));
		assert!((player.x - 2.0).abs() < 1e-9);
		assert_eq!(player.advance(1.0), Some(MoveChange::Stopped));
		assert_eq!((player.x, player.y), (3.0, 0.0));
		assert_eq!(player.advance(1.0), None);
	}

	#[test]
	fn facing_snaps_to_eight_directions() {
		let mut player = Movement::at(0.0, 0.0, 0.0, 1.0);
		player.walk_to(10.0, 1.0);
		player.advance(0.5);
		assert!((player.facing - 0.0).abs() < 1e-9, "east is 0 and not the exact bearing");
	}

	#[test]
	fn standing_cancels_the_walk() {
		let mut player = Movement::at(0.0, 0.0, 0.0, 1.0);
		player.walk_to(10.0, 0.0);
		player.advance(1.0);
		player.stand();
		assert_eq!(player.advance(1.0), Some(MoveChange::Stopped));
		assert!(player.x < 2.0);
	}
}
