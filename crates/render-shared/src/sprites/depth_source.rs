//! Which depth picture cell a sprite uses (spec draw-order.md D1): `media/tileDepthTextureAssignments.txt` names,
//! for some sprites, the sprite whose depth cell they share; every other sprite uses its own cell in the depth
//! picture of its tileset.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_assets::{DEPTH_CELL_HEIGHT, DEPTH_CELL_WIDTH, DepthMap, decode_depth_map};

const ASSIGNMENTS_FILE: &str = "media/tileDepthTextureAssignments.txt";
const DEPTH_FOLDER: &str = "media/depthmaps";
const DEPTH_FILE_PREFIX: &str = "DEPTH_";
const DEPTH_FILE_SUFFIX: &str = ".png";
const VERSION_KEY: &str = "VERSION";

/// The sprite-to-sprite assignments of the install's assignment file.
#[derive(Debug, Clone, Default)]
pub struct DepthAssignments {
    by_sprite: HashMap<String, String>,
}

impl DepthAssignments {
    /// Reads the assignment file of an install; a missing file gives no assignments.
    pub fn open(install: &Path) -> DepthAssignments {
        let text = std::fs::read_to_string(install.join(ASSIGNMENTS_FILE)).unwrap_or_default();
        DepthAssignments::parse(&text)
    }

    /// Reads `sprite = other_sprite,` lines (the file's block layout, one entry per line).
    pub fn parse(text: &str) -> DepthAssignments {
        let by_sprite = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(sprite, other)| (sprite.trim(), other.trim().trim_end_matches(',').trim()))
            .filter(|(sprite, other)| {
                *sprite != VERSION_KEY && !sprite.is_empty() && !other.is_empty()
            })
            .map(|(sprite, other)| (sprite.to_owned(), other.to_owned()))
            .collect();
        DepthAssignments { by_sprite }
    }

    /// The sprite whose depth cell `sprite` uses: the assigned one, else itself.
    pub fn source_of<'a>(&'a self, sprite: &'a str) -> &'a str {
        self.by_sprite.get(sprite).map_or(sprite, String::as_str)
    }
}

/// `tileset_12` is tileset `tileset`, tile number 12.
pub fn split_tile_name(name: &str) -> Option<(&str, u32)> {
    let (tileset, number) = name.rsplit_once('_')?;
    Some((tileset, number.parse().ok()?))
}

/// The depth pictures of an install, decoded when first asked for.
pub struct DepthSheets {
    folder: PathBuf,
    loaded: HashMap<String, Option<DepthMap>>,
}

impl DepthSheets {
    pub fn open(install: &Path) -> DepthSheets {
        DepthSheets {
            folder: install.join(DEPTH_FOLDER),
            loaded: HashMap::new(),
        }
    }

    fn sheet(&mut self, tileset: &str) -> Option<&DepthMap> {
        let folder = &self.folder;
        self.loaded
            .entry(tileset.to_owned())
            .or_insert_with(|| {
                let file = folder.join(format!("{DEPTH_FILE_PREFIX}{tileset}{DEPTH_FILE_SUFFIX}"));
                decode_depth_map(&std::fs::read(file).ok()?).ok()
            })
            .as_ref()
    }

    /// The depth levels of a trimmed sprite image: for each of its pixels the level in the cell of the depth
    /// source sprite, at the pixel's place in the untrimmed frame. `None` when the source has no depth picture or
    /// cell, or when the frame is not the default 128 by 256 one.
    pub fn levels_for(
        &mut self,
        depth_source: &str,
        offset: (i32, i32),
        size: (u32, u32),
        frame: (i32, i32),
    ) -> Option<Vec<u8>> {
        if frame != (DEPTH_CELL_WIDTH as i32, DEPTH_CELL_HEIGHT as i32) {
            return None;
        }
        let (tileset, number) = split_tile_name(depth_source)?;
        let sheet = self.sheet(tileset)?;
        let (cell_x, cell_y) = sheet.cell_origin(number)?;
        let mut levels = Vec::with_capacity((size.0 * size.1) as usize);
        for row in 0..size.1 {
            for column in 0..size.0 {
                let x = cell_x.checked_add_signed(offset.0)? + column;
                let y = cell_y.checked_add_signed(offset.1)? + row;
                levels.push(sheet.level_at(x, y).unwrap_or(0));
            }
        }
        Some(levels)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assignment_lines_name_the_sprite_whose_cell_is_used() {
        let text = "{\n    VERSION = 1,\n    walls_01_0 = preset_01_4,\n    walls_01_1 = preset_01_5,\n}\n";
        let assignments = DepthAssignments::parse(text);
        assert_eq!(assignments.source_of("walls_01_0"), "preset_01_4");
        assert_eq!(assignments.source_of("floor_01_3"), "floor_01_3");
        assert_eq!(assignments.source_of("VERSION"), "VERSION");
    }

    #[test]
    fn a_tile_name_splits_at_the_last_underscore() {
        assert_eq!(
            split_tile_name("walls_exterior_house_01_12"),
            Some(("walls_exterior_house_01", 12))
        );
        assert_eq!(split_tile_name("nonumber"), None);
        assert_eq!(split_tile_name("media/ui/missing-tile.png"), None);
    }
}
