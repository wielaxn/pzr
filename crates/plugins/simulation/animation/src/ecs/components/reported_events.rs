//! Events reported to an actor since its action state machine last ran.

/// Names of events (in lower case) that came since the action state machine last ran: an `eventOccurred` condition holds in the next
/// evaluation and not in the one after (player-states PS5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportedEvents(pub Vec<String>);

impl ReportedEvents {
	pub fn report(
		&mut self,
		name: &str,
	) {
		let lower = name.to_ascii_lowercase();
		if !self.0.contains(&lower) {
			self.0.push(lower);
		}
	}

	pub fn has(
		&self,
		name: &str,
	) -> bool {
		self.0.iter().any(|reported| reported.eq_ignore_ascii_case(name))
	}
}
