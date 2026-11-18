//! The skin a zombie's body wears.

use crate::logic::skin::zombie_skin_texture_name;

/// The skin of a zombie: which of the four it wears and how far it has rotted (render/models-materials MM1, MM2). The look builder reads it with
/// the zombie's sex to name the body texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZombieSkin {
	pub index: u8,
	pub rot_stage: u8,
}

impl ZombieSkin {
	/// The name of the skin's texture file for a body of that sex.
	pub fn texture_name(
		&self,
		female: bool,
	) -> String {
		zombie_skin_texture_name(female, self.index, self.rot_stage)
	}
}
