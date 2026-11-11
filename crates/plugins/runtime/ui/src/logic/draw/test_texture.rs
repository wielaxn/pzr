//! A texture the tests of the drawing rules share.

use pz_assets::{PictureId, ResolvedTexture, TextureRegion, TextureSize};

/// The oracle's `Item_Axe`: 31 by 31 of a 32 by 32 frame with offset (1, 1), on a page at (200, 100) (spec/ui/textures.md X11).
pub fn axe() -> ResolvedTexture {
	ResolvedTexture {
		key: "pack:Item_Axe".to_string(),
		size: TextureSize {
			width: 31,
			height: 31,
			frame_width: 32,
			frame_height: 32,
			offset_x: 1,
			offset_y: 1,
		},
		region: TextureRegion {
			picture: PictureId(0),
			x: 200,
			y: 100,
			width: 31,
			height: 31,
		},
	}
}
