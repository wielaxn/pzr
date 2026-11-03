//! The texture packs that hold tile sprites, read once and searched by sprite name.

use std::collections::HashMap;
use std::path::Path;

use pz_assets::{PackPage, SubTexture, read_texture_pack};

/// The packs that hold tile sprites, in the order a name is looked up (spec texture-packs.md S1; which pack wins
/// for a name that several hold is open question C8, so the first listed wins).
pub const TILE_PACKS: [&str; 7] = [
    "Tiles2x",
    "Tiles2x.floor",
    "Overlays2x",
    "JumboTrees2x",
    "JumboTreesBigs2x",
    "B42ChunkCaching2x",
    "B42ChunkCaching2x.floor",
];
/// The folder of the packs below the install root.
const PACK_FOLDER: &str = "media/texturepacks";
const PACK_SUFFIX: &str = ".pack";

/// Where a sprite's sub-texture is: its page in the store and its place in the page's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubTextureRef {
    pub page: usize,
    pub sub: usize,
}

/// Every page of the tile packs and an index from sprite name to sub-texture.
pub struct PackStore {
    pages: Vec<PackPage>,
    by_name: HashMap<String, SubTextureRef>,
}

impl PackStore {
    /// Reads the tile packs of an install. A pack that is missing is skipped and named in the returned problems.
    pub fn open(install: &Path) -> (PackStore, Vec<String>) {
        let mut store = PackStore {
            pages: Vec::new(),
            by_name: HashMap::new(),
        };
        let mut problems = Vec::new();
        for pack in TILE_PACKS {
            let path = install
                .join(PACK_FOLDER)
                .join(format!("{pack}{PACK_SUFFIX}"));
            let pages = std::fs::read(&path)
                .map_err(|e| e.to_string())
                .and_then(|bytes| read_texture_pack(&bytes).map_err(|e| e.to_string()));
            match pages {
                Ok(pages) => store.add_pack(pages),
                Err(e) => problems.push(format!("{}: {e}", path.display())),
            }
        }
        (store, problems)
    }

    fn add_pack(&mut self, pages: Vec<PackPage>) {
        for page in pages {
            let page_index = self.pages.len();
            for (sub, texture) in page.sub_textures.iter().enumerate() {
                self.by_name
                    .entry(texture.name.clone())
                    .or_insert(SubTextureRef {
                        page: page_index,
                        sub,
                    });
            }
            self.pages.push(page);
        }
    }

    /// The place of a sprite's sub-texture.
    pub fn find(&self, name: &str) -> Option<SubTextureRef> {
        self.by_name.get(name).copied()
    }

    pub fn sub_texture(&self, at: SubTextureRef) -> &SubTexture {
        &self.pages[at.page].sub_textures[at.sub]
    }

    /// The PNG bytes of a page.
    pub fn page_png(&self, page: usize) -> &[u8] {
        &self.pages[page].png
    }
}
