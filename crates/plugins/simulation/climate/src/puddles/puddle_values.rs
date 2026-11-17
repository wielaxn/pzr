//! The wet ground, the puddle size and the muddy puddles (spec weather WP20, M: run `w5_wet`, every rate to four digits): they rise with the rain
//! squared and fall by drying, once per update of the game world.

use super::puddle_float::PuddleFloat;

/// How fast the wet ground rises per update: rain squared times this, times the update multiplier.
const WETTING_PER_RAIN_SQUARED: f32 = 0.05;
/// The muddy value rises this many times as fast as the wet ground.
const MUD_RISE_FACTOR: f32 = 2.0;
/// The puddle size rises this share as fast as the wet ground, up to the cap.
const PUDDLE_RISE_SHARE: f32 = 0.01;
const PUDDLE_SIZE_CAP: f32 = 0.7;
/// Drying per update: the wet ground by the temperature, the muddy value flat, the puddle size once the ground is dry.
const DRYING_PER_DEGREE: f32 = 2e-5;
const MUD_DRYING: f32 = 2e-4;
const PUDDLE_DRYING: f32 = 2e-5;

/// The three values of the ground.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Puddles {
	wet_ground: PuddleFloat,
	puddle_size: PuddleFloat,
	muddy_puddles: PuddleFloat,
}

/// The puddle values by the id the scripts use (`IsoPuddles.FLOAT_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PuddleId {
	WetGround,
	PuddleSize,
	MuddyPuddles,
}

impl PuddleId {
	pub const ALL: [PuddleId; 3] =
		[PuddleId::WetGround, PuddleId::PuddleSize, PuddleId::MuddyPuddles];

	pub fn index(self) -> usize {
		self as usize
	}

	pub fn from_index(index: usize) -> Option<PuddleId> {
		PuddleId::ALL.get(index).copied()
	}
}

impl Puddles {
	pub fn float(
		&self,
		id: PuddleId,
	) -> &PuddleFloat {
		match id {
			PuddleId::WetGround => &self.wet_ground,
			PuddleId::PuddleSize => &self.puddle_size,
			PuddleId::MuddyPuddles => &self.muddy_puddles,
		}
	}

	pub fn float_mut(
		&mut self,
		id: PuddleId,
	) -> &mut PuddleFloat {
		match id {
			PuddleId::WetGround => &mut self.wet_ground,
			PuddleId::PuddleSize => &mut self.puddle_size,
			PuddleId::MuddyPuddles => &mut self.muddy_puddles,
		}
	}

	pub fn wet_ground(&self) -> f32 {
		self.wet_ground.final_value()
	}

	pub fn puddle_size(&self) -> f32 {
		self.puddle_size.final_value()
	}

	pub fn muddy_puddles(&self) -> f32 {
		self.muddy_puddles.final_value()
	}

	/// One update of the game world: `rain` is the rain intensity (snow counts 0), `multiplier` the thirty-frame multiplier of the update.
	pub fn update(
		&mut self,
		rain: f32,
		temperature: f32,
		multiplier: f32,
	) {
		let rise = rain * rain * WETTING_PER_RAIN_SQUARED * multiplier;
		let mut wet = self.wet_ground.internal();
		let mut size = self.puddle_size.internal();
		let mut mud = self.muddy_puddles.internal();
		wet += rise;
		mud += MUD_RISE_FACTOR * rise;
		size = (size + PUDDLE_RISE_SHARE * rise).min(PUDDLE_SIZE_CAP);
		if rise == 0.0 {
			// A temperature below 0 raises the wet ground here: the original's drying has that sign (a kept quirk, Q341).
			wet -= DRYING_PER_DEGREE * multiplier * temperature;
			mud -= MUD_DRYING * multiplier;
		}
		self.wet_ground.set_internal(wet);
		self.muddy_puddles.set_internal(mud);
		if self.wet_ground.internal() == 0.0 {
			size -= PUDDLE_DRYING * multiplier;
		}
		self.puddle_size.set_internal(size);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn rain_of_a_quarter_wets_the_ground_by_the_measured_step() {
		let mut puddles = Puddles::default();
		puddles.update(0.25, 20.0, 0.619);
		assert!((puddles.wet_ground() - 0.001934).abs() < 1e-5);
		assert!((puddles.muddy_puddles() - 0.003868).abs() < 1e-5);
	}

	#[test]
	fn the_puddle_size_rises_one_hundredth_as_fast_and_stops_at_the_cap() {
		let mut puddles = Puddles::default();
		puddles.update(0.5, 20.0, 0.619);
		assert!((puddles.puddle_size() - 7.74e-5).abs() < 1e-7);
		puddles.float_mut(PuddleId::PuddleSize).set_internal(0.7);
		puddles.update(1.0, 20.0, 0.619);
		assert_eq!(puddles.puddle_size(), 0.7);
	}

	#[test]
	fn dry_weather_dries_the_ground_by_the_temperature() {
		let mut puddles = Puddles::default();
		puddles.float_mut(PuddleId::WetGround).set_internal(0.5);
		puddles.float_mut(PuddleId::MuddyPuddles).set_internal(0.5);
		puddles.update(0.0, 26.3, 0.619);
		assert!((0.5 - puddles.wet_ground() - 3.26e-4).abs() < 1e-5);
		assert!((0.5 - puddles.muddy_puddles() - 1.24e-4).abs() < 1e-5);
	}

	#[test]
	fn freezing_weather_raises_the_wet_ground() {
		let mut puddles = Puddles::default();
		puddles.float_mut(PuddleId::WetGround).set_internal(0.5);
		puddles.update(0.0, -10.0, 1.0);
		assert!(puddles.wet_ground() > 0.5);
	}

	#[test]
	fn an_admin_value_replaces_the_value_the_readers_see() {
		let mut puddles = Puddles::default();
		puddles.float_mut(PuddleId::WetGround).set_admin_value(0.9);
		puddles.float_mut(PuddleId::WetGround).set_admin_enabled(true);
		assert_eq!(puddles.wet_ground(), 0.9);
	}
}
