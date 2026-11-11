//! The body mesh and the skin texture of a person. spec: render.models.assembly.001 MA1, render.models.materials.001 MM1.

/// The skinned body model of a person (the model scripts `MaleBody` and `FemaleBody`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyMesh {
	Male,
	Female,
}

impl BodyMesh {
	pub fn of_sex(female: bool) -> BodyMesh {
		if female {
			BodyMesh::Female
		} else {
			BodyMesh::Male
		}
	}

	/// The model name below `media/models_X`, lower case.
	pub fn model(self) -> &'static str {
		match self {
			BodyMesh::Male => "skinned/malebody",
			BodyMesh::Female => "skinned/femalebody",
		}
	}
}

/// How many skin files each person body has.
const SKINS_PER_BODY: u8 = 5;
/// The letter a male body's skin file gets when the character has body hair.
const BODY_HAIR_LETTER: char = 'a';

/// MM1: the skin file below `media/textures/Body` without its extension: `MaleBody01` to `FemaleBody05`; the index is clamped to the files, and
/// a man with body hair gets the letter `a` after the number.
pub fn skin_texture_name(
	female: bool,
	skin_index: u8,
	has_body_hair: bool,
) -> String {
	let number = skin_index.min(SKINS_PER_BODY - 1) + 1;
	if female {
		format!("FemaleBody{number:02}")
	} else if has_body_hair {
		format!("MaleBody{number:02}{BODY_HAIR_LETTER}")
	} else {
		format!("MaleBody{number:02}")
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_skin_files_are_numbered_from_one_and_a_hairy_man_gets_the_letter() {
		assert_eq!(skin_texture_name(false, 0, false), "MaleBody01");
		assert_eq!(skin_texture_name(false, 2, true), "MaleBody03a");
		assert_eq!(skin_texture_name(true, 4, true), "FemaleBody05");
		assert_eq!(skin_texture_name(true, 9, false), "FemaleBody05");
	}

	#[test]
	fn the_body_model_follows_the_sex() {
		assert_eq!(BodyMesh::of_sex(false).model(), "skinned/malebody");
		assert_eq!(BodyMesh::of_sex(true).model(), "skinned/femalebody");
	}
}
