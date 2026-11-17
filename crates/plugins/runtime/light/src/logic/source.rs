//! A light source: a colour, a radius and a square, and the light it gives each square round it (`spec/render/lighting-sources.md` LT1, LT2;
//! `lighting.md` Li8).

use super::light::Light;

/// LT2: the radius a source is held to.
pub const LONGEST_RADIUS: i32 = 20;
/// LT2: the colour of a source is doubled before it is held at full.
const COLOUR_DOUBLING: f32 = 2.0;
/// Li8: how much of the shorter offset counts in the distance (the octagon distance).
const SHORTER_OFFSET_WEIGHT: f32 = 0.414_213_57;
/// The most a colour byte of the data holds.
const FULL_BYTE: f32 = 255.0;

/// A plain light source on one square.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightSource {
	pub place: (i32, i32),
	/// The colour at the source, after the doubling and the hold at full (LT2), as whole bytes.
	bytes: [u8; 3],
	pub radius: i32,
}

impl LightSource {
	/// A source of a tile's light: the data gives the colour as three bytes and the radius in squares.
	pub fn of_tile(
		place: (i32, i32),
		bytes: [u8; 3],
		radius: i32,
	) -> LightSource {
		LightSource::of_colour(place, bytes.map(|byte| f32::from(byte) / FULL_BYTE), radius)
	}

	/// A source of a colour given as fractions of full: the colour is doubled and held at full (LT2).
	pub fn of_colour(
		place: (i32, i32),
		colour: [f32; 3],
		radius: i32,
	) -> LightSource {
		let doubled = colour.map(|channel| ((COLOUR_DOUBLING * channel).min(1.0) * FULL_BYTE).floor() as u8);
		LightSource {
			place,
			bytes: doubled,
			radius,
		}
	}

	/// A source that gives `light` at its own square, as it is (a lit room's colour, which is not doubled again).
	pub fn of_light(
		place: (i32, i32),
		light: Light,
		radius: i32,
	) -> LightSource {
		LightSource {
			place,
			bytes: [light.red, light.green, light.blue],
			radius,
		}
	}

	/// Whether the square is close enough to be lit at all.
	pub fn reaches(
		&self,
		square: (i32, i32),
	) -> bool {
		self.octagon_distance(square) < self.held_radius() as f32
			|| square == self.place
	}

	/// LT2: the radius, held at the longest.
	pub fn held_radius(&self) -> i32 {
		self.radius.min(LONGEST_RADIUS)
	}

	/// Li8: the larger offset in squares plus 0.41421357 times the smaller.
	pub fn octagon_distance(
		&self,
		square: (i32, i32),
	) -> f32 {
		let across = (square.0 - self.place.0).abs() as f32;
		let down = (square.1 - self.place.1).abs() as f32;
		across.max(down) + SHORTER_OFFSET_WEIGHT * across.min(down)
	}

	/// Li8, LT2: the light the source gives a square it reaches in a clear line: the doubled colour, held at full, made whole bytes, times one
	/// minus the distance over the radius, each byte floored again (scene r_lg_lampcol: 127 at the source reads 101 one square away). Its own square gets the colour whole, and radius 1 lights only that.
	pub fn light_at(
		&self,
		square: (i32, i32),
	) -> Light {
		if square == self.place {
			let [red, green, blue] = self.bytes;
			return Light::new(red, green, blue);
		}
		self.light_at_distance(self.octagon_distance(square))
	}

	/// The light of the source at a distance in squares along the way the light travelled: the colour times one minus the distance over the radius.
	pub fn light_at_distance(
		&self,
		distance: f32,
	) -> Light {
		let radius = self.held_radius() as f32;
		let strength = (1.0 - distance / radius).max(0.0);
		let [red, green, blue] = self.bytes.map(|byte| (f32::from(byte) * strength).floor() as u8);
		Light::new(red, green, blue)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn lamp(
		colour: [f32; 3],
		radius: i32,
	) -> LightSource {
		LightSource::of_colour((10, 10), colour, radius)
	}

	#[test]
	fn lt2_a_quarter_colour_is_doubled_and_falls_off_linearly() {
		// lighting-sources.md LT2, scene r_lg_lampcol: colour (0.25, 0.1, 0.4), radius 5: (127, 51, 204) at the source, (101, 40, 163) one square away.
		let source = lamp([0.25, 0.1, 0.4], 5);
		assert_eq!(source.light_at((10, 10)), Light::new(127, 51, 204));
		assert_eq!(source.light_at((11, 10)), Light::new(101, 40, 163));
		assert_eq!(lamp([0.5, 0.3, 0.9], 5).light_at((10, 10)), Light::new(255, 153, 255));
	}

	#[test]
	fn li8_a_diagonal_square_is_further_by_the_octagon_distance() {
		let source = lamp([0.5, 0.5, 0.5], 10);
		let across = source.octagon_distance((13, 10));
		let diagonal = source.octagon_distance((13, 13));
		assert_eq!(across, 3.0);
		assert!((diagonal - 3.0 * std::f32::consts::SQRT_2).abs() < 1e-5);
	}

	#[test]
	fn li8_radius_one_lights_only_its_own_square() {
		let source = lamp([0.5, 0.5, 0.5], 1);
		assert_eq!(source.light_at((10, 10)), Light::FULL);
		assert_eq!(source.light_at((11, 10)), Light::BLACK);
		assert!(!source.reaches((11, 10)));
	}

	#[test]
	fn lt2_a_radius_above_the_longest_is_held_to_it() {
		let source = lamp([0.5, 0.5, 0.5], 50);
		assert_eq!(source.held_radius(), 20);
		assert!(!source.reaches((31, 10)));
	}
}
