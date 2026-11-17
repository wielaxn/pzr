//! A thunder cloud (spec weather WP21, M: run `w2s`, two clouds, 111 events): it crosses the map in a storm stage and, every few seconds, strikes
//! or rumbles somewhere under it.

use pz_core::WorldRng;

use super::thunder_event::ThunderEvent;
use super::thunder_world::CloudPoint;

/// The seconds to the next strike: a draw from this range for a cloud of strength 1, shortened by a stronger cloud (WP21).
const STRIKE_WAIT_BASE_SECONDS: (f32, f32) = (3.5, 24.0);
const STRIKE_WAIT_STRENGTH_SHORTENING: (f32, f32) = (3.0, 20.0);
/// A strike lands within a square around the cloud: its half-width is a share of half the cloud's radius, drawn from these (probability, share).
const STRIKE_WIDTHS: [(f64, f32); 3] = [(0.6, 1.0 / 3.0), (0.3, 0.75), (0.1, 1.0)];
const RUMBLE_WITH_STRIKE_CHANCE: f64 = 0.6;

/// The numbers a cloud is made with.
#[derive(Debug, Clone, Copy)]
pub struct CloudSetup {
	pub start: CloudPoint,
	pub end: CloudPoint,
	pub radius: f32,
	pub strength: f32,
	pub thunder_ratio: f32,
	pub start_age_hours: f64,
	pub end_age_hours: f64,
	pub angle_degrees: f32,
}

/// A running thunder cloud.
#[derive(Debug, Clone)]
pub struct ThunderCloud {
	setup: CloudSetup,
	position: CloudPoint,
	seconds_to_strike: f32,
	running: bool,
}

impl ThunderCloud {
	pub fn start(
		setup: CloudSetup,
		rng: &mut WorldRng,
	) -> ThunderCloud {
		let mut cloud = ThunderCloud {
			setup,
			position: setup.start,
			seconds_to_strike: 0.0,
			running: true,
		};
		cloud.seconds_to_strike = cloud.draw_wait(rng);
		cloud
	}

	pub fn is_running(&self) -> bool {
		self.running
	}

	pub fn stop(&mut self) {
		self.running = false;
	}

	pub fn position(&self) -> CloudPoint {
		self.position
	}

	pub fn radius(&self) -> f32 {
		self.setup.radius
	}

	pub fn strength(&self) -> f32 {
		self.setup.strength
	}

	pub fn angle_degrees(&self) -> f32 {
		self.setup.angle_degrees
	}

	/// The seconds to the next strike: uniform between the shortest and longest wait of the cloud's strength.
	fn draw_wait(
		&self,
		rng: &mut WorldRng,
	) -> f32 {
		let strength = self.setup.strength;
		let shortest = STRIKE_WAIT_BASE_SECONDS.0 - STRIKE_WAIT_STRENGTH_SHORTENING.0 * strength;
		let longest = STRIKE_WAIT_BASE_SECONDS.1 - STRIKE_WAIT_STRENGTH_SHORTENING.1 * strength;
		shortest + rng.unit_f64() as f32 * (longest - shortest)
	}

	/// Moves the cloud along its line for the world age, and answers the events of the update. `seconds` is the update's game time at speed 1.
	pub fn update(
		&mut self,
		age_hours: f64,
		seconds: f32,
		rng: &mut WorldRng,
	) -> Vec<ThunderEvent> {
		if !self.running {
			return Vec::new();
		}
		if age_hours > self.setup.end_age_hours {
			self.running = false;
			return Vec::new();
		}
		self.move_to(age_hours);
		self.seconds_to_strike -= seconds;
		if self.seconds_to_strike > 0.0 {
			return Vec::new();
		}
		self.seconds_to_strike = self.draw_wait(rng);
		vec![self.strike_or_rumble(rng)]
	}

	fn move_to(
		&mut self,
		age_hours: f64,
	) {
		let span = (self.setup.end_age_hours - self.setup.start_age_hours).max(f64::EPSILON);
		let share = ((age_hours - self.setup.start_age_hours) / span).clamp(0.0, 1.0) as f32;
		self.position = CloudPoint {
			x: self.setup.start.x + (self.setup.end.x - self.setup.start.x) * share,
			y: self.setup.start.y + (self.setup.end.y - self.setup.start.y) * share,
		};
	}

	/// A strike with the cloud's thunder ratio, otherwise a rumble alone; both land at a point in the strike square.
	fn strike_or_rumble(
		&self,
		rng: &mut WorldRng,
	) -> ThunderEvent {
		let half_width = self.draw_strike_half_width(rng);
		let x = self.position.x + (rng.unit_f64() as f32 * 2.0 - 1.0) * half_width;
		let y = self.position.y + (rng.unit_f64() as f32 * 2.0 - 1.0) * half_width;
		if rng.chance(f64::from(self.setup.thunder_ratio)) {
			ThunderEvent {
				x,
				y,
				strike: true,
				lightning: true,
				rumble: rng.chance(RUMBLE_WITH_STRIKE_CHANCE),
			}
		} else {
			ThunderEvent {
				x,
				y,
				strike: false,
				lightning: false,
				rumble: true,
			}
		}
	}

	fn draw_strike_half_width(
		&self,
		rng: &mut WorldRng,
	) -> f32 {
		let half_radius = self.setup.radius / 2.0;
		let draw = rng.unit_f64();
		let mut reached = 0.0;
		for (probability, share) in STRIKE_WIDTHS {
			reached += probability;
			if draw < reached {
				return half_radius * share;
			}
		}
		half_radius
	}
}
