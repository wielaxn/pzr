//! What a play did, for the run's report.

/// The report of a single-player game or a server session.
#[derive(Debug, Clone, Default)]
pub struct PlaySummary {
	/// `single-player` or `connect`.
	pub mode: &'static str,
	/// Ticks the simulation ran (single-player), or datagrams the session sent (connect).
	pub ticks: u64,
	/// Where the player stood last: x and y in squares, and the level.
	pub player: Option<[f64; 3]>,
	/// For a session: the phase of the login script it ended in.
	pub phase: Option<String>,
	/// For a session: the map chunks it received.
	pub chunks_loaded: usize,
}

impl PlaySummary {
	pub fn to_json(&self) -> serde_json::Value {
		serde_json::json!({
			"mode": self.mode,
			"ticks": self.ticks,
			"player": self.player,
			"phase": self.phase,
			"chunks_loaded": self.chunks_loaded,
		})
	}
}
