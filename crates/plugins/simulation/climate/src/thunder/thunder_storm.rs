//! The thunder storm (`getThunderStorm()`, spec weather WP21): the clouds of the running storm stages.

use pz_core::WorldRng;

use super::thunder_cloud::{CloudSetup, ThunderCloud};
use super::thunder_event::ThunderEvent;
use super::thunder_world::{CloudPoint, ThunderWorld};

/// At most this many clouds run at once.
const MAX_CLOUDS: usize = 3;
/// The cloud's radius is this many units for each unit of front strength (a tropical storm's is fixed).
const STORM_RADIUS_PER_STRENGTH: f32 = 8_000.0;
const TROPICAL_RADIUS: f32 = 15_000.0;
/// The thunder ratio of a storm cloud per unit of strength, and the tropical storm's.
const STORM_THUNDER_RATIO_PER_STRENGTH: f32 = 0.6;
const TROPICAL_THUNDER_RATIO: f32 = 0.8;
/// A storm with a front stronger than this aims its first cloud at a player.
const AIM_AT_PLAYER_ABOVE_STRENGTH: f32 = 0.7;
/// A cloud's direction is the front wind's angle plus or minus this many degrees.
const ANGLE_SPREAD_DEGREES: f32 = 10.0;
/// A cloud's line starts and ends this far beyond half the map's diagonal, drawn from this range.
const OVERSHOOT_UNITS: (f32, f32) = (1_500.0, 7_500.0);
/// Without a random aim the cloud is aimed inside the central three fifths of the map.
const CENTRAL_SHARE: f32 = 0.6;

/// What starts a cloud.
#[derive(Debug, Clone, Copy)]
pub struct StormStart {
	pub tropical: bool,
	pub front_strength: f32,
	pub wind_angle_degrees: f32,
	pub start_age_hours: f64,
	pub stage_hours: f64,
}

/// The storm's clouds.
#[derive(Debug, Clone)]
pub struct ThunderStorm {
	clouds: Vec<ThunderCloud>,
	rng: WorldRng,
}

impl ThunderStorm {
	pub fn new(seed: u64) -> ThunderStorm {
		ThunderStorm {
			clouds: Vec::new(),
			rng: WorldRng::from_seed(seed),
		}
	}

	pub fn clouds(&self) -> &[ThunderCloud] {
		&self.clouds
	}

	/// Whether a cloud runs (`HasActiveThunderClouds`).
	pub fn has_active_clouds(&self) -> bool {
		self.clouds.iter().any(ThunderCloud::is_running)
	}

	/// Stops every cloud (`stopAllClouds`).
	pub fn stop_all(&mut self) {
		self.clouds.iter_mut().for_each(ThunderCloud::stop);
		self.clouds.clear();
	}

	/// A storm stage begins: one or two clouds for a storm, one for a tropical storm.
	pub fn start_clouds(
		&mut self,
		start: &StormStart,
		world: &ThunderWorld,
	) {
		let count = if start.tropical {
			1
		} else {
			1 + self.rng.below(2) as usize
		};
		for index in 0..count {
			let aim_at_player = index == 0
				&& (start.tropical || start.front_strength > AIM_AT_PLAYER_ABOVE_STRENGTH);
			let aim = if aim_at_player {
				self.player_point(world).unwrap_or_else(|| self.random_point(world, true))
			} else {
				self.random_point(world, index == 0)
			};
			self.start_cloud(start, world, aim);
		}
	}

	fn start_cloud(
		&mut self,
		start: &StormStart,
		world: &ThunderWorld,
		aim: CloudPoint,
	) {
		self.clouds.retain(ThunderCloud::is_running);
		if self.clouds.len() >= MAX_CLOUDS {
			return;
		}
		let spread = (self.rng.unit_f64() as f32 * 2.0 - 1.0) * ANGLE_SPREAD_DEGREES;
		let angle = start.wind_angle_degrees + spread;
		let (sin, cos) = angle.to_radians().sin_cos();
		let reach = |rng: &mut WorldRng| {
			world.half_diagonal()
				+ OVERSHOOT_UNITS.0
				+ rng.unit_f64() as f32 * (OVERSHOOT_UNITS.1 - OVERSHOOT_UNITS.0)
		};
		let behind = reach(&mut self.rng);
		let beyond = reach(&mut self.rng);
		let (radius, strength, ratio) = if start.tropical {
			(TROPICAL_RADIUS, 1.0, TROPICAL_THUNDER_RATIO)
		} else {
			(
				STORM_RADIUS_PER_STRENGTH * start.front_strength,
				start.front_strength,
				STORM_THUNDER_RATIO_PER_STRENGTH * start.front_strength,
			)
		};
		let setup = CloudSetup {
			start: CloudPoint {
				x: aim.x - cos * behind,
				y: aim.y - sin * behind,
			},
			end: CloudPoint {
				x: aim.x + cos * beyond,
				y: aim.y + sin * beyond,
			},
			radius,
			strength,
			thunder_ratio: ratio,
			start_age_hours: start.start_age_hours,
			end_age_hours: start.start_age_hours + start.stage_hours,
			angle_degrees: angle,
		};
		self.clouds.push(ThunderCloud::start(setup, &mut self.rng));
	}

	fn player_point(
		&mut self,
		world: &ThunderWorld,
	) -> Option<CloudPoint> {
		if world.players.is_empty() {
			return None;
		}
		let pick = self.rng.below(world.players.len() as u64) as usize;
		world.players.get(pick).copied()
	}

	/// A point on the map: inside its central three fifths when `central`, else anywhere on it.
	fn random_point(
		&mut self,
		world: &ThunderWorld,
		central: bool,
	) -> CloudPoint {
		let share = if central {
			CENTRAL_SHARE
		} else {
			1.0
		};
		let mut axis = |low: f32, high: f32| {
			let span = (high - low) * share;
			let start = low + (high - low - span) / 2.0;
			start + self.rng.unit_f64() as f32 * span
		};
		CloudPoint {
			x: axis(world.map_min.x, world.map_max.x),
			y: axis(world.map_min.y, world.map_max.y),
		}
	}

	/// One update of the game world: every running cloud moves and may strike. `seconds` is the update's game time at speed 1.
	pub fn update(
		&mut self,
		age_hours: f64,
		seconds: f32,
	) -> Vec<ThunderEvent> {
		let rng = &mut self.rng;
		let events: Vec<ThunderEvent> = self
			.clouds
			.iter_mut()
			.flat_map(|cloud| cloud.update(age_hours, seconds, rng))
			.collect();
		self.clouds.retain(ThunderCloud::is_running);
		events
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn world() -> ThunderWorld {
		ThunderWorld {
			map_min: CloudPoint {
				x: -40_000.0,
				y: -20_000.0,
			},
			map_max: CloudPoint {
				x: 40_000.0,
				y: 20_000.0,
			},
			players: vec![CloudPoint {
				x: 100.0,
				y: 200.0,
			}],
		}
	}

	fn storm_of(strength: f32) -> StormStart {
		StormStart {
			tropical: false,
			front_strength: strength,
			wind_angle_degrees: 0.0,
			start_age_hours: 0.0,
			stage_hours: 1_000.0,
		}
	}

	#[test]
	fn a_strong_storm_aims_its_first_cloud_at_a_player_and_has_one_or_two_clouds() {
		let mut counts = [0, 0];
		for seed in 0..200 {
			let mut storm = ThunderStorm::new(seed);
			storm.start_clouds(&storm_of(0.95), &world());
			counts[storm.clouds().len() - 1] += 1;
			let first = &storm.clouds()[0];
			assert_eq!(first.radius(), 8_000.0 * 0.95);
		}
		assert!(counts[0] > 60 && counts[1] > 60, "{counts:?}");
	}

	#[test]
	fn the_spacing_of_strikes_and_the_shares_match_the_measured_storm() {
		let mut storm = ThunderStorm::new(11);
		storm.start_clouds(
			&storm_of(0.95),
			&ThunderWorld {
				players: Vec::new(),
				..world()
			},
		);
		let cloud_count = storm.clouds().len();
		let (mut events, mut strikes, mut rumbles_with_strike) = (0, 0, 0);
		let mut gaps = Vec::new();
		let mut last_time = 0.0_f32;
		let seconds = 0.1_f32;
		let mut age = 0.0_f64;
		for step in 0..200_000 {
			age += f64::from(seconds) / 3600.0;
			for event in storm.update(age, seconds) {
				events += 1;
				if cloud_count == 1 {
					gaps.push(step as f32 * seconds - last_time);
					last_time = step as f32 * seconds;
				}
				strikes += usize::from(event.strike);
				rumbles_with_strike += usize::from(event.strike && event.rumble);
			}
		}
		let strike_share = strikes as f64 / events as f64;
		assert!((strike_share - 0.57).abs() < 0.03, "strike share {strike_share}");
		let rumble_share = rumbles_with_strike as f64 / strikes as f64;
		assert!((rumble_share - 0.6).abs() < 0.04, "rumble share {rumble_share}");
		if cloud_count == 1 {
			let mean = gaps.iter().sum::<f32>() / gaps.len() as f32;
			assert!((mean - 2.825).abs() < 0.1, "mean gap {mean}");
			assert!(gaps.iter().all(|gap| *gap > 0.6 && *gap < 5.2));
		}
	}

	#[test]
	fn at_most_three_clouds_run_at_once() {
		let mut storm = ThunderStorm::new(3);
		for _ in 0..5 {
			storm.start_clouds(&storm_of(0.9), &world());
		}
		assert!(storm.clouds().len() <= 3);
	}

	#[test]
	fn a_cloud_ends_when_the_world_age_passes_its_end() {
		let mut storm = ThunderStorm::new(5);
		let mut start = storm_of(0.9);
		start.stage_hours = 1.0;
		storm.start_clouds(&start, &world());
		storm.update(2.0, 0.1);
		assert!(!storm.has_active_clouds());
	}
}
