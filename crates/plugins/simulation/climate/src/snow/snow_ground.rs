//! The snow strength of the ground (spec weather WP19, M: run `w3_snow_a`): it grows with the hour's largest snowfall and falls with the hour's
//! melt, in the rules of one game hour.

/// The snow strength runs from 0 to this.
const MAX_STRENGTH: f32 = 10.0;
/// The strength at which the ground is fully covered: above it the fraction is 1.
const FULL_COVER_STRENGTH: f32 = 7.5;
/// The fraction held while snow is forced (endless snow, the force switch).
const FORCED_FRACTION: f32 = 0.7;
/// The target of the cell is this many per cent of the fraction.
const TARGET_PERCENT: f32 = 100.0;
/// A melt term of the temperature: degrees over this, plus a daylight share of it.
const MELT_PER_DEGREE: f32 = 0.1;
const MELT_NIGHT_SHARE: f32 = 0.2;
const MELT_DAYLIGHT_SHARE: f32 = 0.8;
/// The winter sprites of the erosion come on above this fraction.
const WINTER_SPRITES_ABOVE_FRACTION: f32 = 0.2;

/// What one climate tick tells the snow.
#[derive(Debug, Clone, Copy)]
pub struct SnowTick {
	/// The precipitation intensity (final).
	pub precipitation: f32,
	pub is_snow: bool,
	/// The final temperature in degrees.
	pub temperature: f32,
	/// The final daylight strength.
	pub daylight: f32,
}

/// The snow of the world.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SnowGround {
	strength: f32,
	fraction: f32,
	hour_snowfall: f32,
	hour_melt: f32,
	target: i32,
	winter_sprites: bool,
	forced: bool,
}

impl SnowGround {
	/// A ground with this snow strength (a loaded game; the fraction and target follow).
	pub fn with_strength(strength: f32) -> SnowGround {
		let mut ground = SnowGround {
			strength: strength.clamp(0.0, MAX_STRENGTH),
			..SnowGround::default()
		};
		ground.refresh_fraction();
		ground
	}

	/// The snow strength, 0 to 10 (`getSnowStrength`).
	pub fn strength(&self) -> f32 {
		self.strength
	}

	/// How much of the ground is covered, 0 to 1 (`getSnowFracNow`).
	pub fn fraction(&self) -> f32 {
		self.fraction
	}

	/// The cell's snow target, 0 to 100.
	pub fn target(&self) -> i32 {
		self.target
	}

	/// Whether the erosion shows its winter sprites.
	pub fn winter_sprites(&self) -> bool {
		self.winter_sprites
	}

	/// Holds the fraction at 0.7 (endless snow, the force switch) or lets it follow the strength again.
	pub fn set_forced(
		&mut self,
		forced: bool,
	) {
		self.forced = forced;
		self.refresh_fraction();
	}

	pub fn is_forced(&self) -> bool {
		self.forced
	}

	/// A tick that is not the hour's first: the hour's largest snowfall and melt, and every rain added to the melt.
	pub fn accumulate(
		&mut self,
		tick: &SnowTick,
	) {
		if tick.is_snow && tick.precipitation > self.hour_snowfall {
			self.hour_snowfall = tick.precipitation;
		}
		if tick.temperature > 0.0 {
			let term = tick.temperature * MELT_PER_DEGREE;
			let melt = term * (MELT_NIGHT_SHARE + MELT_DAYLIGHT_SHARE * tick.daylight);
			if melt > self.hour_melt {
				self.hour_melt = melt;
			}
		}
		if tick.precipitation > 0.0 && !tick.is_snow {
			self.hour_melt += tick.precipitation;
		}
	}

	/// The hour's first tick: the hour's snow and melt change the strength, the fraction and the cell's target follow, and the hour starts over.
	pub fn close_hour(
		&mut self,
		is_winter: bool,
	) {
		if !self.forced {
			self.strength =
				(self.strength + self.hour_snowfall - self.hour_melt).clamp(0.0, MAX_STRENGTH);
		}
		self.refresh_fraction();
		self.winter_sprites = is_winter && self.fraction > WINTER_SPRITES_ABOVE_FRACTION;
		self.hour_snowfall = 0.0;
		self.hour_melt = 0.0;
	}

	fn refresh_fraction(&mut self) {
		self.fraction = if self.forced {
			FORCED_FRACTION
		} else if self.strength > FULL_COVER_STRENGTH {
			1.0
		} else {
			self.strength / FULL_COVER_STRENGTH
		};
		self.target = (TARGET_PERCENT * self.fraction) as i32;
	}

	/// The strength the hour's snowfall and melt would give, as a pure rule: the checker's form.
	pub fn strength_after_hour(
		strength: f32,
		snowfall: f32,
		melt: f32,
	) -> f32 {
		(strength + snowfall - melt).clamp(0.0, MAX_STRENGTH)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn snowing(intensity: f32) -> SnowTick {
		SnowTick {
			precipitation: intensity,
			is_snow: true,
			temperature: -5.0,
			daylight: 0.5,
		}
	}

	#[test]
	fn the_hours_largest_snowfall_is_added_when_the_hour_closes() {
		let mut ground = SnowGround::default();
		for intensity in [0.2, 0.5, 0.3] {
			ground.accumulate(&snowing(intensity));
		}
		ground.close_hour(true);
		assert_eq!(ground.strength(), 0.5);
		assert!((ground.fraction() - 0.5 / 7.5).abs() < 1e-6);
		assert_eq!(ground.target(), 6);
	}

	#[test]
	fn an_hour_of_rain_ends_the_snow() {
		let mut ground = SnowGround::default();
		ground.accumulate(&snowing(1.0));
		ground.close_hour(true);
		assert_eq!(ground.strength(), 1.0);
		let rain = SnowTick {
			precipitation: 0.3,
			is_snow: false,
			temperature: 5.0,
			daylight: 0.5,
		};
		for _ in 0..59 {
			ground.accumulate(&rain);
		}
		ground.close_hour(true);
		assert_eq!(ground.strength(), 0.0);
	}

	#[test]
	fn a_warm_hour_melts_by_the_temperature_term() {
		let mut ground = SnowGround::default();
		ground.accumulate(&snowing(2.0));
		ground.close_hour(true);
		let warm = SnowTick {
			precipitation: 0.0,
			is_snow: false,
			temperature: 10.0,
			daylight: 1.0,
		};
		ground.accumulate(&warm);
		ground.close_hour(true);
		assert!((ground.strength() - 1.0).abs() < 1e-6);
	}

	#[test]
	fn forced_snow_holds_the_fraction_at_seven_tenths() {
		let mut ground = SnowGround::default();
		ground.set_forced(true);
		ground.close_hour(true);
		assert_eq!((ground.fraction(), ground.target()), (0.7, 70));
		ground.set_forced(false);
		assert_eq!(ground.fraction(), 0.0);
	}

	#[test]
	fn the_ground_is_fully_covered_above_seven_and_a_half() {
		let mut ground = SnowGround::default();
		for _ in 0..9 {
			ground.accumulate(&snowing(1.0));
			ground.close_hour(true);
		}
		assert_eq!(ground.strength(), 9.0);
		assert_eq!(ground.fraction(), 1.0);
		assert!(ground.winter_sprites());
	}
}
