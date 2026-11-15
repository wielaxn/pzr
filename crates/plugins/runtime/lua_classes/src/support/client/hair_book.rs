//! The hair styles of the install, read the first time a style is asked for (spec/data/hair-voice.md H1 to H7), and the objects handed out for them.

use std::path::Path;

use pz_data_appearance::beard::{
	BEARD_STYLES_PATH, BeardStyle, BeardStyles, read_beard_styles_file,
};
use pz_data_appearance::hair::{
	HAIR_STYLES_PATH, HairStyle, HairStyles, Sex, read_hair_styles_file,
};
use pz_data_appearance::text_order::compare_utf16;
use pz_data_appearance::voice::{
	VOICE_STYLES_PATH, VoiceStyle, VoiceStyles, read_voice_styles_file,
};

/// The hair and beard styles of one client, and whether they were read.
#[derive(Default)]
pub struct HairBook {
	read: bool,
	styles: HairStyles,
	beards: BeardStyles,
	voices: VoiceStyles,
}

/// One style as an object holds it: the list it is in and its place in that list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StyleRef {
	pub female: bool,
	pub index: usize,
}

impl StyleRef {
	fn sex(self) -> Sex {
		if self.female {
			Sex::Female
		} else {
			Sex::Male
		}
	}
}

impl HairBook {
	/// Reads the install's styles once.
	// pzr:dev D487 only the game's own hair and beard style files are read; the styles a mod adds or replaces are not in the lists the Lua gets
	pub fn load_once(
		&mut self,
		install: Option<&Path>,
	) {
		if self.read {
			return;
		}
		self.read = true;
		let text =
			install.and_then(|root| std::fs::read_to_string(root.join(HAIR_STYLES_PATH)).ok());
		if let Some(file) = text.as_deref().and_then(read_hair_styles_file) {
			self.styles.add_game_styles(file);
		}
		let beards =
			install.and_then(|root| std::fs::read_to_string(root.join(BEARD_STYLES_PATH)).ok());
		if let Some(file) = beards.as_deref().and_then(read_beard_styles_file) {
			self.beards.add_game_styles(file);
		}
		let voices =
			install.and_then(|root| std::fs::read_to_string(root.join(VOICE_STYLES_PATH)).ok());
		if let Some(file) = voices.as_deref().and_then(read_voice_styles_file) {
			self.voices.add_game_styles(file);
		}
	}

	/// The voice style at a place of the list (the list starts with the unnamed style that is not in the file).
	pub fn voice(
		&self,
		index: usize,
	) -> Option<&VoiceStyle> {
		self.voices.styles().get(index)
	}

	// pzr:dev D634 the voice styles are sorted by their name, not by the translated text the stock sorts by (the two are the same in English); the language folders' voice texts are not read
	/// The places of the voice styles that have a name, sorted by name (spec/data/hair-voice.md H8: a style with no name is left out).
	pub fn named_voice_places(&self) -> Vec<usize> {
		let mut named: Vec<(usize, &str)> = self
			.voices
			.styles()
			.iter()
			.enumerate()
			.filter(|(_, style)| !style.name.is_empty())
			.map(|(place, style)| (place, style.name.as_str()))
			.collect();
		named.sort_by(|(_, a), (_, b)| compare_utf16(a, b));
		named.into_iter().map(|(place, _)| place).collect()
	}

	/// B2: the first beard style that goes by the asked name, as its place in the list.
	pub fn find_beard(
		&self,
		name: &str,
	) -> Option<usize> {
		let found = self.beards.find(name)?;
		self.beards.styles().iter().position(|candidate| std::ptr::eq(candidate, found))
	}

	/// The beard style at a place of the list.
	pub fn beard(
		&self,
		index: usize,
	) -> Option<&BeardStyle> {
		self.beards.styles().get(index)
	}

	/// The names of the styles of a sex in list order.
	pub fn hair_style_names(
		&self,
		female: bool,
	) -> Vec<String> {
		self.styles
			.list(if female {
				Sex::Female
			} else {
				Sex::Male
			})
			.iter()
			.map(|style| style.name.clone())
			.collect()
	}

	/// The names of the beard styles in list order.
	pub fn beard_style_names(&self) -> Vec<String> {
		self.beards.styles().iter().map(|style| style.name.clone()).collect()
	}

	/// How many beard styles the list has.
	pub fn beard_count(&self) -> usize {
		self.beards.styles().len()
	}

	/// The style an object stands for.
	pub fn style(
		&self,
		at: StyleRef,
	) -> Option<&HairStyle> {
		self.styles.list(at.sex()).get(at.index)
	}

	/// H6: the first style of the list of a sex that goes by the asked name.
	pub fn find(
		&self,
		female: bool,
		name: &str,
	) -> Option<StyleRef> {
		let sex = if female {
			Sex::Female
		} else {
			Sex::Male
		};
		let found = self.styles.find(sex, name)?;
		self.position_in(sex, found).map(|index| StyleRef {
			female,
			index,
		})
	}

	/// H4: how many styles a sex's list has.
	pub fn count(
		&self,
		female: bool,
	) -> usize {
		self.styles
			.list(if female {
				Sex::Female
			} else {
				Sex::Male
			})
			.len()
	}

	/// H5: the style shown under a hat of the category, if any.
	pub fn alternate_for_hat(
		&self,
		style: StyleRef,
		category: &str,
	) -> Option<StyleRef> {
		let own = self.style(style)?;
		let found = self.styles.alternate_for_hat(own, category)?;
		let sex = style.sex();
		self.position_in(sex, found).map(|index| StyleRef {
			female: style.female,
			index,
		})
	}

	fn position_in(
		&self,
		sex: Sex,
		style: &HairStyle,
	) -> Option<usize> {
		self.styles.list(sex).iter().position(|candidate| std::ptr::eq(candidate, style))
	}
}
