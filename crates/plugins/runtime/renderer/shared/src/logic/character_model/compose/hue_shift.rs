//! The hue rotation of a garment. spec: render.models.materials.001 MM12 (the hue arithmetic is that of the install's `util/hueShift.glsl` and
//! `util/math.glsl`).

/// The smallest value added to a divisor so a grey texel does not divide by zero.
const EPSILON: f32 = 1.0e-10;

/// RGB to hue, saturation and value, hue in 0 to 1.
pub fn rgb_to_hsv(rgb: [f32; 3]) -> [f32; 3] {
	let [r, g, b] = rgb;
	let (p_x, p_y, p_z, p_w) = if g >= b {
		(g, b, 0.0, -1.0 / 3.0)
	} else {
		(b, g, -1.0, 2.0 / 3.0)
	};
	let (q_x, q_y, q_z, q_w) = if r >= p_x {
		(r, p_y, p_z, p_x)
	} else {
		(p_x, p_y, p_w, r)
	};
	let d = q_x - q_w.min(q_y);
	[(q_z + (q_w - q_y) / (6.0 * d + EPSILON)).abs(), d / (q_x + EPSILON), q_x]
}

/// Hue, saturation and value to RGB.
pub fn hsv_to_rgb(hsv: [f32; 3]) -> [f32; 3] {
	let [hue, saturation, value] = hsv;
	let channel = |offset: f32| {
		let fract = (hue + offset) - (hue + offset).floor();
		let p = (fract * 6.0 - 3.0).abs();
		value * (1.0 + ((p - 1.0).clamp(0.0, 1.0) - 1.0) * saturation)
	};
	[channel(1.0), channel(2.0 / 3.0), channel(1.0 / 3.0)]
}

/// Adds `amount` to the hue and wraps it into -1 to 1 by steps of 2, as the shader does; the colour comes back through RGB.
pub fn hue_shift(
	rgb: [f32; 3],
	amount: f32,
) -> [f32; 3] {
	let mut hsv = rgb_to_hsv(rgb);
	hsv[0] += amount;
	while hsv[0] > 1.0 {
		hsv[0] -= 2.0;
	}
	while hsv[0] < -1.0 {
		hsv[0] += 2.0;
	}
	hsv_to_rgb(hsv)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn near(
		a: [f32; 3],
		b: [f32; 3],
	) -> bool {
		(0..3).all(|i| (a[i] - b[i]).abs() < 1e-3)
	}

	#[test]
	fn the_primary_colours_have_the_hues_of_the_wheel() {
		assert!(near(rgb_to_hsv([1.0, 0.0, 0.0]), [0.0, 1.0, 1.0]));
		assert!(near(rgb_to_hsv([0.0, 1.0, 0.0]), [1.0 / 3.0, 1.0, 1.0]));
		assert!(near(rgb_to_hsv([0.0, 0.0, 1.0]), [2.0 / 3.0, 1.0, 1.0]));
	}

	#[test]
	fn hsv_and_rgb_round_trip() {
		for rgb in [[0.2, 0.5, 0.7], [0.9, 0.1, 0.3], [0.4, 0.4, 0.4], [1.0, 1.0, 0.0]] {
			assert!(near(hsv_to_rgb(rgb_to_hsv(rgb)), rgb), "{rgb:?}");
		}
	}

	#[test]
	fn no_shift_keeps_the_colour_and_a_third_of_the_wheel_turns_red_to_green() {
		let colour = [0.8, 0.3, 0.2];
		assert!(near(hue_shift(colour, 0.0), colour));
		assert!(near(hue_shift([1.0, 0.0, 0.0], 1.0 / 3.0), [0.0, 1.0, 0.0]));
		// the hue wraps by two, so a shift of 2 is none
		assert!(near(hue_shift(colour, 2.0), colour));
	}
}
