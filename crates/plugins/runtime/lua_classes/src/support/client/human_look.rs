//! How the character of the creation screens looks as a human body: the hair and beard styles and colours, the skin and the body hair, and the
//! extra body pictures (stubble) the screens tick (spec/data/hair-voice.md, spec/sim/player-creation.md PF2).

/// The hair and beard colour of a description no screen has touched: black.
pub const BLACK: [f32; 3] = [0.0, 0.0, 0.0];
/// The body hair index of a look without body hair.
pub const NO_BODY_HAIR: i32 = -1;
/// The body hair index of a look with chest hair.
pub const CHEST_HAIR: i32 = 0;

// pzr:dev D123 there is one shared description, so one shared look; the stock keeps a look for every description
/// The look of the description.
#[derive(Clone, Debug, PartialEq)]
pub struct HumanLook {
	/// The hair style by name (`Short`); empty for bald.
	pub hair_model: String,
	/// The beard style by name; empty for none.
	pub beard_model: String,
	pub hair_colour: [f32; 3],
	pub beard_colour: [f32; 3],
	/// The colours the character was born with, which a dye does not change.
	pub natural_hair_colour: [f32; 3],
	pub natural_beard_colour: [f32; 3],
	/// The skin picture, counted from 0.
	pub skin_index: i32,
	pub body_hair_index: i32,
	/// The item types of the extra body pictures worn (`Base.M_Hair_Stubble`).
	pub body_visuals: Vec<String>,
	/// Whether the hair is not attached to a hat's model.
	pub non_attached_hair: bool,
}

impl Default for HumanLook {
	fn default() -> Self {
		HumanLook {
			hair_model: String::new(),
			beard_model: String::new(),
			hair_colour: BLACK,
			beard_colour: BLACK,
			natural_hair_colour: BLACK,
			natural_beard_colour: BLACK,
			skin_index: 0,
			body_hair_index: NO_BODY_HAIR,
			body_visuals: Vec::new(),
			non_attached_hair: false,
		}
	}
}

impl HumanLook {
	/// Whether the extra body picture of this item type is on.
	pub fn has_body_visual(
		&self,
		item_type: &str,
	) -> bool {
		self.body_visuals.iter().any(|held| held == item_type)
	}

	/// Puts the extra body picture on; nothing changes when it is on already.
	pub fn add_body_visual(
		&mut self,
		item_type: &str,
	) {
		if !self.has_body_visual(item_type) {
			self.body_visuals.push(item_type.to_owned());
		}
	}

	/// Takes the extra body picture off.
	pub fn remove_body_visual(
		&mut self,
		item_type: &str,
	) {
		self.body_visuals.retain(|held| held != item_type);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_body_picture_is_on_once_and_comes_off_by_its_type() {
		let mut look = HumanLook::default();
		look.add_body_visual("Base.M_Hair_Stubble");
		look.add_body_visual("Base.M_Hair_Stubble");
		assert_eq!(look.body_visuals.len(), 1);
		assert!(look.has_body_visual("Base.M_Hair_Stubble"));
		look.remove_body_visual("Base.M_Hair_Stubble");
		assert!(!look.has_body_visual("Base.M_Hair_Stubble"));
	}
}
