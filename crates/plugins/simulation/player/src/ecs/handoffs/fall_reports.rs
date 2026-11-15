//! Made by `player_height`: what the falls of this tick tell the animation.

use pz_entities::Handoff;
use pz_entities::hecs::Entity;

use crate::types::{FallSeverity, Landing};

/// What a fall tells the animation in one tick (player-traversal TV24, TV37).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FallReport {
	/// The character counts as falling and is in the air; the severity of the speed it has.
	Airborne {
		severity: FallSeverity,
	},
	/// The character that counted as falling landed.
	Landed(Landing),
}

/// Made by `player_height`: one entry for each player whose fall changed the animation's variables in this tick. The animation plugin sets
/// `bFalling`, `FallSpeedSeverity` and the landing flags from it. None survives the tick.
#[derive(Debug, Default)]
pub struct FallReports(pub Vec<(Entity, FallReport)>);

impl Handoff for FallReports {
	fn clear(&mut self) {
		self.0.clear();
	}

	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
