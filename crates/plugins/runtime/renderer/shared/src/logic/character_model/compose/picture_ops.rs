//! The per-texel steps the composer is made of. Pictures are held as floats from 0 to 1 with straight (not premultiplied) alpha.
//! spec: render.models.materials.001 MM7, MM8; the masking and tinting are those of the install's `bodyMask*.frag` shaders.

use pz_assets::RgbaImage;

use super::hue_shift::hue_shift;
use super::overlay_arithmetic::LayerTexel;

const CHANNEL_MAX: f32 = 255.0;

/// A picture of float texels (red, green, blue, alpha), straight alpha.
#[derive(Debug, Clone, PartialEq)]
pub struct FloatPicture {
	pub width: u32,
	pub height: u32,
	pub texels: Vec<[f32; 4]>,
}

/// The alpha of a mask picture, one number a texel.
#[derive(Debug, Clone, PartialEq)]
pub struct MaskAlpha {
	pub width: u32,
	pub height: u32,
	pub alpha: Vec<f32>,
}

impl FloatPicture {
	pub fn from_rgba8(image: &RgbaImage) -> FloatPicture {
		let texels = image
			.pixels
			.as_chunks::<4>()
			.0
			.iter()
			.map(|px| px.map(|c| f32::from(c) / CHANNEL_MAX))
			.collect();
		FloatPicture {
			width: image.width,
			height: image.height,
			texels,
		}
	}

	pub fn to_rgba8(&self) -> RgbaImage {
		let pixels = self
			.texels
			.iter()
			.flat_map(|texel| texel.map(|c| (c.clamp(0.0, 1.0) * CHANNEL_MAX).round() as u8))
			.collect();
		RgbaImage {
			width: self.width,
			height: self.height,
			pixels,
		}
	}

	/// The picture sampled at another size, nearest texel (the pictures of one character are the size of the skin file; this is for a stray one).
	pub fn resampled(
		&self,
		width: u32,
		height: u32,
	) -> FloatPicture {
		if (width, height) == (self.width, self.height) {
			return self.clone();
		}
		let texels = (0..height)
			.flat_map(|y| (0..width).map(move |x| (x, y)))
			.map(|(x, y)| {
				let from_x = (x * self.width / width).min(self.width - 1);
				let from_y = (y * self.height / height).min(self.height - 1);
				self.texels[(from_y * self.width + from_x) as usize]
			})
			.collect();
		FloatPicture {
			width,
			height,
			texels,
		}
	}

	/// The body-mask step: the alpha of every texel times the mask's alpha there (the colour stays).
	pub fn cut_by_mask(
		&mut self,
		mask: &MaskAlpha,
	) {
		for (texel, alpha) in self.texels.iter_mut().zip(&mask.alpha) {
			texel[3] *= alpha;
		}
	}

	/// The tint step: red, green and blue times the tint's channels.
	pub fn multiply_colour(
		&mut self,
		tint: [f32; 3],
	) {
		for texel in &mut self.texels {
			for channel in 0..3 {
				texel[channel] *= tint[channel];
			}
		}
	}

	/// The hue step: every texel's hue turned by `amount`.
	pub fn shift_hue(
		&mut self,
		amount: f32,
	) {
		for texel in &mut self.texels {
			let shifted = hue_shift([texel[0], texel[1], texel[2]], amount);
			texel[..3].copy_from_slice(&shifted);
		}
	}

	/// Draws a picture of the same size over this one (source alpha over).
	pub fn draw_over(
		&mut self,
		layer: &FloatPicture,
	) {
		for (below, above) in self.texels.iter_mut().zip(&layer.texels) {
			let alpha = above[3] + below[3] * (1.0 - above[3]);
			for channel in 0..3 {
				let mixed =
					above[channel] * above[3] + below[channel] * below[3] * (1.0 - above[3]);
				below[channel] = if alpha > 0.0 {
					mixed / alpha
				} else {
					0.0
				};
			}
			below[3] = alpha;
		}
	}

	/// Draws a dirt or blood layer (colour already multiplied by alpha, one per texel) over this picture.
	pub fn draw_premultiplied_over(
		&mut self,
		layer: &[LayerTexel],
	) {
		for (below, above) in self.texels.iter_mut().zip(layer) {
			let alpha = above.alpha + below[3] * (1.0 - above.alpha);
			for channel in 0..3 {
				let mixed = above.premultiplied_rgb[channel]
					+ below[channel] * below[3] * (1.0 - above.alpha);
				below[channel] = if alpha > 0.0 {
					mixed / alpha
				} else {
					0.0
				};
			}
			below[3] = alpha;
		}
	}
}

impl MaskAlpha {
	/// The alpha channel of a mask picture.
	pub fn of_picture(image: &RgbaImage) -> MaskAlpha {
		MaskAlpha {
			width: image.width,
			height: image.height,
			alpha: image
				.pixels
				.as_chunks::<4>()
				.0
				.iter()
				.map(|px| f32::from(px[3]) / CHANNEL_MAX)
				.collect(),
		}
	}

	/// The mask sampled at another size, nearest texel: a garment's texture shares its coordinates with the 256 by 256 mask pictures whatever its size.
	pub fn resampled(
		&self,
		width: u32,
		height: u32,
	) -> MaskAlpha {
		if (width, height) == (self.width, self.height) {
			return self.clone();
		}
		let alpha = (0..height)
			.flat_map(|y| (0..width).map(move |x| (x, y)))
			.map(|(x, y)| {
				let from_x = (x * self.width / width).min(self.width - 1);
				let from_y = (y * self.height / height).min(self.height - 1);
				self.alpha[(from_y * self.width + from_x) as usize]
			})
			.collect();
		MaskAlpha {
			width,
			height,
			alpha,
		}
	}

	/// Everything kept.
	pub fn full(
		width: u32,
		height: u32,
	) -> MaskAlpha {
		MaskAlpha {
			width,
			height,
			alpha: vec![1.0; (width * height) as usize],
		}
	}

	/// Nothing kept anywhere.
	pub fn empty(
		width: u32,
		height: u32,
	) -> MaskAlpha {
		MaskAlpha {
			width,
			height,
			alpha: vec![0.0; (width * height) as usize],
		}
	}

	/// Keeps the texels of another mask too: the larger alpha of each texel.
	pub fn add(
		&mut self,
		other: &MaskAlpha,
	) {
		for (own, theirs) in self.alpha.iter_mut().zip(&other.alpha) {
			*own = own.max(*theirs);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn picture(texels: &[[f32; 4]]) -> FloatPicture {
		FloatPicture {
			width: texels.len() as u32,
			height: 1,
			texels: texels.to_vec(),
		}
	}

	#[test]
	fn a_picture_survives_the_round_trip_through_bytes() {
		let image = RgbaImage {
			width: 2,
			height: 1,
			pixels: vec![255, 128, 0, 255, 10, 20, 30, 40],
		};
		assert_eq!(FloatPicture::from_rgba8(&image).to_rgba8(), image);
	}

	#[test]
	fn a_mask_cuts_the_alpha_and_keeps_the_colour() {
		let mut skin = picture(&[[0.5, 0.4, 0.3, 1.0], [0.5, 0.4, 0.3, 1.0]]);
		let mask = MaskAlpha {
			width: 2,
			height: 1,
			alpha: vec![1.0, 0.25],
		};
		skin.cut_by_mask(&mask);
		assert_eq!(skin.texels, [[0.5, 0.4, 0.3, 1.0], [0.5, 0.4, 0.3, 0.25]]);
	}

	#[test]
	fn the_union_of_masks_keeps_the_larger_alpha() {
		let mut union = MaskAlpha::empty(3, 1);
		union.add(&MaskAlpha {
			width: 3,
			height: 1,
			alpha: vec![1.0, 0.0, 0.5],
		});
		union.add(&MaskAlpha {
			width: 3,
			height: 1,
			alpha: vec![0.0, 0.0, 0.75],
		});
		assert_eq!(union.alpha, [1.0, 0.0, 0.75]);
	}

	#[test]
	fn an_opaque_layer_covers_and_a_clear_one_changes_nothing_and_a_half_one_mixes() {
		let mut base = picture(&[[1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0], [1.0, 0.0, 0.0, 1.0]]);
		base.draw_over(&picture(&[
			[0.0, 0.0, 1.0, 1.0],
			[0.0, 0.0, 1.0, 0.0],
			[0.0, 0.0, 1.0, 0.5],
		]));
		assert_eq!(base.texels[0], [0.0, 0.0, 1.0, 1.0]);
		assert_eq!(base.texels[1], [1.0, 0.0, 0.0, 1.0]);
		assert_eq!(base.texels[2], [0.5, 0.0, 0.5, 1.0]);
	}

	#[test]
	fn a_premultiplied_layer_over_skin_is_the_same_as_the_straight_layer() {
		let mut premultiplied = picture(&[[1.0, 1.0, 1.0, 1.0]]);
		premultiplied.draw_premultiplied_over(&[LayerTexel {
			premultiplied_rgb: [0.0, 0.0, 0.25],
			alpha: 0.5,
		}]);
		let mut straight = picture(&[[1.0, 1.0, 1.0, 1.0]]);
		straight.draw_over(&picture(&[[0.0, 0.0, 0.5, 0.5]]));
		assert_eq!(premultiplied, straight);
	}

	#[test]
	fn tint_multiplies_the_channels_and_a_stray_size_is_resampled() {
		let mut tinted = picture(&[[1.0, 0.5, 0.5, 1.0]]);
		tinted.multiply_colour([0.5, 1.0, 0.0]);
		assert_eq!(tinted.texels[0], [0.5, 0.5, 0.0, 1.0]);
		let wide = picture(&[[0.0; 4], [1.0; 4]]).resampled(4, 1);
		assert_eq!(wide.texels.iter().map(|t| t[0]).collect::<Vec<_>>(), [0.0, 0.0, 1.0, 1.0]);
	}
}
