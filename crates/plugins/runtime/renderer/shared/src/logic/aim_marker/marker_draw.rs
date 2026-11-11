//! One sprite of the marker together with its picture, as the GPU half of the view takes it.

use std::sync::Arc;

use pz_assets::RgbaImage;

use super::marker_sprite::MarkerSprite;

/// A sprite and the install picture it shows (decoded, 8-bit straight alpha).
#[derive(Debug, Clone)]
pub struct MarkerDraw {
	pub sprite: MarkerSprite,
	pub image: Arc<RgbaImage>,
}

impl PartialEq for MarkerDraw {
	/// Two draws are equal when they put the same picture (the same decoded image) in the same place the same way.
	fn eq(
		&self,
		other: &MarkerDraw,
	) -> bool {
		self.sprite == other.sprite && Arc::ptr_eq(&self.image, &other.image)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::aim_marker::marker_sprite::{MarkerPicture, SpriteLook};
	use crate::logic::aim_marker::pixel_rect::PixelRect;

	fn draw(image: &Arc<RgbaImage>) -> MarkerDraw {
		MarkerDraw {
			sprite: MarkerSprite {
				picture: MarkerPicture::Ring,
				rect: PixelRect {
					left: 0,
					top: 0,
					width: 1,
					height: 1,
				},
				look: SpriteLook::White,
			},
			image: image.clone(),
		}
	}

	#[test]
	fn draws_of_the_same_picture_in_the_same_place_are_equal() {
		let image = Arc::new(RgbaImage {
			width: 1,
			height: 1,
			pixels: vec![0; 4],
		});
		let other = Arc::new((*image).clone());
		assert_eq!(draw(&image), draw(&image));
		assert_ne!(draw(&image), draw(&other));
	}
}
