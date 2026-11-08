//! The survivor description: who a character is (spec save.character.head.001, D6).

use crate::error::SaveResult;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// A starting skill bonus of a profession or trait.
#[derive(Debug, Clone, PartialEq)]
pub struct PerkBoost {
	/// The skill's name.
	pub perk: SaveString,
	/// The levels it adds.
	pub level: i32,
}

/// Name, look-alike model, gender, profession and voice of a character.
#[derive(Debug, Clone, PartialEq)]
pub struct SurvivorDescription {
	/// The description's own id.
	pub id: i32,
	/// First name.
	pub forename: SaveString,
	/// Last name.
	pub surname: SaveString,
	/// The torso clothing model name.
	pub torso: SaveString,
	/// 1 for female, 0 for male.
	pub gender: i32,
	/// The profession's registry name (`base:unemployed`).
	pub profession: SaveString,
	/// The extra list, present when the file's has-extra word is non-zero.
	pub extra: Option<Vec<SaveString>>,
	/// Skill boosts.
	pub boosts: Vec<PerkBoost>,
	/// Voice prefix (`VoiceMale`).
	pub voice_prefix: SaveString,
	/// Voice pitch.
	pub voice_pitch: f32,
	/// Voice type.
	pub voice_type: i32,
}

impl SurvivorDescription {
	pub(crate) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let id = reader.i32()?;
		let forename = reader.text()?;
		let surname = reader.text()?;
		let torso = reader.text()?;
		let gender = reader.i32()?;
		let profession = reader.text()?;
		let has_extra = reader.i32()? != 0;
		let extra = read_when(has_extra, || {
			reader.list_i32("survivor extra count", |r| r.text())
		})?;
		let boosts = reader.list_i32("survivor boost count", |r| {
			Ok(PerkBoost {
				perk: r.text()?,
				level: r.i32()?,
			})
		})?;
		Ok(Self {
			id,
			forename,
			surname,
			torso,
			gender,
			profession,
			extra,
			boosts,
			voice_prefix: reader.text()?,
			voice_pitch: reader.f32()?,
			voice_type: reader.i32()?,
		})
	}

	pub(crate) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.i32(self.id);
		writer.text(&self.forename)?;
		writer.text(&self.surname)?;
		writer.text(&self.torso)?;
		writer.i32(self.gender);
		writer.text(&self.profession)?;
		writer.i32(self.extra.is_some() as i32);
		if let Some(extra) = &self.extra {
			writer.list_i32(extra, "survivor extra count", |w, text| w.text(text))?;
		}
		writer.list_i32(&self.boosts, "survivor boost count", |w, boost| {
			w.text(&boost.perk)?;
			w.i32(boost.level);
			Ok(())
		})?;
		writer.text(&self.voice_prefix)?;
		writer.f32(self.voice_pitch);
		writer.i32(self.voice_type);
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn description() -> SurvivorDescription {
		SurvivorDescription {
			id: 7,
			forename: "Sim".into(),
			surname: "Bot".into(),
			torso: "Base_Torso".into(),
			gender: 0,
			profession: "base:unemployed".into(),
			extra: None,
			boosts: vec![PerkBoost {
				perk: "Fitness".into(),
				level: 3,
			}],
			voice_prefix: "VoiceMale".into(),
			voice_pitch: 0.5,
			voice_type: 1,
		}
	}

	fn round_trip(value: &SurvivorDescription) -> Vec<u8> {
		let mut writer = Writer::new();
		value.write(&mut writer).unwrap();
		let bytes = writer.into_bytes();
		let mut reader = Reader::new(&bytes);
		assert_eq!(&SurvivorDescription::read(&mut reader).unwrap(), value);
		reader.expect_end().unwrap();
		bytes
	}

	#[test]
	fn description_round_trips_with_and_without_the_extra_list() {
		let plain = description();
		round_trip(&plain);
		let with_extra = SurvivorDescription {
			extra: Some(vec!["a".into(), "b".into()]),
			..plain
		};
		round_trip(&with_extra);
	}

	#[test]
	fn an_empty_extra_list_is_kept_apart_from_no_list() {
		let empty = SurvivorDescription {
			extra: Some(vec![]),
			..description()
		};
		let bytes = round_trip(&empty);
		let without = round_trip(&description());
		assert_eq!(bytes.len(), without.len() + 4);
	}
}
