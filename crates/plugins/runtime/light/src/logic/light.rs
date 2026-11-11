//! A light colour as a square carries it: three bytes.

/// The most a channel holds.
const FULL_CHANNEL: u8 = u8::MAX;

/// The colour of the light on a square or at a corner of a square: red, green and blue as whole bytes (`lighting.md` Li8: a byte is the
/// floor of 255 times the fraction). Black is no light and draws black; full white draws a picture unchanged (Li1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Light {
	pub red: u8,
	pub green: u8,
	pub blue: u8,
}

impl Light {
	pub const BLACK: Light = Light::grey(0);
	pub const FULL: Light = Light::grey(FULL_CHANNEL);

	pub const fn new(
		red: u8,
		green: u8,
		blue: u8,
	) -> Light {
		Light {
			red,
			green,
			blue,
		}
	}

	/// The same level in every channel.
	pub const fn grey(level: u8) -> Light {
		Light::new(level, level, level)
	}

	/// The channels as fractions of full light, 0 to 1.
	pub fn fractions(self) -> [f32; 3] {
		[self.red, self.green, self.blue]
			.map(|channel| f32::from(channel) / f32::from(FULL_CHANNEL))
	}

	/// The light of `fractions` (0 to 1 per channel, held to that range), each channel the floor of 255 times its fraction.
	pub fn from_fractions(fractions: [f32; 3]) -> Light {
		let byte =
			|fraction: f32| (fraction.clamp(0.0, 1.0) * f32::from(FULL_CHANNEL)).floor() as u8;
		let [red, green, blue] = fractions.map(byte);
		Light::new(red, green, blue)
	}

	pub fn is_black(self) -> bool {
		self == Light::BLACK
	}

	/// Per channel the larger of the two: a source and the ground light do not add, each channel takes the largest (`lighting.md` Li9).
	pub fn brightest_of(
		self,
		other: Light,
	) -> Light {
		Light::new(self.red.max(other.red), self.green.max(other.green), self.blue.max(other.blue))
	}

	/// The light with `bytes` taken off every channel, none going below zero.
	pub fn minus(
		self,
		bytes: u8,
	) -> Light {
		Light::new(
			self.red.saturating_sub(bytes),
			self.green.saturating_sub(bytes),
			self.blue.saturating_sub(bytes),
		)
	}

	/// The channels times `numerator / denominator`, each the floor of the product (a half of 255 reads 127, two thirds read 170).
	pub fn scaled(
		self,
		numerator: u32,
		denominator: u32,
	) -> Light {
		let channel = |level: u8| {
			(u32::from(level) * numerator / denominator).min(u32::from(FULL_CHANNEL)) as u8
		};
		Light::new(channel(self.red), channel(self.green), channel(self.blue))
	}

	/// The channels in the order a vertex holds them for the picture: `0x00BBGGRR`, red in the low byte.
	pub fn packed_red_low(self) -> u32 {
		u32::from(self.red) | u32::from(self.green) << 8 | u32::from(self.blue) << 16
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_third_of_a_light_floors_each_channel() {
		assert_eq!(Light::grey(255).scaled(1, 3), Light::grey(85));
		assert_eq!(Light::new(255, 127, 3).scaled(2, 3), Light::new(170, 84, 2));
	}

	#[test]
	fn the_edge_fractions_of_the_stock_give_the_bytes_it_reads() {
		let ground = Light::grey(255);
		let bytes = [(1, 2, 127), (2, 3, 170), (3, 4, 191), (4, 5, 204)];
		for (seen, parts, byte) in bytes {
			assert_eq!(ground.scaled(seen, parts), Light::grey(byte), "{seen} of {parts}");
		}
		assert_eq!(
			Light::grey(184).scaled(2, 3),
			Light::grey(122),
			"lighting.md Li9: 122 beside the ground 184"
		);
		assert_eq!(Light::grey(184).scaled(1, 2), Light::grey(92));
	}

	#[test]
	fn two_lights_do_not_add_each_channel_takes_the_larger() {
		let ground = Light::new(100, 200, 50);
		let lamp = Light::new(150, 120, 50);
		assert_eq!(ground.brightest_of(lamp), Light::new(150, 200, 50));
	}

	#[test]
	fn minus_stops_at_black() {
		assert_eq!(Light::new(20, 10, 0).minus(16), Light::new(4, 0, 0));
	}

	#[test]
	fn fractions_floor_to_bytes_and_hold_to_the_range() {
		assert_eq!(Light::from_fractions([1.0 / 3.0, 2.0, -1.0]), Light::new(85, 255, 0));
		assert_eq!(Light::new(255, 0, 51).fractions(), [1.0, 0.0, 0.2]);
	}

	#[test]
	fn packing_puts_red_in_the_low_byte() {
		assert_eq!(Light::new(1, 2, 3).packed_red_low(), 0x0003_0201);
	}
}
