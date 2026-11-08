//! Which packs of an install hold tile sprites, and where they are.

use std::path::{Path, PathBuf};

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

/// The file of the pack called `pack` in the install.
pub fn pack_path(
	install: &Path,
	pack: &str,
) -> PathBuf {
	install.join(PACK_FOLDER).join(format!("{pack}{PACK_SUFFIX}"))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_pack_is_a_file_of_the_texture_pack_folder() {
		let path = pack_path(Path::new("/install"), "Tiles2x");

		assert_eq!(path, Path::new("/install/media/texturepacks/Tiles2x.pack"));
	}

	#[test]
	fn the_floor_packs_follow_the_packs_they_extend() {
		assert!(
			TILE_PACKS.iter().position(|p| *p == "Tiles2x")
				< TILE_PACKS.iter().position(|p| *p == "Tiles2x.floor")
		);
	}
}
