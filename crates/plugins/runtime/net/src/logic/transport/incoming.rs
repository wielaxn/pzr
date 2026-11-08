//! The receiving side of a connection: schedules acknowledgements, drops repeated reliable frames, joins split
//! pieces and puts ordered messages in order (spec T5 to T9, E3.2, checksum-and-loss L4).

use std::collections::{BTreeMap, BTreeSet};

use pz_protocol::{AckDatagram, AckRecord, DataDatagram, Datagram, Reassembler, Reliability};

use crate::logic::transport::ordering::{NewestOnly, OrderedChannel, SeenReliable};
use crate::logic::transport::settings::Settings;
use crate::types::clock::Millis;

/// Records in one acknowledgement datagram. Each record takes at most 7 bytes, so 200 records stay far below
/// the datagram limit.
const MAX_RECORDS_PER_ACK: usize = 200;

/// A whole message handed up from the transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivered {
	/// The message bytes, split pieces already joined (the 0x86 envelope of a game packet is still on).
	pub payload: Vec<u8>,
	/// The reliability the frame carried.
	pub reliability: Reliability,
	/// The ordering channel, for ordered frames.
	pub channel: Option<u8>,
}

/// What the receiver counts, for tests and the harness.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReceiveStats {
	/// Data datagrams received (repeats included).
	pub datagrams: u64,
	/// Reliable frames dropped because their index was already seen.
	pub duplicate_frames: u64,
	/// Frames dropped because their split fields made no sense.
	pub bad_frames: u64,
	/// Messages delivered.
	pub messages: u64,
}

/// Receiver state for one connection.
#[derive(Debug, Default)]
pub struct ReceiveSide {
	reassembler: Reassembler,
	seen_reliable: SeenReliable,
	ordered: BTreeMap<u8, OrderedChannel>,
	sequenced: BTreeMap<u8, NewestOnly>,
	numbers_to_acknowledge: BTreeSet<u32>,
	acknowledge_at: Option<Millis>,
	stats: ReceiveStats,
}

impl ReceiveSide {
	/// A receiver that has received nothing yet.
	pub fn new() -> Self {
		Self::default()
	}

	/// What was counted so far.
	pub fn stats(&self) -> ReceiveStats {
		self.stats
	}

	/// When the next acknowledgement must go out, if any datagram waits to be acknowledged.
	pub fn next_acknowledgement_due(&self) -> Option<Millis> {
		self.acknowledge_at
	}

	/// Takes one data datagram: notes its number for acknowledgement and returns the messages it completes.
	pub fn on_data(
		&mut self,
		now: Millis,
		datagram: &DataDatagram,
		settings: &Settings,
	) -> Vec<Delivered> {
		self.stats.datagrams += 1;
		self.numbers_to_acknowledge.insert(datagram.number);
		self.acknowledge_at.get_or_insert(now + settings.ack_delay);
		let mut delivered = Vec::new();
		for frame in &datagram.frames {
			delivered.extend(self.on_frame(frame, settings));
		}
		self.stats.messages += delivered.len() as u64;
		delivered
	}

	fn on_frame(
		&mut self,
		frame: &pz_protocol::Frame,
		settings: &Settings,
	) -> Vec<Delivered> {
		let is_new = frame.reliable_index.is_none_or(|index| self.seen_reliable.accept(index));
		if !is_new {
			self.stats.duplicate_frames += 1;
			return Vec::new();
		}
		let payload = match self.reassembler.push(frame) {
			Ok(Some(payload)) => payload,
			Ok(None) => return Vec::new(),
			Err(_) => {
				self.stats.bad_frames += 1;
				return Vec::new();
			}
		};
		let delivery = |payload| Delivered {
			payload,
			reliability: frame.reliability,
			channel: frame.ordering.map(|o| o.channel),
		};
		let Some(ordering) = frame.ordering else {
			return vec![delivery(payload)];
		};
		if frame.reliability == Reliability::ReliableOrdered {
			let channel = self.ordered.entry(ordering.channel).or_default();
			return channel
				.accept(ordering.index, payload, settings.max_held_ordered)
				.into_iter()
				.map(delivery)
				.collect();
		}
		let newest = self.sequenced.entry(ordering.channel).or_default();
		if newest.accept(ordering.index) {
			vec![delivery(payload)]
		} else {
			Vec::new()
		}
	}

	/// The acknowledgement datagrams due at `now`: one acknowledgement covers every datagram received in the
	/// delay window, as single numbers and ranges (spec T9.5).
	pub fn due_acknowledgements(
		&mut self,
		now: Millis,
	) -> Vec<Vec<u8>> {
		match self.acknowledge_at {
			Some(due) if now >= due => {}
			_ => return Vec::new(),
		}
		self.acknowledge_at = None;
		let numbers = std::mem::take(&mut self.numbers_to_acknowledge);
		let records = records_for(numbers.into_iter());
		records
			.chunks(MAX_RECORDS_PER_ACK)
			.filter_map(|group| {
				Datagram::Ack(AckDatagram::acknowledgement(group.to_vec())).encode().ok()
			})
			.collect()
	}
}

/// Turns sorted datagram numbers into records: a run of one is a single, a longer run is a range.
fn records_for(numbers: impl Iterator<Item = u32>) -> Vec<AckRecord> {
	let mut records = Vec::new();
	let mut run: Option<(u32, u32)> = None;
	for number in numbers {
		run = match run {
			Some((first, last)) if number == last + 1 => Some((first, number)),
			Some(finished) => {
				records.push(record_of(finished));
				Some((number, number))
			}
			None => Some((number, number)),
		};
	}
	records.extend(run.map(record_of));
	records
}

fn record_of((first, last): (u32, u32)) -> AckRecord {
	if first == last {
		AckRecord::Single(first)
	} else {
		AckRecord::Range(first, last)
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_protocol::{Frame, OrderingInfo, SplitInfo};

	fn datagram(
		number: u32,
		frames: Vec<Frame>,
	) -> DataDatagram {
		DataDatagram::new(number, frames)
	}

	#[test]
	fn datagrams_in_the_delay_window_share_one_acknowledgement() {
		let settings = Settings::client();
		let mut receive = ReceiveSide::new();
		for (time, number) in [(100, 0), (103, 1), (104, 2), (106, 5)] {
			receive.on_data(time, &datagram(number, vec![]), &settings);
		}
		assert!(receive.due_acknowledgements(109).is_empty(), "not due yet");
		let acks = receive.due_acknowledgements(110);
		assert_eq!(acks.len(), 1);
		let decoded = Datagram::decode(&acks[0]).unwrap();
		let Datagram::Ack(ack) = decoded else {
			panic!("not an acknowledgement");
		};
		assert_eq!(ack.records, vec![AckRecord::Range(0, 2), AckRecord::Single(5)]);
		assert!(receive.due_acknowledgements(500).is_empty(), "sent once");
	}

	#[test]
	fn a_repeated_reliable_frame_is_delivered_once() {
		let settings = Settings::client();
		let mut receive = ReceiveSide::new();
		let frame = Frame::reliable(0, b"hello".to_vec());
		let first = receive.on_data(0, &datagram(0, vec![frame.clone()]), &settings);
		let second = receive.on_data(1, &datagram(1, vec![frame]), &settings);
		assert_eq!(first.len(), 1);
		assert!(second.is_empty());
		assert_eq!(receive.stats().duplicate_frames, 1);
	}

	#[test]
	fn split_pieces_arriving_out_of_order_join_into_one_message() {
		let settings = Settings::client();
		let mut receive = ReceiveSide::new();
		let ordering = OrderingInfo {
			index: 0,
			channel: 3,
		};
		let piece = |reliable, index, bytes: &[u8]| {
			Frame::reliable_ordered(reliable, ordering, bytes.to_vec()).with_split(SplitInfo {
				count: 3,
				id: 9,
				index,
			})
		};
		assert!(receive.on_data(0, &datagram(0, vec![piece(2, 2, b"cc")]), &settings).is_empty());
		assert!(receive.on_data(1, &datagram(1, vec![piece(0, 0, b"aa")]), &settings).is_empty());
		let whole = receive.on_data(2, &datagram(2, vec![piece(1, 1, b"bb")]), &settings);
		assert_eq!(whole.len(), 1);
		assert_eq!(whole[0].payload, b"aabbcc");
		assert_eq!(whole[0].channel, Some(3));
	}

	#[test]
	fn ordered_messages_wait_for_the_earlier_one() {
		let settings = Settings::client();
		let mut receive = ReceiveSide::new();
		let ordered = |reliable, index, body: &[u8]| {
			Frame::reliable_ordered(
				reliable,
				OrderingInfo {
					index,
					channel: 0,
				},
				body.to_vec(),
			)
		};
		let late = receive.on_data(0, &datagram(0, vec![ordered(1, 1, b"second")]), &settings);
		assert!(late.is_empty());
		let both = receive.on_data(1, &datagram(1, vec![ordered(0, 0, b"first")]), &settings);
		let bodies: Vec<_> = both.iter().map(|m| m.payload.clone()).collect();
		assert_eq!(bodies, vec![b"first".to_vec(), b"second".to_vec()]);
	}
}
