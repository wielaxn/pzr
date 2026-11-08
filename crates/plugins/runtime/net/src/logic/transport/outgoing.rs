//! The sending side of a connection: numbers frames, splits big messages, packs frames into datagrams and sends
//! reliable datagrams again until they are acknowledged (spec T5 to T9, checksum-and-loss L1).

use std::collections::{BTreeMap, VecDeque};

use pz_protocol::{AckDatagram, AckRecord, DataDatagram, Datagram, Frame, OrderingInfo, SplitInfo};

use crate::logic::transport::delivery::Delivery;
use crate::logic::transport::settings::Settings;
use crate::types::clock::Millis;

/// Datagram numbers and reliable indices are 24 bits wide on the wire.
const COUNTER_MASK: u32 = 0x00FF_FFFF;
/// Bytes of a data datagram before its first frame: the header byte and the 24-bit number (spec T5).
const DATAGRAM_HEADER_BYTES: usize = 4;
/// Bytes of a frame before its payload: flags and bit length (spec T6.1, T6.2).
const FRAME_FIXED_BYTES: usize = 3;
/// Bytes of one 24-bit index (spec T6.3, T6.4).
const INDEX_BYTES: usize = 3;
/// Bytes of the ordering fields: index and channel (spec T6.5, T6.6).
const ORDERING_BYTES: usize = 4;
/// Bytes of the split fields: count, id and index (spec T6.7 to T6.9).
const SPLIT_BYTES: usize = 10;

/// Datagram bytes that are not payload in a split piece: 24 of headers (datagram 4, frame 3 + reliable index 3 +
/// ordering 4 + split 10) and a margin. At the standard 1,464-byte datagram this leaves the spec's 1,432 (T8.1).
const PIECE_OVERHEAD_BYTES: usize = 32;

/// What the sender counts, for tests and the harness.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SendStats {
	/// Data datagrams sent for the first time.
	pub datagrams: u64,
	/// Data datagrams sent again.
	pub resends: u64,
	/// Reliable datagrams given up after the last allowed send.
	pub given_up: u64,
	/// Datagrams answered by an acknowledgement.
	pub acknowledged: u64,
}

#[derive(Debug)]
struct SentDatagram {
	frames: Vec<Frame>,
	last_sent: Millis,
	sends: u32,
}

/// Sender state for one connection.
#[derive(Debug)]
pub struct SendSide {
	settings: Settings,
	next_datagram_number: u32,
	next_reliable_index: u32,
	next_ordering_index: BTreeMap<u8, u32>,
	next_split_id: u16,
	queued: VecDeque<Frame>,
	unacknowledged: BTreeMap<u32, SentDatagram>,
	stats: SendStats,
	rtt: Option<Millis>,
}

impl SendSide {
	/// A sender that has sent nothing yet.
	pub fn new(settings: Settings) -> Self {
		Self {
			settings,
			next_datagram_number: 0,
			next_reliable_index: 0,
			next_ordering_index: BTreeMap::new(),
			next_split_id: 0,
			queued: VecDeque::new(),
			unacknowledged: BTreeMap::new(),
			stats: SendStats::default(),
			rtt: None,
		}
	}

	/// Changes the largest datagram packed from now on (the handshake agreed on another MTU).
	pub fn set_max_datagram_bytes(
		&mut self,
		bytes: usize,
	) {
		self.settings.max_datagram_bytes = bytes;
		self.settings.split_piece_bytes =
			self.settings.split_piece_bytes.min(bytes.saturating_sub(PIECE_OVERHEAD_BYTES));
	}

	/// What was counted so far.
	pub fn stats(&self) -> SendStats {
		self.stats
	}

	/// Round trip of the last datagram that was acknowledged after its first send.
	pub fn round_trip(&self) -> Option<Millis> {
		self.rtt
	}

	/// True when frames wait to be packed into datagrams.
	pub fn has_queued_frames(&self) -> bool {
		!self.queued.is_empty()
	}

	/// Datagrams waiting for an acknowledgement.
	pub fn unacknowledged_count(&self) -> usize {
		self.unacknowledged.len()
	}

	/// When the oldest unacknowledged datagram is due to be sent again.
	pub fn next_resend_due(&self) -> Option<Millis> {
		self.unacknowledged.values().map(|sent| sent.last_sent + self.settings.resend_after).min()
	}

	/// Queues one message. A message longer than a split piece is cut into pieces; an unreliable message that
	/// needs pieces becomes reliable (spec T7.7). Pieces of an ordered message share one ordering index.
	pub fn queue_message(
		&mut self,
		payload: &[u8],
		delivery: Delivery,
	) {
		let piece_bytes = self.settings.split_piece_bytes;
		if payload.len() <= piece_bytes {
			let frame = self.new_frame(payload.to_vec(), delivery);
			self.queued.push_back(frame);
			return;
		}
		let delivery = match delivery {
			Delivery::Unreliable => Delivery::Reliable,
			other => other,
		};
		let ordering = self.take_ordering(delivery);
		let split_id = self.take_split_id();
		let pieces: Vec<&[u8]> = payload.chunks(piece_bytes).collect();
		for (index, piece) in pieces.iter().enumerate() {
			let split = SplitInfo {
				count: pieces.len() as u32,
				id: split_id,
				index: index as u32,
			};
			let frame = self.frame_with(piece.to_vec(), delivery, ordering).with_split(split);
			self.queued.push_back(frame);
		}
	}

	fn new_frame(
		&mut self,
		payload: Vec<u8>,
		delivery: Delivery,
	) -> Frame {
		let ordering = self.take_ordering(delivery);
		self.frame_with(payload, delivery, ordering)
	}

	fn frame_with(
		&mut self,
		payload: Vec<u8>,
		delivery: Delivery,
		ordering: Option<OrderingInfo>,
	) -> Frame {
		match delivery {
			Delivery::Unreliable => Frame::unreliable(payload),
			Delivery::Reliable => Frame::reliable(self.take_reliable_index(), payload),
			Delivery::ReliableOrdered {
				..
			} => {
				let ordering = ordering.unwrap_or(OrderingInfo {
					index: 0,
					channel: 0,
				});
				Frame::reliable_ordered(self.take_reliable_index(), ordering, payload)
			}
		}
	}

	fn take_ordering(
		&mut self,
		delivery: Delivery,
	) -> Option<OrderingInfo> {
		let Delivery::ReliableOrdered {
			channel,
		} = delivery
		else {
			return None;
		};
		let counter = self.next_ordering_index.entry(channel).or_insert(0);
		let index = *counter;
		*counter = (index + 1) & COUNTER_MASK;
		Some(OrderingInfo {
			index,
			channel,
		})
	}

	fn take_reliable_index(&mut self) -> u32 {
		let index = self.next_reliable_index;
		self.next_reliable_index = (index + 1) & COUNTER_MASK;
		index
	}

	fn take_split_id(&mut self) -> u16 {
		let id = self.next_split_id;
		self.next_split_id = id.wrapping_add(1);
		id
	}

	/// Handles an acknowledgement or negative acknowledgement. Acknowledged datagrams are forgotten; datagrams a
	/// NAK names are sent again at once (the bot's rule; the spec says the server sends NAKs, L3).
	pub fn on_ack(
		&mut self,
		now: Millis,
		ack: &AckDatagram,
	) -> Vec<Vec<u8>> {
		let named = self.named_numbers(ack);
		if !ack.is_negative() {
			for number in named {
				self.forget(now, number);
			}
			return Vec::new();
		}
		named.into_iter().filter_map(|number| self.send_again(now, number)).collect()
	}

	fn named_numbers(
		&self,
		ack: &AckDatagram,
	) -> Vec<u32> {
		ack.records
			.iter()
			.flat_map(|record| match *record {
				AckRecord::Single(n) => vec![n],
				AckRecord::Range(first, last) if first <= last => {
					self.unacknowledged.range(first..=last).map(|(number, _)| *number).collect()
				}
				AckRecord::Range(..) => Vec::new(),
			})
			.collect()
	}

	fn forget(
		&mut self,
		now: Millis,
		number: u32,
	) {
		let Some(sent) = self.unacknowledged.remove(&number) else {
			return;
		};
		self.stats.acknowledged += 1;
		if sent.sends == 1 {
			self.rtt = Some(now.saturating_sub(sent.last_sent));
		}
	}

	/// Datagrams to put on the wire now: reliable ones whose wait is over, then the queued frames packed in order.
	pub fn poll(
		&mut self,
		now: Millis,
	) -> Vec<Vec<u8>> {
		let mut out = self.resend_due(now);
		out.extend(self.pack_queued(now));
		out
	}

	fn resend_due(
		&mut self,
		now: Millis,
	) -> Vec<Vec<u8>> {
		let wait = self.settings.resend_after;
		let due: Vec<u32> = self
			.unacknowledged
			.iter()
			.filter(|(_, sent)| now.saturating_sub(sent.last_sent) >= wait)
			.map(|(number, _)| *number)
			.collect();
		due.into_iter().filter_map(|number| self.send_again(now, number)).collect()
	}

	/// Sends the frames of an unacknowledged datagram again under a new datagram number (public RakNet
	/// behaviour; the stock server accepts a repeated reliable index, `checksum-and-loss.md` L4).
	fn send_again(
		&mut self,
		now: Millis,
		number: u32,
	) -> Option<Vec<u8>> {
		let sent = self.unacknowledged.remove(&number)?;
		if sent.sends >= self.settings.max_sends {
			self.stats.given_up += 1;
			return None;
		}
		self.stats.resends += 1;
		Some(self.emit(now, sent.frames, sent.sends + 1))
	}

	fn pack_queued(
		&mut self,
		now: Millis,
	) -> Vec<Vec<u8>> {
		let mut out = Vec::new();
		let mut frames: Vec<Frame> = Vec::new();
		let mut used = DATAGRAM_HEADER_BYTES;
		while let Some(frame) = self.queued.pop_front() {
			let size = encoded_frame_bytes(&frame);
			if !frames.is_empty() && used + size > self.settings.max_datagram_bytes {
				out.push(self.emit(now, std::mem::take(&mut frames), 1));
				used = DATAGRAM_HEADER_BYTES;
			}
			used += size;
			frames.push(frame);
		}
		if !frames.is_empty() {
			out.push(self.emit(now, frames, 1));
		}
		out
	}

	/// Numbers a datagram, remembers it when it carries a reliable frame, and encodes it.
	fn emit(
		&mut self,
		now: Millis,
		frames: Vec<Frame>,
		sends: u32,
	) -> Vec<u8> {
		let number = self.next_datagram_number;
		self.next_datagram_number = (number + 1) & COUNTER_MASK;
		if sends == 1 {
			self.stats.datagrams += 1;
		}
		let datagram = Datagram::Data(DataDatagram::new(number, frames.clone()));
		let bytes = datagram.encode().unwrap_or_default();
		if frames.iter().any(|f| f.reliability.has_reliable_index()) {
			self.unacknowledged.insert(
				number,
				SentDatagram {
					frames,
					last_sent: now,
					sends,
				},
			);
		}
		bytes
	}
}

/// Bytes a frame takes inside a datagram.
fn encoded_frame_bytes(frame: &Frame) -> usize {
	let mut size = FRAME_FIXED_BYTES + frame.payload.len();
	if frame.reliability.has_reliable_index() {
		size += INDEX_BYTES;
	}
	if frame.reliability.has_sequence_index() {
		size += INDEX_BYTES;
	}
	if frame.reliability.has_ordering() {
		size += ORDERING_BYTES;
	}
	if frame.split.is_some() {
		size += SPLIT_BYTES;
	}
	size
}
