//! The pages of the tile packs and an index from sprite name to sub-texture.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::logic::texture_pack::{PackPage, SubTexture, read_texture_pack};
use crate::logic::tile_packs::{TILE_PACKS, pack_path};

/// Where a sprite's sub-texture is: its page in the store and its place in the page's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubTextureRef {
	pub page: usize,
	pub sub: usize,
}

/// Every page of the tile packs and an index from sprite name to sub-texture. Read once; nothing changes it during a run.
#[derive(Clone)]
pub struct TexturePacks {
	store: Arc<PackStore>,
}

struct PackStore {
	pages: Vec<PackPage>,
	by_name: HashMap<String, SubTextureRef>,
	problems: Vec<String>,
}

impl TexturePacks {
	/// Reads the tile packs of an install. A pack that is missing is skipped and named in [`TexturePacks::problems`].
	pub fn open(install: &Path) -> TexturePacks {
		let mut store = PackStore::empty();
		for pack in TILE_PACKS {
			let path = pack_path(install, pack);
			let pages = std::fs::read(&path)
				.map_err(|e| e.to_string())
				.and_then(|bytes| read_texture_pack(&bytes).map_err(|e| e.to_string()));
			match pages {
				Ok(pages) => store.add_pack(pages),
				Err(e) => store.problems.push(format!("{}: {e}", path.display())),
			}
		}
		TexturePacks {
			store: Arc::new(store),
		}
	}

	/// Packs that could not be read, for the run's manifest.
	pub fn problems(&self) -> &[String] {
		&self.store.problems
	}

	/// The place of a sprite's sub-texture.
	pub fn find(
		&self,
		name: &str,
	) -> Option<SubTextureRef> {
		self.store.by_name.get(name).copied()
	}

	pub fn sub_texture(
		&self,
		at: SubTextureRef,
	) -> &SubTexture {
		&self.store.pages[at.page].sub_textures[at.sub]
	}

	/// How many sub-textures a page lists.
	pub fn sub_texture_count(
		&self,
		page: usize,
	) -> usize {
		self.store.pages[page].sub_textures.len()
	}

	/// The PNG bytes of a page.
	pub fn page_png(
		&self,
		page: usize,
	) -> &[u8] {
		&self.store.pages[page].png
	}
}

impl PackStore {
	fn empty() -> PackStore {
		PackStore {
			pages: Vec::new(),
			by_name: HashMap::new(),
			problems: Vec::new(),
		}
	}

	fn add_pack(
		&mut self,
		pages: Vec<PackPage>,
	) {
		for page in pages {
			let page_index = self.pages.len();
			for (sub, texture) in page.sub_textures.iter().enumerate() {
				self.by_name.entry(texture.name.clone()).or_insert(SubTextureRef {
					page: page_index,
					sub,
				});
			}
			self.pages.push(page);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_install_without_packs_has_no_sprites_and_names_each_missing_pack() {
		let packs = TexturePacks::open(Path::new("/no/such/install"));

		assert!(packs.find("floors_exterior_natural_01_0").is_none());
		assert_eq!(packs.problems().len(), TILE_PACKS.len());
	}

	#[test]
	fn the_first_pack_that_holds_a_name_wins() {
		let mut packs = PackStore::empty();
		let named = |name: &str| PackPage {
			name: "page".to_owned(),
			alpha: 1,
			sub_textures: vec![SubTexture {
				name: name.to_owned(),
				x: 0,
				y: 0,
				width: 1,
				height: 1,
				offset_x: 0,
				offset_y: 0,
				frame_width: 1,
				frame_height: 1,
			}],
			png: Vec::new(),
		};
		packs.add_pack(vec![named("tree")]);
		packs.add_pack(vec![named("tree")]);

		assert_eq!(
			packs.by_name.get("tree"),
			Some(&SubTextureRef {
				page: 0,
				sub: 0
			})
		);
	}
}
