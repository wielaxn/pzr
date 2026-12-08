//! Reading the pictures the composer needs from the install at run time (the files are game data and are never copied into the repository):
//! the mask picture of every body part, the blood and hole masks of the 18 blood body parts and the two overlays. spec: render.models.materials.001
//! MM5, MM6, MM9.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_assets::decode_png;

use super::blood_parts::BloodBodyPart;
use super::install_files::find_file;
use super::picture_ops::{FloatPicture, MaskAlpha};

/// The folder of the part masks when a garment names none (spec MM5).
pub const DEFAULT_MASKS_FOLDER: &str = "media/textures/Body/Masks";
const BLOOD_FOLDER: &str = "media/textures/BloodTextures";
const HOLE_FOLDER: &str = "media/textures/HoleTextures";
const BLOOD_MASK_PREFIX: &str = "BloodMask";
const BLOOD_OVERLAY: &str = "BloodOverlay.png";
const DIRT_OVERLAY: &str = "GrimeOverlay.png";

/// The part mask pictures of one install, read when first asked for.
pub struct PartMasks {
	install: PathBuf,
	/// The part masks read so far, by folder and picture name (`None`: the file is not there).
	masks: HashMap<(String, String), Option<MaskAlpha>>,
}

impl PartMasks {
	pub fn at(install: &Path) -> PartMasks {
		PartMasks {
			install: install.to_path_buf(),
			masks: HashMap::new(),
		}
	}

	/// The mask picture `<folder>/<picture>.png` of a body part, `None` when the folder has none.
	pub fn part_mask(
		&mut self,
		folder: &str,
		picture: &str,
	) -> Option<&MaskAlpha> {
		let install = &self.install;
		self.masks
			.entry((folder.to_owned(), picture.to_owned()))
			.or_insert_with(|| read_mask(install, &format!("{folder}/{picture}.png")).ok())
			.as_ref()
	}
}

/// The pictures of one install.
pub struct ComposerPictures {
	install: PathBuf,
	/// The blood masks, the hole masks, by blood body part.
	pub blood_masks: HashMap<BloodBodyPart, MaskAlpha>,
	pub hole_masks: HashMap<BloodBodyPart, MaskAlpha>,
	pub blood_overlay: FloatPicture,
	pub dirt_overlay: FloatPicture,
	pub parts: PartMasks,
}

/// Reads the blood masks, hole masks and overlays of the install; the part masks are read when asked for.
pub fn load_composer_pictures(install: &Path) -> Result<ComposerPictures, String> {
	let mut blood_masks = HashMap::new();
	let mut hole_masks = HashMap::new();
	for part in BloodBodyPart::ALL {
		let file = format!("{BLOOD_MASK_PREFIX}{}.png", part.picture_name());
		blood_masks.insert(part, read_mask(install, &format!("{BLOOD_FOLDER}/{file}"))?);
		hole_masks.insert(part, read_mask(install, &format!("{HOLE_FOLDER}/{file}"))?);
	}
	Ok(ComposerPictures {
		install: install.to_path_buf(),
		blood_masks,
		hole_masks,
		blood_overlay: read_picture(install, &format!("{BLOOD_FOLDER}/{BLOOD_OVERLAY}"))?,
		dirt_overlay: read_picture(install, &format!("{BLOOD_FOLDER}/{DIRT_OVERLAY}"))?,
		parts: PartMasks::at(install),
	})
}

impl ComposerPictures {
	/// A picture of the install by its path below it (`media/textures/...png`), read in any letter case.
	pub fn read_texture(
		&self,
		relative: &str,
	) -> Result<FloatPicture, String> {
		read_picture(&self.install, relative)
	}
}

fn read_picture(
	install: &Path,
	relative: &str,
) -> Result<FloatPicture, String> {
	let path = find_file(install, relative).ok_or_else(|| format!("no file {relative}"))?;
	let bytes = std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let image = decode_png(&bytes).map_err(|e| format!("{relative}: {e}"))?;
	Ok(FloatPicture::from_rgba8(&image))
}

fn read_mask(
	install: &Path,
	relative: &str,
) -> Result<MaskAlpha, String> {
	let path = find_file(install, relative).ok_or_else(|| format!("no file {relative}"))?;
	let bytes = std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	decode_png(&bytes)
		.map(|image| MaskAlpha::of_picture(&image))
		.map_err(|e| format!("{relative}: {e}"))
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The names of the part mask pictures of the default folder (spec MM5: 14 of the 15 files; `Mask` is the fifteenth).
	const PART_PICTURES: [&str; 14] = [
		"Belt",
		"Chest",
		"Crotch",
		"Dress",
		"Head",
		"LeftArm",
		"LeftFoot",
		"LeftHand",
		"LeftLeg",
		"Waist",
		"RightArm",
		"RightFoot",
		"RightHand",
		"RightLeg",
	];

	fn install() -> Option<PathBuf> {
		pz_core::local_config::oracle_install()
			.ok()
			.filter(|path| path.join("media/textures/Body").is_dir())
	}

	#[test]
	fn the_masks_and_overlays_load_for_all_18_blood_body_parts() {
		let Some(install) = install() else {
			return;
		};
		let pictures = load_composer_pictures(&install).expect("the composer pictures load");
		assert_eq!(pictures.blood_masks.len(), 18);
		assert_eq!(pictures.hole_masks.len(), 18);
		let skin = (256, 256);
		for part in BloodBodyPart::ALL {
			for mask in [&pictures.blood_masks[&part], &pictures.hole_masks[&part]] {
				assert_eq!((mask.width, mask.height), skin, "{}", part.lua_name());
			}
			// every part can be bloodied; the hole pictures of some parts (the head) are empty
			assert!(
				pictures.blood_masks[&part].alpha.iter().any(|alpha| *alpha > 0.0),
				"{} has an empty blood mask",
				part.lua_name()
			);
		}
		assert_eq!((pictures.blood_overlay.width, pictures.dirt_overlay.height), skin);
	}

	#[test]
	fn the_default_folder_has_a_mask_for_every_part_picture() {
		let Some(install) = install() else {
			return;
		};
		let mut pictures = load_composer_pictures(&install).unwrap();
		for name in PART_PICTURES {
			let mask = pictures
				.parts.part_mask(DEFAULT_MASKS_FOLDER, name)
				.unwrap_or_else(|| panic!("no mask {name}"));
			assert!(mask.alpha.iter().any(|alpha| *alpha > 0.0), "{name} is empty");
		}
		assert!(pictures.parts.part_mask(DEFAULT_MASKS_FOLDER, "NoSuchPart").is_none());
	}
}
