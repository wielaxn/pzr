//! What a dead player's body knows besides its container: that it is a player's, when it died and when it stands up (spec player-death PE6, PE7).

use std::collections::HashMap;

use pz_items::inventory::BodyId;

/// The facts of one body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerBodyFacts {
	/// The world age in hours at the kill.
	pub death_time_hours: f64,
	/// Game hours after the death at which the body stands up as a zombie, or -1 when it does not.
	pub reanimate_time_hours: f32,
}

/// The bodies of dead players by number.
#[derive(Debug, Default)]
pub struct PlayerBodies(HashMap<BodyId, PlayerBodyFacts>);

impl PlayerBodies {
	pub fn record(
		&mut self,
		body: BodyId,
		facts: PlayerBodyFacts,
	) {
		self.0.insert(body, facts);
	}

	/// The facts of a player's body; `None` for a body that is no player's.
	pub fn facts(
		&self,
		body: BodyId,
	) -> Option<PlayerBodyFacts> {
		self.0.get(&body).copied()
	}
}
