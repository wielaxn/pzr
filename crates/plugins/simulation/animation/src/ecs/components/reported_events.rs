//! Events reported to an actor since its action state machine last ran.

/// Names of events (in lower case) that came since the action state machine last ran: an `eventOccurred` condition holds in the next
/// evaluation and not in the one after (player-states PS5). An event the animator reports for one of its layers ("no node of this layer
/// passes", animation-state AS11) is seen by the state that plays in that layer only (AS26: the child state leaves on the event of *its*
/// layer); the layers count from 0, the root layer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportedEvents {
	names: Vec<String>,
	of_layers: Vec<(usize, String)>,
}

impl ReportedEvents {
	pub fn report(
		&mut self,
		name: &str,
	) {
		let lower = name.to_ascii_lowercase();
		if !self.names.contains(&lower) {
			self.names.push(lower);
		}
	}

	/// An event of one layer of the animator.
	pub fn report_in_layer(
		&mut self,
		layer: usize,
		name: &str,
	) {
		let lower = name.to_ascii_lowercase();
		if !self.of_layers.iter().any(|(at, reported)| *at == layer && *reported == lower) {
			self.of_layers.push((layer, lower));
		}
	}

	pub fn has(
		&self,
		name: &str,
	) -> bool {
		self.names.iter().any(|reported| reported.eq_ignore_ascii_case(name))
	}

	/// What the state that plays in a layer sees: the events of the actor and the events of that layer.
	pub fn seen_by_layer(
		&self,
		layer: usize,
	) -> ReportedEvents {
		let mut seen = ReportedEvents {
			names: self.names.clone(),
			of_layers: Vec::new(),
		};
		for (at, name) in &self.of_layers {
			if *at == layer {
				seen.report(name);
			}
		}
		seen
	}

	/// What a state that plays in no layer yet sees: the events of the actor.
	pub fn seen_by_actor_only(&self) -> ReportedEvents {
		ReportedEvents {
			names: self.names.clone(),
			of_layers: Vec::new(),
		}
	}

	pub fn is_empty(&self) -> bool {
		self.names.is_empty() && self.of_layers.is_empty()
	}

	/// The machine has seen them.
	pub fn clear(&mut self) {
		self.names.clear();
		self.of_layers.clear();
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn an_event_of_a_layer_is_seen_by_that_layer_and_an_event_of_the_actor_by_every_layer() {
		let mut events = ReportedEvents::default();
		events.report("Turn180Started");
		events.report_in_layer(0, "NoAnimConditionsPass");
		assert!(events.seen_by_layer(0).has("noanimconditionspass"));
		assert!(!events.seen_by_layer(1).has("NoAnimConditionsPass"));
		assert!(events.seen_by_layer(1).has("turn180started"));
		events.clear();
		assert!(events.is_empty());
	}
}
