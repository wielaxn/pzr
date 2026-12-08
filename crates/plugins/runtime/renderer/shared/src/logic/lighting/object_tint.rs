//! The tint a highlighted object is drawn with: its sprite is multiplied by the highlight colour in place of the light of its square (spec
//! `spec/render/object-highlight.md` OH3, OH9, OH17).
//!
//! The pixel of a sprite `S` (0 to 1 a channel) for the highlight colour `H` with alpha `a` is `(1 - a) * S * light + a * S * H`, cut to 0 to 1. The light of the
//! square does not enter the tinted part (measured: the same sprite on squares of light 0.94 and 0.81 shows the same pixel under a white tint). This is the
//! picture before the final pass; the final pass's colour curve (desaturation and contrast, F1) then acts on the tinted pixel as on any other, and that
//! is what mixes a little of the green into red and blue and takes about 19 of 255 away from a dark channel: no constant of the tint's own.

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

/// The colour of a sprite pixel under a tint: `sprite` is the pixel's own colour, `light` the colour the square's light multiplies it by when it is not tinted.
pub fn tinted_pixel(
	sprite: [f32; 3],
	light: [f32; 3],
	tint: ObjectTint,
) -> [f32; 3] {
	let mut pixel = [0.0; 3];
	for channel in 0..3 {
		let lit = sprite[channel] * light[channel];
		let tinted = sprite[channel] * tint.colour[channel];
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
			assert_eq!(tinted_pixel(sprite, light, white()), sprite);
		}
	}

	#[test]
	fn a_tint_with_no_strength_leaves_the_lit_sprite() {
		let none = ObjectTint::of_rgba([1.0, 0.0, 0.0, 0.0]);
		let shown = tinted_pixel([0.5, 0.4, 0.3], [0.8, 0.8, 0.8], none);
		assert!((shown[0] - 0.4).abs() < 1e-6 && (shown[2] - 0.24).abs() < 1e-6);
	}

	// ledger: render.objects.highlight.tint.003
	#[test]
	fn a_tint_at_full_strength_multiplies_each_channel_by_the_colour() {
		let shown = tinted_pixel([0.6, 0.6, 0.6], [0.9; 3], ObjectTint::of_rgba([0.9, 0.5, 0.0, 1.0]));
		assert!((shown[0] - 0.54).abs() < 1e-6 && (shown[1] - 0.30).abs() < 1e-6 && shown[2] == 0.0, "{shown:?}");
	}

	#[test]
	fn half_strength_is_halfway_between_the_lit_sprite_and_the_tinted_one() {
		let shown = tinted_pixel([0.5, 0.4, 0.3], [0.8; 3], ObjectTint::of_rgba([0.0, 0.0, 0.0, 0.5]));
		assert!((shown[0] - 0.2).abs() < 1e-6 && (shown[2] - 0.12).abs() < 1e-6, "{shown:?}");
	}
}
