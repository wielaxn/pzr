//! The deaths of characters, until the Lua layer has told the scripts (spec player-death PE3).

use pz_entities::hecs::Entity;

/// Something that happened in a character's death.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DeathReport {
	/// The kill call ran: the character's health reached 0. `OnCharacterDeath` fires, the hands are emptied and `OnPlayerDeath` fires.
	Killed {
		character: Entity,
		killer: Option<Entity>,
	},
}

/// The reports since the Lua layer last took them, in the order they happened.
#[derive(Debug, Default)]
pub struct DeathReports(Vec<DeathReport>);

impl DeathReports {
	pub fn push(
		&mut self,
		report: DeathReport,
	) {
		self.0.push(report);
	}

	/// Takes every report.
	pub fn take_all(&mut self) -> Vec<DeathReport> {
		std::mem::take(&mut self.0)
	}
}
