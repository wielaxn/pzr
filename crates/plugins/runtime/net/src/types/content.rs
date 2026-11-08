//! The seam between the server's network layer and the world behind it.
//!
//! Everything a vanilla client is sent that is not a protocol answer (the connection details, the spawn regions,
//! the saved player, the world state on entry, the map chunks) comes from a [`ServerContent`]. Today the only
//! implementation is [`crate::backend::replay_content::ReplayContent`], recorded stock-server traffic played back byte for
//! byte. It is a REPLAY STUB: there is no world and no simulation behind it. The world and the simulation replace it
//! (roadmap step 7.2) by implementing this trait; the network layer does not change.

/// One packet of the world state sent when a player enters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentPacket {
	/// Packet type id.
	pub type_id: u16,
	/// The body after the type id.
	pub body: Vec<u8>,
}

/// What the server's network layer asks the world for.
pub trait ServerContent: Send + Sync {
	/// The spawn-region tables, one packet body each, in index order (spec login-handshake L7).
	fn spawn_regions(&self) -> &[Vec<u8>];

	/// The bytes of a data set (spec L4): 0 connection details, 1 to 5 the sets the client asks for later.
	fn data_set(
		&self,
		set: u8,
	) -> Option<&[u8]>;

	/// The body of the radio data answer (spec L1.10).
	fn radio_data(&self) -> Option<&[u8]>;

	/// The body of the fishing data answer (spec L1.10).
	fn fishing_data(&self) -> Option<&[u8]>;

	/// The iso-region data packets sent after the full-update request (spec L1.10), bodies in order.
	fn region_updates(&self) -> &[Vec<u8>];

	/// The answer to a create-player request: the saved player, with the slot of the request. `None` when the
	/// world cannot make one.
	fn new_player(
		&self,
		request: &[u8],
	) -> Option<Vec<u8>>;

	/// The packets sent right after the player connects, in order (spec L11).
	fn entry_packets(&self) -> &[ContentPacket];

	/// The body of a packet the server repeats while a player is in the world, for the types the server does not
	/// build itself (player health, stats, climate; spec simulation-ownership H1).
	fn periodic_body(
		&self,
		type_id: u16,
	) -> Option<&[u8]>;

	/// The compressed chunk stream for a chunk (spec packets-first-set P3.2), or `None` when the world has none.
	fn chunk(
		&self,
		chunk_x: i32,
		chunk_y: i32,
	) -> Option<&[u8]>;

	/// A chunk stream that may be sent in place of a chunk the world does not have.
	fn stand_in_chunk(&self) -> Option<&[u8]>;

	/// The object-state packets of a chunk (spec P3.7), bodies in order; empty when the chunk has none.
	fn chunk_states(
		&self,
		chunk_x: i16,
		chunk_y: i16,
	) -> &[Vec<u8>];
}
