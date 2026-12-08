//! Which depth picture cell a sprite uses (spec draw-order.md D1): `media/tileDepthTextureAssignments.txt` names,
//! for some sprites, the sprite whose depth cell they share; every other sprite uses its own cell in the depth
//! picture of its tileset.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use pz_assets::{
	DEPTH_CELL_HEIGHT, DEPTH_CELL_WIDTH, DepthPixels, DepthWindow, decode_depth_windows,
	depth_picture_size,
};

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
		DepthAssignments {
			by_sprite,
		}
	}

	/// The sprite whose depth cell `sprite` uses: the assigned one, else itself.
	pub fn source_of<'a>(
		&'a self,
		sprite: &'a str,
	) -> &'a str {
		self.by_sprite.get(sprite).map_or(sprite, String::as_str)
	}
}

/// `tileset_12` is tileset `tileset`, tile number 12.
pub fn split_tile_name(name: &str) -> Option<(&str, u32)> {
	let (tileset, number) = name.rsplit_once('_')?;
	Some((tileset, number.parse().ok()?))
}

/// The depth levels a sprite asks for: its trimmed size, where the trim sits in its frame, and the sprite whose depth cell it uses.
pub struct DepthWish<'a> {
	pub depth_source: &'a str,
	pub offset: (i32, i32),
	pub size: (u32, u32),
	pub frame: (i32, i32),
}

/// The depth of a sprite's pixels: a level for each, and the pixels drawn at level 0 (level 0 alone means "not drawn").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpriteDepth {
	pub levels: Vec<u8>,
	pub drawn_at_zero: Vec<u32>,
}

impl SpriteDepth {
	/// The depth of a window's pixels; `None` when it draws no pixel.
	fn of_pixels(pixels: DepthPixels) -> Option<SpriteDepth> {
		let draws_something =
			!pixels.drawn_at_zero.is_empty() || pixels.levels.iter().any(|&level| level > 0);
		draws_something.then_some(SpriteDepth {
			levels: pixels.levels,
			drawn_at_zero: pixels.drawn_at_zero,
		})
	}
}

/// The depth pictures of an install. A picture is read and decoded when sprites of its tileset ask for depth, only as far as the cells
/// asked for, and dropped at once: what stays in memory is each sprite's own levels.
// pzr:opt D390 a depth picture is decoded only as far as the cells asked for and dropped, not kept whole (276 render_scene shots byte for byte equal)
pub struct DepthSheets {
	folder: PathBuf,
	/// Tilesets whose depth picture is missing or cannot be decoded, so they are not read again.
	unusable: HashSet<String>,
}

impl DepthSheets {
	pub fn open(install: &Path) -> DepthSheets {
		DepthSheets {
			folder: install.join(DEPTH_FOLDER),
			unusable: HashSet::new(),
		}
	}

	/// The depth of each wish, in the wishes' order: for each pixel of a trimmed sprite image the level in the cell of the depth
	/// source sprite, at the pixel's place in the untrimmed frame, and the pixels drawn at level 0. `None` when the source has no depth picture or
	/// cell, when the frame is not the default 128 by 256 one, or when the cell draws no pixel at all: the bare
	/// winter bush sprites (`f_bushes_1_0` to `_63`) have such an empty cell and the stock draws them anyway
	/// (spec render.erosion.*, `spec/render/erosion.md`; question R-flat of draw-order.md).
	pub fn depths_for(
		&mut self,
		wishes: &[DepthWish<'_>],
	) -> Vec<Option<SpriteDepth>> {
		let mut answers: Vec<Option<SpriteDepth>> = vec![None; wishes.len()];
		let mut by_tileset: BTreeMap<&str, Vec<(usize, u32)>> = BTreeMap::new();
		for (at, wish) in wishes.iter().enumerate() {
			if wish.frame != (DEPTH_CELL_WIDTH as i32, DEPTH_CELL_HEIGHT as i32) {
				continue;
			}
			if let Some((tileset, number)) = split_tile_name(wish.depth_source) {
				by_tileset.entry(tileset).or_default().push((at, number));
			}
		}
		for (tileset, asked) in by_tileset {
			self.answer_tileset(tileset, &asked, wishes, &mut answers);
		}
		answers
	}

	/// Reads one tileset's depth picture once for all the wishes that name it.
	fn answer_tileset(
		&mut self,
		tileset: &str,
		asked: &[(usize, u32)],
		wishes: &[DepthWish<'_>],
		answers: &mut [Option<SpriteDepth>],
	) {
		if self.unusable.contains(tileset) {
			return;
		}
		let file = self.folder.join(format!("{DEPTH_FILE_PREFIX}{tileset}{DEPTH_FILE_SUFFIX}"));
		let Some(bytes) = std::fs::read(file).ok() else {
			self.unusable.insert(tileset.to_owned());
			return;
		};
		let Ok(size) = depth_picture_size(&bytes) else {
			self.unusable.insert(tileset.to_owned());
			return;
		};
		let placed: Vec<(usize, DepthWindow)> = asked
			.iter()
			.filter_map(|&(at, number)| {
				Some((at, window_of(&wishes[at], size.cell_origin(number)?)?))
			})
			.collect();
		let windows: Vec<DepthWindow> = placed.iter().map(|(_, window)| *window).collect();
		let Ok(pixels) = decode_depth_windows(&bytes, &windows) else {
			self.unusable.insert(tileset.to_owned());
			return;
		};
		for ((at, _), pixels) in placed.into_iter().zip(pixels) {
			answers[at] = SpriteDepth::of_pixels(pixels);
		}
	}
}

/// Where a wish's pixels lie in the depth picture, given the origin of its cell; `None` when the trim reaches left of or above the picture.
fn window_of(
	wish: &DepthWish<'_>,
	cell_origin: (u32, u32),
) -> Option<DepthWindow> {
	Some(DepthWindow {
		x: cell_origin.0.checked_add_signed(wish.offset.0)?,
		y: cell_origin.1.checked_add_signed(wish.offset.1)?,
		width: wish.size.0,
		height: wish.size.1,
	})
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
	fn a_window_starts_at_the_cell_plus_the_trim_and_never_left_of_the_picture() {
		let wish = |offset| DepthWish {
			depth_source: "t_1",
			offset,
			size: (4, 5),
			frame: (128, 256),
		};
		assert_eq!(
			window_of(&wish((3, 7)), (128, 256)),
			Some(DepthWindow {
				x: 131,
				y: 263,
				width: 4,
				height: 5
			})
		);
		assert_eq!(window_of(&wish((-1, 0)), (0, 0)), None);
	}

	#[test]
	fn a_missing_depth_picture_gives_no_levels_and_is_not_read_again() {
		let mut sheets = DepthSheets::open(Path::new("no install here"));
		let wish = DepthWish {
			depth_source: "nowhere_3",
			offset: (0, 0),
			size: (2, 2),
			frame: (128, 256),
		};
		assert_eq!(sheets.depths_for(&[wish]), vec![None]);
		assert!(sheets.unusable.contains("nowhere"));
	}

	#[test]
	fn a_frame_that_is_not_the_default_cell_has_no_depth() {
		let mut sheets = DepthSheets::open(Path::new("no install here"));
		let wish = DepthWish {
			depth_source: "t_3",
			offset: (0, 0),
			size: (2, 2),
			frame: (64, 64),
		};
		assert_eq!(sheets.depths_for(&[wish]), vec![None]);
		assert!(sheets.unusable.is_empty());
	}

	// ledger: render.order.depth.002
	#[test]
	fn a_cell_that_draws_only_level_zero_still_has_depth() {
		let only_zero = DepthPixels {
			levels: vec![0, 0],
			drawn_at_zero: vec![1],
		};
		assert_eq!(
			SpriteDepth::of_pixels(only_zero),
			Some(SpriteDepth {
				levels: vec![0, 0],
				drawn_at_zero: vec![1]
			})
		);
		let nothing = DepthPixels {
			levels: vec![0, 0],
			drawn_at_zero: Vec::new(),
		};
		assert_eq!(SpriteDepth::of_pixels(nothing), None);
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
