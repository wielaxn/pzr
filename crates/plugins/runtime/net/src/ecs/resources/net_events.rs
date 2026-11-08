//! What the server tells its owner, as a typed stream, and the counters behind it.

use std::collections::VecDeque;

use crate::types::events::{ServerEvent, ServerStats};

/// The events of the run not yet taken by the host, and the counters over all of them (a mailbox).
#[derive(Debug, Default)]
pub struct NetEvents {
	queue: VecDeque<ServerEvent>,
	stats: ServerStats,
}

impl NetEvents {
	/// Records an event: it is counted and queued.
	pub fn record(
		&mut self,
		event: ServerEvent,
	) {
		self.stats.count(&event.kind);
		self.queue.push_back(event);
	}

	/// The next event, oldest first.
	pub fn pop(&mut self) -> Option<ServerEvent> {
		self.queue.pop_front()
	}

	/// Counters so far.
	pub fn stats(&self) -> &ServerStats {
		&self.stats
	}

	/// Counts a client packet received.
	pub fn count_received(
		&mut self,
		type_id: u16,
	) {
		*self.stats.received.entry(type_id).or_insert(0) += 1;
	}

	/// Counts a server packet sent.
	pub fn count_sent(
		&mut self,
		type_id: u16,
	) {
		*self.stats.sent.entry(type_id).or_insert(0) += 1;
	}
}
