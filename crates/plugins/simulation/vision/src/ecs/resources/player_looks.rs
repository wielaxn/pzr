//! What the renderer takes of each player's look: the unlagged look of this update and the lagged view the flags come from.

use pz_core::LocalPlayerId;

use crate::logic::look::ViewMoment;
use crate::logic::viewer::{LookDirection, ViewPoint};

/// One player's look in one update (V37 f).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerLook {
	/// The place of this update.
	pub position: ViewPoint,
	/// The look vector of this update, not lagged: the axis of the vision polygon's shadow (V37 f).
	pub look: LookDirection,
	/// The view the flags were worked out from, the age of VS1 b (about 90 ms) older than the update of its renewal: what the lit squares, the fading characters and the seen memory
	/// follow (V37 e, f).
	pub flagged: ViewMoment,
}

/// The look of every player that has a view history, written by `publish_player_looks` once per update after the flags are worked out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerLooks {
	looks: Vec<(LocalPlayerId, PlayerLook)>,
}

impl PlayerLooks {
	pub fn clear(&mut self) {
		self.looks.clear();
	}

	pub fn set(
		&mut self,
		player: LocalPlayerId,
		look: PlayerLook,
	) {
		self.looks.push((player, look));
	}

	/// The look of a player this update; `None` when the player has no looking viewer (no animated pose gives its look).
	pub fn of(
		&self,
		player: LocalPlayerId,
	) -> Option<&PlayerLook> {
		self.looks.iter().find(|(id, _)| *id == player).map(|(_, look)| look)
	}
}
