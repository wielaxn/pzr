//! The pictures of the tile packs as masks: where a sprite's image is placed and which of its pixels are drawn (spec: sim/world-interaction.md WI31).

use std::collections::HashMap;
use std::path::Path;

use pz_assets::{RgbaImage, TexturePacks, decode_png};

/// The pixel of an image whose alpha is above this is drawn.
const DRAWN_ALPHA_ABOVE: u8 = 0;
const RGBA_BYTES: usize = 4;
const ALPHA_BYTE: usize = 3;

/// Where a sprite's trimmed image lies in its frame and how big it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PicturePlace {
	pub offset: (i32, i32),
	pub size: (i32, i32),
}

/// The tile packs of the install, opened when first asked, and the pages decoded so far.
#[derive(Default)]
pub struct PictureMasks {
	packs: Option<TexturePacks>,
	pages: HashMap<usize, Option<RgbaImage>>,
}

impl PictureMasks {
	fn packs(
		&mut self,
		install: &Path,
	) -> &TexturePacks {
		self.packs.get_or_insert_with(|| TexturePacks::open(install))
	}

	/// Where the sprite of this name has its image; `None` for a name the packs do not hold.
	pub fn place_of(
		&mut self,
		install: &Path,
		name: &str,
	) -> Option<PicturePlace> {
		let packs = self.packs(install);
		let found = packs.find(name)?;
		let sub = packs.sub_texture(found);
		Some(PicturePlace {
			offset: (sub.offset_x, sub.offset_y),
			size: (sub.width, sub.height),
		})
	}

	/// Whether the pixel `(x, y)` of the sprite's image is drawn.
	pub fn draws(
		&mut self,
		install: &Path,
		name: &str,
		(x, y): (i32, i32),
	) -> bool {
		let Some(found) = self.packs(install).find(name) else {
			return false;
		};
		if !self.pages.contains_key(&found.page) {
			let page = self.packs(install).page_png(found.page).ok().and_then(|png| decode_png(&png).ok());
			self.pages.insert(found.page, page);
		}
		let sub = self.packs(install).sub_texture(found).clone();
		let Some(Some(page)) = self.pages.get(&found.page) else {
			return false;
		};
		if x < 0 || y < 0 || x >= sub.width || y >= sub.height {
			return false;
		}
		let at = ((sub.y + y) as usize * page.width as usize + (sub.x + x) as usize) * RGBA_BYTES + ALPHA_BYTE;
		page.pixels.get(at).is_some_and(|alpha| *alpha > DRAWN_ALPHA_ABOVE)
	}
}
