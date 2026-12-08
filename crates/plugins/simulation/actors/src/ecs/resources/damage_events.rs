//! What the bodies lost in an update, by cause, until the Lua layer has told the scripts (`OnPlayerGetDamage`).

use pz_entities::hecs::Entity;

use crate::logic::body_health::general_losses::DamageEvent;

/// The losses of health the body updates reported since the host last took them.
#[derive(Debug, Default)]
pub struct DamageEvents(Vec<(Entity, DamageEvent)>);

impl DamageEvents {
	pub fn record(
		&mut self,
		character: Entity,
		losses: Vec<DamageEvent>,
	) {
		self.0.extend(losses.into_iter().map(|loss| (character, loss)));
	}

	/// Takes every report, in the order they were made.
	pub fn take_all(&mut self) -> Vec<(Entity, DamageEvent)> {
		std::mem::take(&mut self.0)
	}
}
