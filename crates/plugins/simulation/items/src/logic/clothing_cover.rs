//! What a worn item protects: the parts of the body it covers and its defense against bites, scratches and bullets at them
//! (spec: sim/clothing.md D1 and D2).

use pz_data_items::items::{ItemScript, KeyValue};

use crate::logic::script_values::number_or;

/// How many parts the covers know: the 17 parts of the body in the game's order, then the back.
pub const COVER_PART_COUNT: usize = 18;
/// The position of the neck among the parts (D1: the neck's defense is scaled by the item's neck modifier).
const NECK: usize = 9;
/// What an item's neck modifier is when its script has none (D1).
const DEFAULT_NECK_MODIFIER: f32 = 1.0;
/// Defense is a percent: a sum of layers is cut here (D3).
const MAX_DEFENSE: f32 = 100.0;
/// Whether an item can get holes when its script says nothing (the clothing getter answers true).
const DEFAULT_CAN_HAVE_HOLES: bool = true;

/// The three kinds of wound an item defends against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefenseKind {
	Bite,
	Scratch,
	Bullet,
}

/// The parts of the body, as positions of the covers (the order of the 17 parts, then the back).
mod part {
	pub const HAND_L: usize = 0;
	pub const HAND_R: usize = 1;
	pub const FOREARM_L: usize = 2;
	pub const FOREARM_R: usize = 3;
	pub const UPPER_ARM_L: usize = 4;
	pub const UPPER_ARM_R: usize = 5;
	pub const TORSO_UPPER: usize = 6;
	pub const TORSO_LOWER: usize = 7;
	pub const HEAD: usize = 8;
	pub const NECK: usize = 9;
	pub const GROIN: usize = 10;
	pub const UPPER_LEG_L: usize = 11;
	pub const UPPER_LEG_R: usize = 12;
	pub const LOWER_LEG_L: usize = 13;
	pub const LOWER_LEG_R: usize = 14;
	pub const FOOT_L: usize = 15;
	pub const FOOT_R: usize = 16;
	pub const BACK: usize = 17;
}

const TORSO_AND_BACK: [usize; 3] = [part::TORSO_UPPER, part::TORSO_LOWER, part::BACK];
const UPPER_ARMS: [usize; 2] = [part::UPPER_ARM_L, part::UPPER_ARM_R];
const FOREARMS: [usize; 2] = [part::FOREARM_L, part::FOREARM_R];
const UPPER_LEGS: [usize; 2] = [part::UPPER_LEG_L, part::UPPER_LEG_R];
const LOWER_LEGS: [usize; 2] = [part::LOWER_LEG_L, part::LOWER_LEG_R];

/// D2: the parts each word of a `BloodLocation` covers. A word not listed covers nothing.
fn parts_of_word(word: &str) -> Vec<usize> {
	let groups: &[&[usize]] = match word {
		"Head" | "FullHelmet" => &[&[part::HEAD]],
		"Neck" => &[&[part::NECK]],
		"UpperBody" => &[&[part::TORSO_UPPER]],
		"JumperNoSleeves" | "ShirtNoSleeves" => &[&TORSO_AND_BACK],
		"Shirt" => &[&TORSO_AND_BACK, &UPPER_ARMS],
		"Jumper" | "ShirtLongSleeves" => &[&TORSO_AND_BACK, &UPPER_ARMS, &FOREARMS],
		"Jacket" => &[&TORSO_AND_BACK, &UPPER_ARMS, &FOREARMS, &[part::NECK]],
		"LongJacket" => {
			&[&TORSO_AND_BACK, &UPPER_ARMS, &FOREARMS, &[part::NECK, part::GROIN], &UPPER_LEGS]
		}
		"Apron" => &[&[part::TORSO_UPPER, part::TORSO_LOWER], &UPPER_LEGS],
		"Trousers" => &[&[part::GROIN], &UPPER_LEGS, &LOWER_LEGS],
		"ShortsShort" => &[&[part::GROIN], &UPPER_LEGS],
		"Groin" => &[&[part::GROIN]],
		"Shoes" => &[&[part::FOOT_L, part::FOOT_R]],
		"Hands" => &[&[part::HAND_L, part::HAND_R]],
		"UpperArms" => &[&UPPER_ARMS],
		"Bag" => &[&[part::BACK]],
		"LowerLegs" => &[&LOWER_LEGS],
		"Hand_L" => &[&[part::HAND_L]],
		"Hand_R" => &[&[part::HAND_R]],
		"ForeArm_L" => &[&[part::FOREARM_L]],
		"ForeArm_R" => &[&[part::FOREARM_R]],
		"UpperArm_L" => &[&[part::UPPER_ARM_L]],
		"UpperArm_R" => &[&[part::UPPER_ARM_R]],
		"UpperLeg_L" => &[&[part::UPPER_LEG_L]],
		"UpperLeg_R" => &[&[part::UPPER_LEG_R]],
		"LowerLeg_L" => &[&[part::LOWER_LEG_L]],
		"LowerLeg_R" => &[&[part::LOWER_LEG_R]],
		_ => &[],
	};
	groups.iter().flat_map(|group| group.iter().copied()).collect()
}

/// The parts an item covers and its defenses, read from its script.
#[derive(Debug, Clone, PartialEq)]
pub struct ClothingCover {
	covers: [bool; COVER_PART_COUNT],
	/// The covered parts in the order the words of the blood location name them, each once (the order `getCoveredParts` lists them in).
	in_order: Vec<usize>,
	bite: f32,
	scratch: f32,
	bullet: f32,
	neck_modifier: f32,
	can_have_holes: bool,
}

impl ClothingCover {
	/// D1 and D2: the union of the parts of the words of `BloodLocation`, and the three defense keys (0 when absent).
	pub fn from_script(script: &ItemScript) -> ClothingCover {
		let mut covers = [false; COVER_PART_COUNT];
		let mut in_order = Vec::new();
		if let Some(KeyValue::List(words)) = script.key_value("bloodlocation") {
			for slot in words.iter().flat_map(|word| parts_of_word(word)) {
				if !covers[slot] {
					in_order.push(slot);
				}
				covers[slot] = true;
			}
		}
		ClothingCover {
			covers,
			in_order,
			bite: number_or(script, "bitedefense", 0.0),
			scratch: number_or(script, "scratchdefense", 0.0),
			bullet: number_or(script, "bulletdefense", 0.0),
			neck_modifier: number_or(script, "neckprotectionmodifier", DEFAULT_NECK_MODIFIER),
			can_have_holes: match script.key_value("canhaveholes") {
				Some(KeyValue::Boolean(on)) => *on,
				_ => DEFAULT_CAN_HAVE_HOLES,
			},
		}
	}

	/// Whether the item can get holes (the script's `CanHaveHoles`, true when it says nothing).
	pub fn can_have_holes(&self) -> bool {
		self.can_have_holes
	}

	/// D2: the covered parts as positions in the game's order of the parts (the back is 17), in the order the stock lists them.
	pub fn covered_parts(&self) -> &[usize] {
		&self.in_order
	}

	/// D2: how many parts the item covers (the back counts as one).
	pub fn covered_count(&self) -> usize {
		self.covers.iter().filter(|&&covered| covered).count()
	}

	/// D1: the script value of a kind of defense, before any part's modifier (0 when the script has none).
	pub fn script_defense(
		&self,
		kind: DefenseKind,
	) -> f32 {
		match kind {
			DefenseKind::Bite => self.bite,
			DefenseKind::Scratch => self.scratch,
			DefenseKind::Bullet => self.bullet,
		}
	}

	/// D1: the item's own defense at a part (0 for a part it does not cover or a position past the back); the neck's is scaled.
	pub fn defense_at(
		&self,
		kind: DefenseKind,
		part: usize,
	) -> f32 {
		if !self.covers.get(part).copied().unwrap_or(false) {
			return 0.0;
		}
		let value = self.script_defense(kind);
		if part == NECK {
			value * self.neck_modifier
		} else {
			value
		}
	}
}

/// D3: the defense of a part is the sum of the layers over it, at most 100.
pub fn layered_defense(layers: impl Iterator<Item = f32>) -> f32 {
	layers.sum::<f32>().min(MAX_DEFENSE)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::test_support::one;

	fn cover_of(keys: &str) -> ClothingCover {
		let loaded = one(&format!("module T {{ item A {{ {keys} }} }}"));
		ClothingCover::from_script(loaded.catalog.get("T.A").expect("the test item is defined"))
	}

	// D2: a long-sleeved jacket covers the torsos, back, arms and neck.
	#[test]
	fn a_jacket_covers_torso_back_arms_and_neck_and_not_the_legs() {
		let cover = cover_of("BloodLocation = Jacket, BiteDefense = 10, ScratchDefense = 20,");
		for covered in [part::TORSO_UPPER, part::BACK, part::FOREARM_L, part::NECK] {
			assert_eq!(cover.defense_at(DefenseKind::Bite, covered), 10.0);
			assert_eq!(cover.defense_at(DefenseKind::Scratch, covered), 20.0);
		}
		assert_eq!(cover.defense_at(DefenseKind::Bite, part::UPPER_LEG_L), 0.0);
		assert_eq!(cover.defense_at(DefenseKind::Bullet, part::TORSO_UPPER), 0.0);
	}

	// D1: the neck's defense is multiplied by the item's neck modifier.
	#[test]
	fn the_neck_is_scaled_by_the_neck_modifier() {
		let cover =
			cover_of("BloodLocation = Jacket, BiteDefense = 10, NeckProtectionModifier = 0.5,");
		assert_eq!(cover.defense_at(DefenseKind::Bite, part::NECK), 5.0);
		assert_eq!(cover.defense_at(DefenseKind::Bite, part::HEAD), 0.0);
	}

	// D2: several words are the union of their parts; an item with no location covers nothing.
	#[test]
	fn words_add_up_and_no_location_covers_nothing() {
		let cover = cover_of("BloodLocation = Trousers;Shirt, BiteDefense = 3,");
		assert_eq!(cover.defense_at(DefenseKind::Bite, part::LOWER_LEG_R), 3.0);
		assert_eq!(cover.defense_at(DefenseKind::Bite, part::UPPER_ARM_L), 3.0);
		assert_eq!(cover.defense_at(DefenseKind::Bite, part::FOREARM_L), 0.0);
		let bare = cover_of("BiteDefense = 3,");
		assert_eq!(bare.defense_at(DefenseKind::Bite, part::TORSO_UPPER), 0.0);
	}

	// D3: layers add and stop at 100.
	#[test]
	fn layers_add_and_stop_at_a_hundred() {
		assert_eq!(layered_defense([10.0, 20.0].into_iter()), 30.0);
		assert_eq!(layered_defense([80.0, 70.0].into_iter()), 100.0);
	}
}
