//! Receive-side bookkeeping with 24-bit wrapping counters: which reliable indices were already seen, and holding
//! ordered messages until the earlier ones have arrived (spec T6.3, T6.5, E3.2, checksum-and-loss L4).

use std::collections::{BTreeMap, BTreeSet};

const COUNTER_MASK: u32 = 0x00FF_FFFF;
/// Counters are 24 bits wide; a number less than half the range ahead is "newer", otherwise "older".
const HALF_RANGE: u32 = 1 << 23;

/// How far `index` is ahead of `base`, counting around the 24-bit wrap.
fn distance_ahead(
	base: u32,
	index: u32,
) -> u32 {
	index.wrapping_sub(base) & COUNTER_MASK
}

fn next_counter(value: u32) -> u32 {
	(value + 1) & COUNTER_MASK
}

/// Remembers reliable indices already received, so a repeated frame is delivered once (spec L4: duplicates are
/// acknowledged again and delivered once).
#[derive(Debug, Default)]
pub struct SeenReliable {
	/// Every index before this one has been seen.
	next_expected: u32,
	/// Indices seen ahead of `next_expected` (a frame was lost or is late).
	seen_ahead: BTreeSet<u32>,
}

impl SeenReliable {
	/// Records an index. Returns false when it was seen before.
	pub fn accept(
		&mut self,
		index: u32,
	) -> bool {
		let ahead = distance_ahead(self.next_expected, index);
		if ahead >= HALF_RANGE {
			return false;
		}
		if ahead > 0 {
			return self.seen_ahead.insert(index);
		}
		self.next_expected = next_counter(self.next_expected);
		while self.seen_ahead.remove(&self.next_expected) {
			self.next_expected = next_counter(self.next_expected);
		}
		true
	}
}

/// One ordering channel: messages come out in ordering-index order, each exactly once.
#[derive(Debug, Default)]
pub struct OrderedChannel {
	next_index: u32,
	held: BTreeMap<u32, Vec<u8>>,
}

impl OrderedChannel {
	/// Takes a message with its ordering index and returns the messages now deliverable, in order. A message
	/// older than the channel's position is a repeat and gives nothing. `max_held` bounds the messages kept back.
	pub fn accept(
		&mut self,
		index: u32,
		message: Vec<u8>,
		max_held: usize,
	) -> Vec<Vec<u8>> {
		let ahead = distance_ahead(self.next_index, index);
		if ahead >= HALF_RANGE {
			return Vec::new();
		}
		if ahead > 0 {
			if self.held.len() < max_held {
				self.held.insert(index, message);
			}
			return Vec::new();
		}
		let mut ready = vec![message];
		self.next_index = next_counter(self.next_index);
		while let Some(next) = self.held.remove(&self.next_index) {
			ready.push(next);
			self.next_index = next_counter(self.next_index);
		}
		ready
	}

	/// Messages waiting for an earlier one.
	pub fn held_count(&self) -> usize {
		self.held.len()
	}
}

/// Keeps only the newest of a sequenced stream: an older or repeated message is dropped (spec T7.2, public docs).
#[derive(Debug, Default)]
pub struct NewestOnly {
	last: Option<u32>,
}

impl NewestOnly {
	/// True when the message is newer than every one delivered before.
	pub fn accept(
		&mut self,
		index: u32,
	) -> bool {
		let newer = match self.last {
			None => true,
			Some(last) => {
				let ahead = distance_ahead(last, index);
				ahead > 0 && ahead < HALF_RANGE
			}
		};
		if newer {
			self.last = Some(index);
		}
		newer
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_repeated_reliable_index_is_refused() {
		let mut seen = SeenReliable::default();
		assert!(seen.accept(0));
		assert!(!seen.accept(0));
		assert!(seen.accept(2));
		assert!(!seen.accept(2));
		assert!(seen.accept(1));
		assert!(!seen.accept(1));
		assert!(!seen.accept(2), "the gap closed, so 2 counts as old");
	}

	#[test]
	fn reliable_indices_keep_working_across_the_24_bit_wrap() {
		let mut seen = SeenReliable {
			next_expected: COUNTER_MASK,
			..SeenReliable::default()
		};
		assert!(seen.accept(COUNTER_MASK));
		assert!(seen.accept(0));
		assert!(!seen.accept(COUNTER_MASK));
		assert!(!seen.accept(0));
		assert!(seen.accept(1));
	}

	#[test]
	fn ordered_messages_come_out_in_index_order() {
		let mut channel = OrderedChannel::default();
		assert!(channel.accept(1, b"b".to_vec(), 8).is_empty());
		assert!(channel.accept(2, b"c".to_vec(), 8).is_empty());
		assert_eq!(channel.held_count(), 2);
		let ready = channel.accept(0, b"a".to_vec(), 8);
		assert_eq!(ready, vec![b"a".to_vec(), b"b".to_vec(), b"c".to_vec()]);
		assert!(channel.accept(1, b"b".to_vec(), 8).is_empty(), "a repeat");
	}

	#[test]
	fn a_full_hold_buffer_drops_far_ahead_messages() {
		let mut channel = OrderedChannel::default();
		assert!(channel.accept(5, vec![5], 1).is_empty());
		assert!(channel.accept(6, vec![6], 1).is_empty());
		assert_eq!(channel.held_count(), 1);
	}

	#[test]
	fn sequenced_messages_drop_the_older_ones() {
		let mut newest = NewestOnly::default();
		assert!(newest.accept(5));
		assert!(!newest.accept(4));
		assert!(!newest.accept(5));
		assert!(newest.accept(7));
	}
}
