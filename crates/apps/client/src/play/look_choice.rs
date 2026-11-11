//! What the single-player character is asked to look like: the outfit, and the test switches of the command line on top of it.

use pz_render_shared::character_model::BodySex;

/// The look the command line asks for.
// pzr:ext D170 the make-up, hair and sex of the single-player character can be chosen for a test run; the stock has character creation for that
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LookChoice {
	/// The outfit the player is dressed in; none leaves the body unclothed.
	pub outfit: Option<String>,
	/// The names of the shipped table `MakeUpDefinitions.makeup` worn after the outfit, each at its item's body location.
	pub make_up: Vec<String>,
	/// A hair style of the install's list; none keeps the fixed style.
	pub hair_style: Option<String>,
	/// A woman's body, hair list and outfit entry instead of the fixed man's.
	pub female: bool,
}

impl LookChoice {
	/// A man in the outfit, with the fixed hair and no make-up.
	pub fn in_outfit(outfit: &str) -> LookChoice {
		LookChoice {
			outfit: Some(outfit.to_owned()),
			make_up: Vec::new(),
			hair_style: None,
			female: false,
		}
	}

	/// The body the renderer draws.
	pub fn body_sex(&self) -> BodySex {
		if self.female {
			BodySex::Female
		} else {
			BodySex::Male
		}
	}

	/// Whether the character needs a look of its own: without an outfit or any choice it is the plain skin of the body model.
	pub fn needs_look(&self) -> bool {
		self.outfit.is_some()
			|| !self.make_up.is_empty()
			|| self.hair_style.is_some()
			|| self.female
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_character_with_no_outfit_and_no_choice_needs_no_look() {
		let mut choice = LookChoice::in_outfit("Generic01");
		assert!(choice.needs_look());
		choice.outfit = None;
		assert!(!choice.needs_look());
		choice.make_up.push("LipsRed".to_owned());
		assert!(choice.needs_look());
	}
}
