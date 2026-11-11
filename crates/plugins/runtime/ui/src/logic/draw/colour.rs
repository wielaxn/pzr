//! Colour as the draw calls turn it into bytes (spec/ui/drawing.md D7, D8).

use crate::types::tint::Tint;

/// One channel as a byte: limited to 0 to 1, multiplied by 255 and **truncated**, not rounded (D8): alpha 0.5 is 127, 0.1 is 25, 0.999 is 254
/// and only exactly 1.0 gives 255. The product is a 32-bit float, as the engine's.
pub fn channel_byte(value: f64) -> u8 {
	let limited = (value as f32).clamp(0.0, 1.0);
	(limited * 255.0) as u8
}

/// The four bytes of a tint, or none when its alpha is exactly 0: a quad with alpha 0 is dropped at the time of the call (D7).
pub fn colour_bytes(tint: Tint) -> Option<[u8; 4]> {
	if tint.alpha == 0.0 {
		return None;
	}
	Some([
		channel_byte(tint.red),
		channel_byte(tint.green),
		channel_byte(tint.blue),
		channel_byte(tint.alpha),
	])
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The values of the oracle's probe B_alpha_blend (spec/ui/drawing.md "Oracle confirmation", D8).
	#[test]
	fn the_bytes_are_truncated_like_the_oracles() {
		let values = [0.0, 0.1, 0.2, 0.25, 0.3, 0.5, 0.7, 0.9, 0.999, 1.0, 1.5, -0.5];
		let bytes = [0, 25, 51, 63, 76, 127, 178, 229, 254, 255, 255, 0];
		for (value, byte) in values.iter().zip(bytes) {
			assert_eq!(channel_byte(*value), byte, "channel {value}");
		}
	}

	#[test]
	fn an_alpha_of_exactly_zero_draws_nothing() {
		assert_eq!(colour_bytes(Tint::new(1.0, 1.0, 1.0, 0.0)), None);
		assert_eq!(colour_bytes(Tint::new(1.0, 0.0, 0.5, 0.001)), Some([255, 0, 127, 0]));
	}
}
