//! The tint a highlighted object is drawn with: its picture is coloured by the highlight colour in place of the light of its square (spec
//! `spec/render/object-highlight.md` OH3 to OH5).
//!
//! The tinted colour of a sprite pixel `S` (0 to 1 a channel) for the highlight colour `H` is, per output channel `c`,
//! `T_c = S_c * (MIX_c . H) + (OFFSET_c + SHIFT_c . H) / 255`, and the pixel is `(1 - a) * S * light + a * T` for the colour's alpha `a`, cut to 0 to 1.
//! The light of the square does not enter `T` (measured: the same sprite on squares of light 0.94 and 0.81 shows the same pixel under a white tint).
//!
//! fitted: the nine `MIX` numbers and the twelve offset numbers are least-squares fits to the opaque pixels of four appliance and furniture sprites under
//! 29 colours and alphas (stock runs `ht_tint6`, `ht_tint7` of `tests/oracle/ui/probes/HL_tint2.lua` and `HL_tint3.lua`), with the constraints that a white
//! tint leaves the sprite unchanged. The mechanism behind the mixing of the channels (green leaks about a tenth into red and blue) and the offsets (a
//! tint darker than white takes about 19 of 255 away in proportion to how dark it is) is not known. Held out (the fit on the first run, the second
//! run's objects): the default colour 0.993 to 1.008 of the stock's mean pixel, the option colours 0.97 to 1.02, dark sprites up to 0.93 to 1.07.

use pz_world::HighlightLook;

use super::object_outline::ObjectOutline;

/// How a highlighted object is drawn: the tint of its sprites (the highlight colour and its strength; none when the strength is 0) and the outline round it, when it has one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectTint {
	/// Red, green and blue of the highlight colour, each 0 to 1.
	pub colour: [f32; 3],
	/// How much of the picture is the tinted colour, 0 to 1.
	pub strength: f32,
	/// The outline drawn round the object's silhouette (`spec/render/object-highlight.md` OH12, OH15).
	pub outline: Option<ObjectOutline>,
}

impl ObjectTint {
	/// The tint of a highlight colour given as red, green, blue and alpha.
	pub fn of_rgba(rgba: [f32; 4]) -> ObjectTint {
		ObjectTint {
			colour: [rgba[0], rgba[1], rgba[2]],
			strength: rgba[3],
			outline: None,
		}
	}

	/// The look of a highlighted or outlined object: its tint when it has one, and its outline when it has one. `behind_character` says the object lies
	/// behind the character the camera follows.
	pub fn of_look(
		look: &HighlightLook,
		behind_character: bool,
	) -> ObjectTint {
		let tint = look.tint.map_or_else(|| ObjectTint::of_rgba([0.0; 4]), ObjectTint::of_rgba);
		ObjectTint {
			outline: look
				.outline
				.map(|outline| ObjectOutline::of_look(&outline, behind_character)),
			..tint
		}
	}

	/// The same look with its tint taken off (the outline stays).
	pub fn without_tint(self) -> ObjectTint {
		ObjectTint {
			strength: 0.0,
			..self
		}
	}

	/// The same look for a sprite that is not the object's main one: the outline stays only when the outline is attached.
	pub fn for_attached_sprite(self) -> ObjectTint {
		ObjectTint {
			outline: self.outline.filter(|outline| outline.attached),
			..self
		}
	}

	/// Whether anything is drawn for the look: a tint or an outline.
	pub fn is_drawn(&self) -> bool {
		self.strength > 0.0 || self.outline.is_some()
	}

	/// The four numbers the shader is given for the tint: the colour and the strength.
	pub fn as_floats(self) -> [f32; 4] {
		let [red, green, blue] = self.colour;
		[red, green, blue, self.strength]
	}
}

// pzr:dev D1550 the tint's channel mixing and offsets are a fit to measured pixels, the stock's own mechanism is not known
/// How much of each tint channel (red, green, blue) multiplies the sprite's channel, one row per output channel.
pub const TINT_MIX: [[f32; 3]; 3] =
	[[0.8854, 0.1097, 0.0050], [0.0152, 0.9767, 0.0081], [0.0116, 0.0802, 0.9081]];
/// What the tint's channels add, in 255ths, one row per output channel (see the module's formula).
pub const TINT_SHIFT: [[f32; 3]; 3] =
	[[16.782, 1.374, 0.641], [1.624, 17.574, 0.153], [2.282, 4.947, 11.766]];
/// What every tint adds to a channel, in 255ths: with the shifts it makes a white tint add nothing.
pub const TINT_OFFSET: [f32; 3] = [-18.797, -19.351, -18.995];
/// One colour channel's byte range.
const BYTE: f32 = 255.0;

/// The colour of a sprite pixel under a tint: `sprite` is the pixel's own colour, `light` the colour the square's light multiplies it by when it is not tinted.
pub fn tinted_pixel(
	sprite: [f32; 3],
	light: [f32; 3],
	tint: ObjectTint,
) -> [f32; 3] {
	let mut pixel = [0.0; 3];
	for channel in 0..3 {
		let mixed: f32 = (0..3).map(|k| TINT_MIX[channel][k] * tint.colour[k]).sum();
		let shifted: f32 = (0..3).map(|k| TINT_SHIFT[channel][k] * tint.colour[k]).sum();
		let tinted = sprite[channel] * mixed + (TINT_OFFSET[channel] + shifted) / BYTE;
		let lit = sprite[channel] * light[channel];
		pixel[channel] = (lit + (tinted - lit) * tint.strength).clamp(0.0, 1.0);
	}
	pixel
}

#[cfg(test)]
mod tests {
	use super::*;

	fn white() -> ObjectTint {
		ObjectTint::of_rgba([1.0, 1.0, 1.0, 1.0])
	}

	#[test]
	fn a_white_tint_shows_the_sprite_at_full_strength_whatever_the_light() {
		let sprite = [0.5, 0.4, 0.3];
		for light in [[0.94; 3], [0.81; 3], [0.2; 3]] {
			let shown = tinted_pixel(sprite, light, white());
			for channel in 0..3 {
				assert!((shown[channel] - sprite[channel]).abs() < 0.002, "{shown:?}");
			}
		}
	}

	#[test]
	fn a_tint_with_no_strength_leaves_the_lit_sprite() {
		let none = ObjectTint::of_rgba([1.0, 0.0, 0.0, 0.0]);
		let shown = tinted_pixel([0.5, 0.4, 0.3], [0.8, 0.8, 0.8], none);
		assert!((shown[0] - 0.4).abs() < 1e-6 && (shown[2] - 0.24).abs() < 1e-6);
	}

	#[test]
	fn the_default_colour_keeps_red_and_green_and_takes_the_blue_away() {
		let shown =
			tinted_pixel([0.6, 0.6, 0.6], [0.9; 3], ObjectTint::of_rgba([0.9, 1.0, 0.0, 1.0]));
		assert!((shown[0] - 0.54).abs() < 0.02, "red a little under the sprite: {shown:?}");
		assert!((shown[1] - 0.60).abs() < 0.02, "green as the sprite: {shown:?}");
		assert!(shown[2] < 0.1, "blue nearly gone: {shown:?}");
	}

	#[test]
	fn a_black_tint_is_black_and_half_strength_black_takes_half_of_the_lit_colour_and_a_little_more()
	 {
		let black =
			tinted_pixel([0.5, 0.4, 0.3], [0.9; 3], ObjectTint::of_rgba([0.0, 0.0, 0.0, 1.0]));
		assert_eq!(black, [0.0, 0.0, 0.0]);
		let half =
			tinted_pixel([0.5, 0.4, 0.3], [0.9; 3], ObjectTint::of_rgba([0.0, 0.0, 0.0, 0.5]));
		assert!(half[0] < 0.225 && half[0] > 0.14, "{half:?}");
	}
}
