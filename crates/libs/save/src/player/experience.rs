//! Traits, skills and experience of a player (spec save.player.tail.001, D10).

use crate::error::SaveResult;
use crate::reader::Reader;
use crate::save_string::SaveString;
use crate::writer::Writer;

/// Experience points in one skill.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillExperience {
	/// The skill's name.
	pub perk: SaveString,
	/// Experience points.
	pub experience: f32,
}

/// The level of one skill.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillLevel {
	/// The skill's name.
	pub perk: SaveString,
	/// The level.
	pub level: i32,
}

/// How fast a skill gains experience, and between which levels the rate applies.
#[derive(Debug, Clone, PartialEq)]
pub struct SkillMultiplier {
	/// The skill's name.
	pub perk: SaveString,
	/// The experience multiplier.
	pub multiplier: f32,
	/// First level it applies to.
	pub minimum_level: i8,
	/// Last level it applies to.
	pub maximum_level: i8,
}

/// A player's traits and skills.
#[derive(Debug, Clone, PartialEq)]
pub struct Experience {
	/// The traits (`base:brave`).
	pub traits: Vec<SaveString>,
	/// Total experience points.
	pub total_experience: f32,
	/// Character level.
	pub level: i32,
	/// The last level reached.
	pub last_level: i32,
	/// Experience per skill.
	pub skill_experience: Vec<SkillExperience>,
	/// Level per skill.
	pub skill_levels: Vec<SkillLevel>,
	/// Experience multipliers per skill.
	pub multipliers: Vec<SkillMultiplier>,
}

impl Experience {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		Ok(Self {
			traits: reader.list_i32("trait count", |r| r.text())?,
			total_experience: reader.f32()?,
			level: reader.i32()?,
			last_level: reader.i32()?,
			skill_experience: reader.list_i32("skill experience count", |r| {
				Ok(SkillExperience {
					perk: r.text()?,
					experience: r.f32()?,
				})
			})?,
			skill_levels: reader.list_i32("skill level count", |r| {
				Ok(SkillLevel {
					perk: r.text()?,
					level: r.i32()?,
				})
			})?,
			multipliers: reader.list_i32("skill multiplier count", |r| {
				Ok(SkillMultiplier {
					perk: r.text()?,
					multiplier: r.f32()?,
					minimum_level: r.i8()?,
					maximum_level: r.i8()?,
				})
			})?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.list_i32(&self.traits, "traits", |w, name| w.text(name))?;
		writer.f32(self.total_experience);
		writer.i32(self.level);
		writer.i32(self.last_level);
		writer.list_i32(&self.skill_experience, "skill experience", |w, skill| {
			w.text(&skill.perk)?;
			w.f32(skill.experience);
			Ok(())
		})?;
		writer.list_i32(&self.skill_levels, "skill levels", |w, skill| {
			w.text(&skill.perk)?;
			w.i32(skill.level);
			Ok(())
		})?;
		writer.list_i32(&self.multipliers, "skill multipliers", |w, skill| {
			w.text(&skill.perk)?;
			w.f32(skill.multiplier);
			w.i8(skill.minimum_level);
			w.i8(skill.maximum_level);
			Ok(())
		})
	}
}
