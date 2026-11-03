//! Sprite images by name, decoded from the packs when first needed.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;

use pz_assets::{RgbaImage, decode_png, sub_texture_pixels};

use super::depth_source::{DepthAssignments, DepthSheets};
use super::packs::PackStore;

/// A sprite's trimmed image with its place inside the untrimmed frame.
#[derive(Debug, Clone)]
pub struct SpriteImage {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// Where the trimmed image sits inside its frame (pixels from the frame's top-left).
    pub offset: (i32, i32),
    pub frame: (i32, i32),
    /// Straight-alpha RGBA, rows from the top.
    pub rgba: Vec<u8>,
    /// One depth level per pixel (draw-order.md D1), `None` when the sprite has no depth picture.
    pub depth: Option<Vec<u8>>,
}

/// The sprites of an install's tile packs and their depth pictures.
pub struct SpriteLibrary {
    packs: PackStore,
    assignments: DepthAssignments,
    depth_sheets: DepthSheets,
    images: HashMap<String, Option<Rc<SpriteImage>>>,
    /// Packs that could not be read, for the run's manifest.
    pub problems: Vec<String>,
}

impl SpriteLibrary {
    /// Opens the packs, the depth assignments and the depth pictures of an install.
    pub fn open(install: &Path) -> SpriteLibrary {
        let (packs, problems) = PackStore::open(install);
        SpriteLibrary {
            packs,
            assignments: DepthAssignments::open(install),
            depth_sheets: DepthSheets::open(install),
            images: HashMap::new(),
            problems,
        }
    }

    /// Loads every named sprite not loaded yet, decoding each page once. Names with no sub-texture stay missing.
    pub fn load<'a>(&mut self, names: impl IntoIterator<Item = &'a str>) {
        let mut wanted: BTreeMap<usize, Vec<(&str, usize)>> = BTreeMap::new();
        for name in names {
            if self.images.contains_key(name) {
                continue;
            }
            match self.packs.find(name) {
                Some(at) => wanted.entry(at.page).or_default().push((name, at.sub)),
                None => {
                    self.images.insert(name.to_owned(), None);
                }
            }
        }
        for (page, sprites) in wanted {
            let decoded = decode_png(self.packs.page_png(page));
            for (name, sub) in sprites {
                let image = decoded
                    .as_ref()
                    .ok()
                    .and_then(|page_image| self.cut(page_image, page, sub, name));
                self.images.insert(name.to_owned(), image.map(Rc::new));
            }
        }
    }

    fn cut(
        &mut self,
        page_image: &RgbaImage,
        page: usize,
        sub: usize,
        name: &str,
    ) -> Option<SpriteImage> {
        let at = super::packs::SubTextureRef { page, sub };
        let texture = self.packs.sub_texture(at).clone();
        let rgba = sub_texture_pixels(page_image, &texture).ok()?;
        let (width, height) = (
            u32::try_from(texture.width).ok()?,
            u32::try_from(texture.height).ok()?,
        );
        let offset = (texture.offset_x, texture.offset_y);
        let frame = (texture.frame_width, texture.frame_height);
        let source = self.assignments.source_of(name);
        let depth = self
            .depth_sheets
            .levels_for(source, offset, (width, height), frame);
        Some(SpriteImage {
            name: name.to_owned(),
            width,
            height,
            offset,
            frame,
            rgba,
            depth,
        })
    }

    /// A loaded sprite; `None` when the name has no image (or was not loaded).
    pub fn get(&self, name: &str) -> Option<Rc<SpriteImage>> {
        self.images.get(name).cloned().flatten()
    }
}
