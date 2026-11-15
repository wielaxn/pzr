//! Made by `player_vault_start`: the vaults that begin in this tick.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

use crate::logic::gait::Gait;
use crate::types::{VaultOutcome, VaultTravel};

/// A vault that begins in this tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultStart {
	pub travel: VaultTravel,
	pub outcome: VaultOutcome,
	/// The gait the character entered in: run or sprint.
	pub gait: Gait,
}

/// Made by `player_vault_start`: one entry for each player that vaults a fence from this tick on. The animation plugin starts the climb
/// state from it. None survives the tick.
#[derive(Debug, Default)]
pub struct VaultStarts(pub Vec<(Entity, VaultStart)>);

impl Handoff for VaultStarts {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
