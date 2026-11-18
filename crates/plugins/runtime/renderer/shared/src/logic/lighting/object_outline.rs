//! The outline drawn round a highlighted or outlined object (spec `spec/render/object-highlight.md` OH12 and OH15).
//!
//! The outline is the object's silhouette (every pixel of its sprites whose alpha is at least a half) thickened by whole window pixels, drawn outside the
//! silhouette over the finished picture. Its colour is not the colour the script set: the stock's drawn colour is `clamp(M * set + K)` in bytes, `set` the
//! packed bytes of the colour (cut, not rounded). The width in whole pixels follows the zoom. The outline colour's alpha only thins the faint edge pixels.
//!
//! fitted: the nine numbers of `OUTLINE_MIX` and the three of `OUTLINE_OFFSET` are a least-squares fit to the colour the stock drew for 23 set colours (black,
//! white, greys, the primaries and secondaries at full and half strength, five mixed colours); the colour comes out to the byte for all 23. The mechanism (a final
//! colour stage, probably the one behind the tint's mixing) is not known. The widths and the alphas of the faint pixels are measured at the zoom levels 0.25
//! to 2.5 in two scenes (the table of OH15).

use pz_world::OutlineLook;

/// How much of each set channel (red, green, blue, in bytes) goes into the drawn colour's channels, one row per drawn channel.
pub const OUTLINE_MIX: [[f32; 3]; 3] =
	[[1.079, 0.1107, 0.0113], [0.0347, 1.1519, 0.014], [0.0318, 0.1116, 1.0575]];
/// What every drawn colour adds to a channel, in bytes.
pub const OUTLINE_OFFSET: [f32; 3] = [-20.25, -20.41, -20.56];
const BYTE: f32 = 255.0;

/// The alpha of a faint pixel at the edge of the outline (measured: 0.2).
const FAINT: f32 = 0.2;
/// The alpha of the pixel next to the object at zoom 2.5 (measured: 0.21).
const NEXT_TO_OBJECT_AT_FURTHEST: f32 = 0.21;
/// How many pixels the profile lists: the outline reaches at most this far from the silhouette.
pub const OUTLINE_REACH: usize = 4;
/// The zoom levels the stock's widths were measured at, as the levels where the width changes: above `THREE_WIDE_UP_TO` two pixels, above `TWO_WIDE_UP_TO` one.
const THREE_WIDE_UP_TO: f32 = 1.125;
const TWO_WIDE_UP_TO: f32 = 2.375;

/// The outline round an object: the colour it is drawn in, its alpha, whether the object's attached sprites are part of the shape, and whether the object lies behind
/// the character the camera follows (the character is cut out of such an outline).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectOutline {
	/// The drawn colour, each channel 0 to 1.
	pub colour: [f32; 3],
	pub alpha: f32,
	pub attached: bool,
	pub behind_character: bool,
}

impl ObjectOutline {
	/// The outline a script asked for, with the colour the stock draws it in.
	pub fn of_look(
		look: &OutlineLook,
		behind_character: bool,
	) -> ObjectOutline {
		ObjectOutline {
			colour: drawn_outline_colour(look.rgba),
			alpha: look.rgba[3].clamp(0.0, 1.0),
			attached: look.attached,
			behind_character,
		}
	}

	/// The four numbers the sprite shader carries for the outline: the drawn colour and the mark the silhouette leaves (`silhouette_mark`).
	pub fn as_floats(self) -> [f32; 4] {
		let [red, green, blue] = self.colour;
		[red, green, blue, silhouette_mark(self.alpha, self.behind_character)]
	}
}

/// The alpha a silhouette pixel leaves in the outline layer: the outline's alpha in 127 steps, 128 more when the object does not lie behind the character (0
/// where there is no silhouette); the shader of the outline pass reads both back.
pub fn silhouette_mark(
	alpha: f32,
	behind_character: bool,
) -> f32 {
	let steps = (alpha.clamp(0.0, 1.0) * 127.0).round().max(1.0);
	let front = if behind_character {
		0.0
	} else {
		128.0
	};
	(steps + front) / BYTE
}

/// The colour the stock draws an outline of the colour a script set (red, green, blue, alpha; the alpha is not part of it), each channel 0 to 1.
pub fn drawn_outline_colour(set: [f32; 4]) -> [f32; 3] {
	let bytes = [0, 1, 2].map(|channel| (set[channel].clamp(0.0, 1.0) * BYTE).floor());
	[0, 1, 2].map(|channel| {
		let mixed: f32 = (0..3).map(|k| OUTLINE_MIX[channel][k] * bytes[k]).sum();
		((mixed + OUTLINE_OFFSET[channel]).clamp(0.0, BYTE).round()) / BYTE
	})
}

/// The alpha of the outline at each whole window pixel from the silhouette outward (distance 1 first): 1 for a solid pixel, a fraction for a faint one (which the
/// outline colour's alpha thins). The widths are those the stock draws at the game's zoom (OH15): 3 solid pixels and a faint one from 0.25 to 1, 2 and a faint one from
/// 1.25 to 2.25, and at 2.5 a faint pixel next to the object, one solid and a faint outer one; the levels between the measured ones take the nearest.
pub fn outline_profile(zoom: f32) -> [f32; OUTLINE_REACH] {
	if zoom <= THREE_WIDE_UP_TO {
		[1.0, 1.0, 1.0, FAINT]
	} else if zoom <= TWO_WIDE_UP_TO {
		[1.0, 1.0, FAINT, 0.0]
	} else {
		[NEXT_TO_OBJECT_AT_FURTHEST, 1.0, FAINT, 0.0]
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn drawn_bytes(set: [f32; 4]) -> [u32; 3] {
		drawn_outline_colour(set).map(|channel| (channel * BYTE).round() as u32)
	}

	#[test]
	fn the_loot_windows_colours_are_drawn_as_the_stock_drew_them() {
		assert_eq!(drawn_bytes([0.98, 0.56, 0.11, 1.0]), [255, 152, 33], "the selected container");
		assert_eq!(drawn_bytes([0.5, 1.0, 1.0, 1.0]), [148, 255, 255], "the hovered button");
	}

	#[test]
	fn a_grey_ramp_is_drawn_as_the_stock_drew_it() {
		for (set, drawn) in [(0.25, 55), (0.5, 132), (0.75, 209), (1.0, 255)] {
			assert_eq!(drawn_bytes([set, set, set, 1.0]), [drawn; 3], "set {set}");
		}
	}

	#[test]
	fn black_and_white_are_drawn_as_themselves() {
		assert_eq!(drawn_bytes([0.0, 0.0, 0.0, 1.0]), [0, 0, 0]);
		assert_eq!(drawn_bytes([1.0, 1.0, 1.0, 1.0]), [255, 255, 255]);
	}

	#[test]
	fn the_width_follows_the_zoom_in_whole_pixels() {
		let solid = |zoom| outline_profile(zoom).iter().filter(|alpha| **alpha >= 1.0).count();
		for zoom in [0.25, 0.5, 0.75, 1.0] {
			assert_eq!(solid(zoom), 3, "zoom {zoom}");
		}
		for zoom in [1.25, 1.5, 1.75, 2.0, 2.25] {
			assert_eq!(solid(zoom), 2, "zoom {zoom}");
		}
		assert_eq!(solid(2.5), 1);
	}

	#[test]
	fn the_mark_keeps_the_alpha_and_which_side_of_the_character_the_object_is_on() {
		let front = silhouette_mark(1.0, false) * BYTE;
		let behind = silhouette_mark(0.5, true) * BYTE;
		assert_eq!(front.round(), 255.0);
		assert_eq!(behind.round(), 64.0);
		assert!(silhouette_mark(0.0, true) > 0.0, "an outline of no alpha still has a silhouette");
	}
}
