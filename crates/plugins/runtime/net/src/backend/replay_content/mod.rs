//! REPLAY CONTENT: the stub server's world, played back from recorded stock-server traffic.
//!
//! THIS IS A REPLAY STUB, NOT A SERVER WITH GAME LOGIC. The connection details, spawn regions, saved player, entry
//! world state, chunks and object states that a vanilla client needs are the bytes the stock server sent in capture
//! cap12 (and chunks from two more captures), prepared by `tools/protocol/replay_content.py` into a directory under
//! `.local/golden/net_replay/` (class B data, never committed). Every player gets the same spawn point, the same
//! character and the same chunks. It exists so a vanilla client can be tried against our server early (owner decision
//! 2026-11-05) and goes away when the world and the simulation can answer the same questions
//! ([`crate::server::ServerContent`], roadmap step 7.2).

mod loader;

use std::collections::BTreeMap;

use crate::types::content::{ContentPacket, ServerContent};

pub use loader::{ReplayError, default_directory};

/// The slot byte that starts the create-player request and its answer (spec login-handshake L10).
const SLOT_BYTE: usize = 0;

/// Recorded stock-server content.
#[derive(Debug, Default, Clone)]
pub struct ReplayContent {
	/// Spawn-region packet bodies, in index order.
	pub regions: Vec<Vec<u8>>,
	/// Data sets by number.
	pub data_sets: BTreeMap<u8, Vec<u8>>,
	/// Radio data answer.
	pub radio_data: Option<Vec<u8>>,
	/// Fishing data answer.
	pub fishing_data: Option<Vec<u8>>,
	/// Iso-region data packets.
	pub region_updates: Vec<Vec<u8>>,
	/// The create-player answer as recorded.
	pub new_player: Option<Vec<u8>>,
	/// The entry packets, in order.
	pub entry: Vec<ContentPacket>,
	/// Bodies of the repeating packets by type id.
	pub periodic: BTreeMap<u16, Vec<u8>>,
	/// Compressed chunk streams by chunk coordinates.
	pub chunks: BTreeMap<(i32, i32), Vec<u8>>,
	/// Object-state packets by chunk coordinates.
	pub chunk_states: BTreeMap<(i16, i16), Vec<Vec<u8>>>,
	/// The chunk with the smallest stream, sent in place of chunks that were not recorded.
	pub stand_in: Option<(i32, i32)>,
}

impl ReplayContent {
	/// Picks the stand-in chunk: the smallest recorded stream, which is the emptiest chunk.
	pub fn choose_stand_in(&mut self) {
		self.stand_in = self
			.chunks
			.iter()
			.min_by_key(|(_, stream)| stream.len())
			.map(|(coordinates, _)| *coordinates);
	}
}

impl ServerContent for ReplayContent {
	fn spawn_regions(&self) -> &[Vec<u8>] {
		&self.regions
	}

	fn data_set(
		&self,
		set: u8,
	) -> Option<&[u8]> {
		self.data_sets.get(&set).map(Vec::as_slice)
	}

	fn radio_data(&self) -> Option<&[u8]> {
		self.radio_data.as_deref()
	}

	fn fishing_data(&self) -> Option<&[u8]> {
		self.fishing_data.as_deref()
	}

	fn region_updates(&self) -> &[Vec<u8>] {
		&self.region_updates
	}

	fn new_player(
		&self,
		request: &[u8],
	) -> Option<Vec<u8>> {
		let mut reply = self.new_player.clone()?;
		if let (Some(slot), Some(first)) = (request.get(SLOT_BYTE), reply.get_mut(SLOT_BYTE)) {
			*first = *slot;
		}
		Some(reply)
	}

	fn entry_packets(&self) -> &[ContentPacket] {
		&self.entry
	}

	fn periodic_body(
		&self,
		type_id: u16,
	) -> Option<&[u8]> {
		self.periodic.get(&type_id).map(Vec::as_slice)
	}

	fn chunk(
		&self,
		chunk_x: i32,
		chunk_y: i32,
	) -> Option<&[u8]> {
		self.chunks.get(&(chunk_x, chunk_y)).map(Vec::as_slice)
	}

	fn stand_in_chunk(&self) -> Option<&[u8]> {
		self.chunk(self.stand_in?.0, self.stand_in?.1)
	}

	fn chunk_states(
		&self,
		chunk_x: i16,
		chunk_y: i16,
	) -> &[Vec<u8>] {
		self.chunk_states.get(&(chunk_x, chunk_y)).map_or(&[], Vec::as_slice)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_create_player_answer_takes_the_slot_of_the_request() {
		let content = ReplayContent {
			new_player: Some(vec![0, 9, 9]),
			..ReplayContent::default()
		};
		assert_eq!(content.new_player(&[2, 7]), Some(vec![2, 9, 9]));
	}

	#[test]
	fn the_stand_in_is_the_smallest_chunk() {
		let mut content = ReplayContent::default();
		content.chunks.insert((1, 1), vec![0; 50]);
		content.chunks.insert((2, 2), vec![0; 10]);
		content.choose_stand_in();
		assert_eq!(content.stand_in_chunk().map(<[u8]>::len), Some(10));
	}

	#[test]
	fn chunks_without_recorded_state_have_an_empty_list() {
		assert!(ReplayContent::default().chunk_states(1, 1).is_empty());
	}
}
