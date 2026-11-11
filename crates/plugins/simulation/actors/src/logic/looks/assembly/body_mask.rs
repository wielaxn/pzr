//! Which parts of the body the worn clothes leave visible. spec: render.models.materials.001 MM5, render.models.assembly.001 MA7.

use pz_data_appearance::clothing_item::ClothingItemAsset;

/// The folder name that says a garment hides no part of the body.
const NO_MASKS_FOLDER: &str = "none";

/// The 16 parts of the character mask, numbered as the `m_Masks` lists write them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BodyPart {
	Head = 0,
	Torso = 1,
	Pelvis = 2,
	LeftArm = 3,
	LeftHand = 4,
	RightArm = 5,
	RightHand = 6,
	LeftLeg = 7,
	LeftFoot = 8,
	RightLeg = 9,
	RightFoot = 10,
	Dress = 11,
	Chest = 12,
	Waist = 13,
	Belt = 14,
	Crotch = 15,
}

impl BodyPart {
	pub const ALL: [BodyPart; 16] = [
		BodyPart::Head,
		BodyPart::Torso,
		BodyPart::Pelvis,
		BodyPart::LeftArm,
		BodyPart::LeftHand,
		BodyPart::RightArm,
		BodyPart::RightHand,
		BodyPart::LeftLeg,
		BodyPart::LeftFoot,
		BodyPart::RightLeg,
		BodyPart::RightFoot,
		BodyPart::Dress,
		BodyPart::Chest,
		BodyPart::Waist,
		BodyPart::Belt,
		BodyPart::Crotch,
	];

	/// The part a number of an `m_Masks` list stands for.
	pub fn from_number(number: i32) -> Option<BodyPart> {
		BodyPart::ALL.get(usize::try_from(number).ok()?).copied()
	}

	/// The name of the mask picture of the part (`<folder>/<name>.png`); Torso and Pelvis have none, their two parts do.
	pub fn picture_name(self) -> Option<&'static str> {
		match self {
			BodyPart::Head => Some("Head"),
			BodyPart::LeftArm => Some("LeftArm"),
			BodyPart::LeftHand => Some("LeftHand"),
			BodyPart::RightArm => Some("RightArm"),
			BodyPart::RightHand => Some("RightHand"),
			BodyPart::LeftLeg => Some("LeftLeg"),
			BodyPart::LeftFoot => Some("LeftFoot"),
			BodyPart::RightLeg => Some("RightLeg"),
			BodyPart::RightFoot => Some("RightFoot"),
			BodyPart::Dress => Some("Dress"),
			BodyPart::Chest => Some("Chest"),
			BodyPart::Waist => Some("Waist"),
			BodyPart::Belt => Some("Belt"),
			BodyPart::Crotch => Some("Crotch"),
			BodyPart::Torso | BodyPart::Pelvis => None,
		}
	}
}

/// The parts that some clothes hid.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BodyPartMask {
	hidden: u16,
}

impl BodyPartMask {
	/// Hides a part; hiding the torso (the pelvis) hides its two parts too.
	pub fn hide(
		&mut self,
		part: BodyPart,
	) {
		self.hidden |= 1 << part as u16;
		match part {
			BodyPart::Torso => {
				self.hide(BodyPart::Chest);
				self.hide(BodyPart::Waist);
			}
			BodyPart::Pelvis => {
				self.hide(BodyPart::Belt);
				self.hide(BodyPart::Crotch);
			}
			_ => {}
		}
	}

	/// The parts that have a mask picture and are visible, in the order of the part numbers.
	pub fn visible_pictures(&self) -> Vec<&'static str> {
		BodyPart::ALL
			.iter()
			.filter(|part| self.is_visible(**part))
			.filter_map(|part| part.picture_name())
			.collect()
	}

	/// Hides the parts the garment's `m_Masks` list names; a garment whose mask folder is `none` hides nothing (MM7).
	pub fn hide_for_garment(
		&mut self,
		asset: &ClothingItemAsset,
	) {
		let hides_nothing = asset
			.masks_folder
			.as_deref()
			.is_some_and(|folder| folder.trim().eq_ignore_ascii_case(NO_MASKS_FOLDER));
		if hides_nothing {
			return;
		}
		for part in asset.masks.iter().filter_map(|number| BodyPart::from_number(*number)) {
			self.hide(part);
		}
	}

	fn is_hidden(
		&self,
		part: BodyPart,
	) -> bool {
		self.hidden & (1 << part as u16) != 0
	}

	/// MM5: a part is visible unless some clothes hid it; the torso (the pelvis) counts as visible only when both its parts are.
	pub fn is_visible(
		&self,
		part: BodyPart,
	) -> bool {
		let own = !self.is_hidden(part);
		match part {
			BodyPart::Torso => {
				own && self.is_visible(BodyPart::Chest) && self.is_visible(BodyPart::Waist)
			}
			BodyPart::Pelvis => {
				own && self.is_visible(BodyPart::Belt) && self.is_visible(BodyPart::Crotch)
			}
			_ => own,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn garment(
		masks: &[i32],
		folder: &str,
	) -> ClothingItemAsset {
		let mut asset = ClothingItemAsset::failed("Shirt", "g");
		asset.masks = masks.to_vec();
		asset.masks_folder = Some(folder.to_owned());
		asset
	}

	#[test]
	fn a_part_is_visible_until_a_garment_masks_it() {
		let mut mask = BodyPartMask::default();
		assert!(BodyPart::ALL.iter().all(|part| mask.is_visible(*part)));
		mask.hide_for_garment(&garment(&[0, 12], "media/textures/Body/Masks"));
		assert!(!mask.is_visible(BodyPart::Head) && !mask.is_visible(BodyPart::Chest));
		assert!(mask.is_visible(BodyPart::Waist) && mask.is_visible(BodyPart::LeftArm));
	}

	#[test]
	fn the_torso_is_visible_only_when_the_chest_and_the_waist_are() {
		let mut mask = BodyPartMask::default();
		mask.hide(BodyPart::Waist);
		assert!(!mask.is_visible(BodyPart::Torso) && mask.is_visible(BodyPart::Chest));
		mask.hide(BodyPart::Crotch);
		assert!(!mask.is_visible(BodyPart::Pelvis));
	}

	#[test]
	fn hiding_the_torso_hides_the_chest_and_the_waist_and_the_pictures_follow_the_visible_parts() {
		let mut mask = BodyPartMask::default();
		mask.hide(BodyPart::Torso);
		assert!(!mask.is_visible(BodyPart::Chest) && !mask.is_visible(BodyPart::Waist));
		let pictures = mask.visible_pictures();
		assert!(!pictures.contains(&"Chest") && pictures.contains(&"Head") && pictures.len() == 12);
	}

	#[test]
	fn a_garment_with_the_folder_none_hides_nothing_and_unknown_numbers_are_ignored() {
		let mut mask = BodyPartMask::default();
		mask.hide_for_garment(&garment(&[0, 1], "None"));
		mask.hide_for_garment(&garment(&[99, -1], "media/textures/Body/Masks"));
		assert!(BodyPart::ALL.iter().all(|part| mask.is_visible(*part)));
	}
}
