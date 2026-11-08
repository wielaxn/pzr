//! Asking for the map chunks around the player and noticing when they arrive (spec packets-first-set P3, and the
//! bot's habits in `tools/protocol/BOT.md`: the grid around the player nearest first, 40 chunks to a list, lists
//! about 0.12 s apart, the same chunk asked for again after 5 s of silence).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use pz_protocol::Reader;
use pz_protocol::messages::chunks::{
	ChunkObjectStateRequest, ChunkPiece, ChunkRequest, ChunkRequestList,
};

use crate::types::clock::Millis;

/// Tiles along one side of a chunk (spec P3.1: chunk x is tile x divided by 8).
pub const CHUNK_TILES: i32 = 8;
/// Chunks in one request list: the largest list the stock client sent (spec P3.1).
const REQUESTS_PER_LIST: usize = 40;
/// Gap between request lists: the stock client sends them about 0.1 s apart (bot rule, 0.12 s).
const LIST_GAP: Millis = 120;
/// A chunk still missing after this long is asked for again (bot rule).
const RETRY_AFTER: Millis = 5000;
/// Chunks named in one object-state request (bot rule).
const STATE_REQUESTS_PER_PACKET: usize = 60;
/// Never ask for more than this many chunks in one wave (a safety bound).
const MAX_REQUESTS_PER_WAVE: usize = 40_000;

/// Counters for the harness.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ChunkStats {
	/// Compressed chunk bytes received.
	pub bytes: u64,
	/// Chunks asked for, repeats included.
	pub requested: u64,
	/// Chunks asked for again after silence.
	pub retried: u64,
	/// "Not required" answers (the server says it will not send the chunk again).
	pub not_required: u64,
	/// "Not ready" answers (the chunk is not loaded on the server yet).
	pub not_ready: u64,
}

#[derive(Debug, Clone, Copy)]
struct Requested {
	chunk: (i32, i32),
	queued_at: Millis,
}

/// Which chunks were asked for, which have arrived, and what is still to send.
#[derive(Debug)]
pub struct ChunkTracker {
	view_range: i32,
	next_request: i32,
	requested: BTreeMap<i32, Requested>,
	pieces_seen: BTreeMap<i32, BTreeSet<i32>>,
	loaded: BTreeSet<(i32, i32)>,
	lists: VecDeque<Vec<ChunkRequest>>,
	state_pending: VecDeque<(i32, i32)>,
	center: Option<(i32, i32)>,
	last_list_sent: Option<Millis>,
	stats: ChunkStats,
}

/// The chunk that holds a tile position.
pub fn chunk_of(
	x: f32,
	y: f32,
) -> (i32, i32) {
	((x.floor() as i32).div_euclid(CHUNK_TILES), (y.floor() as i32).div_euclid(CHUNK_TILES))
}

impl ChunkTracker {
	/// A tracker for a grid `view_range` chunks across (13 in the stock client, spec L11).
	pub fn new(view_range: u8) -> Self {
		Self {
			view_range: i32::from(view_range),
			next_request: 0,
			requested: BTreeMap::new(),
			pieces_seen: BTreeMap::new(),
			loaded: BTreeSet::new(),
			lists: VecDeque::new(),
			state_pending: VecDeque::new(),
			center: None,
			last_list_sent: None,
			stats: ChunkStats::default(),
		}
	}

	/// Counters so far.
	pub fn stats(&self) -> ChunkStats {
		self.stats
	}

	/// Chunks that arrived.
	pub fn loaded_count(&self) -> usize {
		self.loaded.len()
	}

	/// Chunks asked for so far, repeats not counted twice.
	pub fn requested_total(&self) -> i32 {
		self.next_request
	}

	/// True when every chunk asked for has arrived.
	pub fn all_arrived(&self) -> bool {
		self.requested.is_empty() && self.lists.is_empty() && !self.loaded.is_empty()
	}

	/// The chunk the grid is centred on.
	pub fn center(&self) -> Option<(i32, i32)> {
		self.center
	}

	/// Queues requests for the grid around a position: every chunk neither loaded nor already asked for, the
	/// nearest first (ties keep the order of the grid scan).
	pub fn want_chunks_around(
		&mut self,
		now: Millis,
		x: f32,
		y: f32,
	) {
		let (center_x, center_y) = chunk_of(x, y);
		self.center = Some((center_x, center_y));
		let asked: BTreeSet<(i32, i32)> = self.requested.values().map(|r| r.chunk).collect();
		let half = self.view_range / 2;
		let mut wanted: Vec<(i32, i32)> = (-half..=half)
			.flat_map(|dx| (-half..=half).map(move |dy| (center_x + dx, center_y + dy)))
			.filter(|chunk| !self.loaded.contains(chunk) && !asked.contains(chunk))
			.collect();
		wanted.sort_by_key(|&(cx, cy)| {
			let (dx, dy) = ((cx - center_x).abs(), (cy - center_y).abs());
			(dx + dy, dx, dy)
		});
		wanted.truncate(MAX_REQUESTS_PER_WAVE);
		self.queue_lists(now, &wanted);
	}

	fn queue_lists(
		&mut self,
		now: Millis,
		chunks: &[(i32, i32)],
	) {
		for group in chunks.chunks(REQUESTS_PER_LIST) {
			let list = group.iter().map(|&chunk| self.new_request(now, chunk)).collect();
			self.lists.push_back(list);
		}
	}

	fn new_request(
		&mut self,
		now: Millis,
		chunk: (i32, i32),
	) -> ChunkRequest {
		let number = self.next_request;
		self.next_request += 1;
		self.stats.requested += 1;
		self.requested.insert(
			number,
			Requested {
				chunk,
				queued_at: now,
			},
		);
		ChunkRequest {
			number,
			chunk_x: chunk.0,
			chunk_y: chunk.1,
			known_crc: 0,
		}
	}

	/// The next request list to send, if one waits and the gap since the last one has passed.
	pub fn next_list(
		&mut self,
		now: Millis,
	) -> Option<ChunkRequestList> {
		if self.lists.is_empty() {
			return None;
		}
		if let Some(last) = self.last_list_sent
			&& now.saturating_sub(last) < LIST_GAP
		{
			return None;
		}
		self.last_list_sent = Some(now);
		self.lists.pop_front().map(|requests| ChunkRequestList {
			requests,
		})
	}

	/// Takes one piece of chunk data. Returns the chunk when this piece completed it.
	pub fn on_piece(
		&mut self,
		piece: &ChunkPiece,
	) -> Option<(i32, i32)> {
		self.stats.bytes += piece.data.len() as u64;
		let seen = self.pieces_seen.entry(piece.request).or_default();
		seen.insert(piece.piece_index);
		let needed = usize::try_from(piece.piece_count).unwrap_or(usize::MAX);
		if seen.len() < needed {
			return None;
		}
		self.pieces_seen.remove(&piece.request);
		self.mark_loaded(piece.request)
	}

	/// Takes a "not required" answer: a count, then request numbers. The listed chunks count as answered.
	pub fn on_not_required(
		&mut self,
		body: &[u8],
	) -> Vec<(i32, i32)> {
		let mut reader = Reader::new(body);
		let Ok(count) = reader.count_i32() else {
			return Vec::new();
		};
		let mut arrived = Vec::new();
		for _ in 0..count {
			let Ok(number) = reader.i32() else {
				break;
			};
			self.stats.not_required += 1;
			arrived.extend(self.mark_loaded(number));
		}
		arrived
	}

	/// Counts a "chunk not ready" answer.
	pub fn on_not_ready(&mut self) {
		self.stats.not_ready += 1;
	}

	fn mark_loaded(
		&mut self,
		request: i32,
	) -> Option<(i32, i32)> {
		let entry = self.requested.remove(&request)?;
		self.loaded.insert(entry.chunk);
		self.state_pending.push_back(entry.chunk);
		Some(entry.chunk)
	}

	/// Chunks that arrived and whose object state has not been asked for: up to 60 per packet.
	pub fn take_state_request(&mut self) -> Option<ChunkObjectStateRequest> {
		if self.state_pending.is_empty() {
			return None;
		}
		let take = self.state_pending.len().min(STATE_REQUESTS_PER_PACKET);
		let chunks: Vec<(i16, i16)> =
			self.state_pending.drain(..take).map(|(x, y)| (x as i16, y as i16)).collect();
		Some(ChunkObjectStateRequest {
			count: (chunks.len() * 2) as i32,
			chunks,
		})
	}

	/// Asks again for chunks that stayed silent too long. Waits until the lists in the queue have gone out.
	pub fn retry_stale(
		&mut self,
		now: Millis,
	) {
		if !self.lists.is_empty() {
			return;
		}
		let stale: Vec<i32> = self
			.requested
			.iter()
			.filter(|(_, r)| now.saturating_sub(r.queued_at) > RETRY_AFTER)
			.map(|(number, _)| *number)
			.collect();
		let mut chunks = Vec::new();
		for number in stale {
			if let Some(entry) = self.requested.remove(&number) {
				self.pieces_seen.remove(&number);
				chunks.push(entry.chunk);
			}
		}
		self.stats.retried += chunks.len() as u64;
		self.queue_lists(now, &chunks);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn piece(
		request: i32,
		count: i32,
		index: i32,
	) -> ChunkPiece {
		ChunkPiece {
			request,
			piece_count: count,
			piece_index: index,
			total_length: 0,
			offset: 0,
			data: vec![0; 10],
		}
	}

	#[test]
	fn the_grid_is_asked_for_nearest_first_in_lists_of_forty() {
		let mut chunks = ChunkTracker::new(13);
		chunks.want_chunks_around(0, 10721.5, 10630.5);
		assert_eq!(chunks.requested_total(), 169);
		let first = chunks.next_list(0).unwrap();
		assert_eq!(first.requests.len(), 40);
		let middle = &first.requests[0];
		assert_eq!((middle.chunk_x, middle.chunk_y), (1340, 1328));
		assert_eq!(middle.number, 0);
		assert!(chunks.next_list(100).is_none(), "the gap between lists");
		assert_eq!(chunks.next_list(120).unwrap().requests[0].number, 40);
	}

	#[test]
	fn a_chunk_is_loaded_when_all_its_pieces_arrived() {
		let mut chunks = ChunkTracker::new(1);
		chunks.want_chunks_around(0, 0.0, 0.0);
		chunks.next_list(0);
		assert_eq!(chunks.on_piece(&piece(0, 2, 1)), None);
		assert_eq!(chunks.on_piece(&piece(0, 2, 0)), Some((0, 0)));
		assert_eq!(chunks.loaded_count(), 1);
		assert!(chunks.all_arrived());
		let state = chunks.take_state_request().unwrap();
		assert_eq!((state.count, state.chunks), (2, vec![(0, 0)]));
	}

	#[test]
	fn not_required_answers_count_as_arrived() {
		let mut chunks = ChunkTracker::new(1);
		chunks.want_chunks_around(0, 0.0, 0.0);
		let mut body = 1i32.to_be_bytes().to_vec();
		body.extend_from_slice(&0i32.to_be_bytes());
		assert_eq!(chunks.on_not_required(&body), vec![(0, 0)]);
	}

	#[test]
	fn a_silent_chunk_is_asked_for_again_after_five_seconds() {
		let mut chunks = ChunkTracker::new(1);
		chunks.want_chunks_around(0, 0.0, 0.0);
		chunks.next_list(0);
		chunks.retry_stale(5000);
		assert_eq!(chunks.stats().retried, 0);
		chunks.retry_stale(5001);
		assert_eq!(chunks.stats().retried, 1);
		let again = chunks.next_list(5001).unwrap();
		assert_eq!(again.requests[0].number, 1, "a new request number");
	}

	#[test]
	fn negative_tile_positions_floor_into_the_right_chunk() {
		assert_eq!(chunk_of(-0.5, 7.9), (-1, 0));
		assert_eq!(chunk_of(8.0, -8.5), (1, -2));
	}
}
