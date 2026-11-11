//! The corners and texture coordinates of the quads the draw calls make (spec/ui/drawing.md D10, D33).

use pz_assets::{PictureId, TextureRegion};

use crate::types::quad::Quad;

/// The part of an image a quad samples from, in pixels of the image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Texel {
	pub picture: PictureId,
	pub left: f32,
	pub top: f32,
	pub right: f32,
	pub bottom: f32,
}

impl Texel {
	/// The whole region of a texture.
	pub fn whole(region: &TextureRegion) -> Texel {
		Texel {
			picture: region.picture,
			left: region.x as f32,
			top: region.y as f32,
			right: (region.x + region.width) as f32,
			bottom: (region.y + region.height) as f32,
		}
	}

	/// A sub-rectangle of a texture's region: `x`, `y`, `width` and `height` count in pixels from the region's top-left corner. It is limited to
	/// the region.
	pub fn part(
		region: &TextureRegion,
		x: f32,
		y: f32,
		width: f32,
		height: f32,
	) -> Texel {
		let region_width = region.width as f32;
		let region_height = region.height as f32;
		let left = x.clamp(0.0, region_width);
		let top = y.clamp(0.0, region_height);
		let right = (x + width).clamp(left, region_width);
		let bottom = (y + height).clamp(top, region_height);
		Texel {
			picture: region.picture,
			left: region.x as f32 + left,
			top: region.y as f32 + top,
			right: region.x as f32 + right,
			bottom: region.y as f32 + bottom,
		}
	}

	/// The same part with the left and right swapped: the picture mirrored left to right.
	pub fn mirrored(self) -> Texel {
		Texel {
			left: self.right,
			right: self.left,
			..self
		}
	}
}

/// An upright rectangle between two points (a negative size mirrors it: the quad runs from the first point to the second).
pub fn rectangle_quad(
	left: f32,
	top: f32,
	right: f32,
	bottom: f32,
	colour: [u8; 4],
	texel: Option<Texel>,
) -> Quad {
	corner_quad([[left, top], [right, top], [right, bottom], [left, bottom]], colour, texel)
}

/// A quad on four given corners, top-left first and clockwise. A texel is mapped corner to corner in the same order.
pub fn corner_quad(
	corners: [[f32; 2]; 4],
	colour: [u8; 4],
	texel: Option<Texel>,
) -> Quad {
	let (uvs, picture) = match texel {
		Some(texel) => (
			[
				[texel.left, texel.top],
				[texel.right, texel.top],
				[texel.right, texel.bottom],
				[texel.left, texel.bottom],
			],
			Some(texel.picture),
		),
		None => ([[0.0; 2]; 4], None),
	};
	Quad {
		corners,
		uvs,
		colour,
		picture,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn region() -> TextureRegion {
		TextureRegion {
			picture: PictureId(3),
			x: 100,
			y: 50,
			width: 31,
			height: 31,
		}
	}

	#[test]
	fn a_part_is_limited_to_the_region() {
		let texel = Texel::part(&region(), 14.0, 0.0, 16.0, 40.0);
		assert_eq!((texel.left, texel.top, texel.right, texel.bottom), (114.0, 50.0, 130.0, 81.0));
		let outside = Texel::part(&region(), 40.0, 40.0, 5.0, 5.0);
		assert_eq!((outside.left, outside.right), (131.0, 131.0));
	}

	#[test]
	fn a_mirrored_texel_swaps_the_sides() {
		let texel = Texel::whole(&region()).mirrored();
		let quad = rectangle_quad(0.0, 0.0, 31.0, 31.0, [255; 4], Some(texel));
		assert_eq!(quad.uvs[0], [131.0, 50.0]);
		assert_eq!(quad.uvs[1], [100.0, 50.0]);
	}
}
