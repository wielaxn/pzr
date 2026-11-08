//! What a session wants sent to its client, before the content is put in and the bytes are written.

use std::net::SocketAddrV4;

use pz_protocol::Message;
use pz_protocol::messages::chunks::ChunkRequest;

use crate::logic::transport::Delivery;

/// A question a session cannot answer by itself: the content (today the recorded world, later the world plugin) has the answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentAsk {
	/// The spawn-region tables (spec login-handshake L7).
	SpawnRegions,
	/// A data set, whole or in parts of 1,024 bytes (spec L4).
	DataSet(u8),
	/// The radio data answer (spec L1.10).
	RadioData,
	/// The fishing data answer (spec L1.10).
	FishingData,
	/// The iso-region data packets (spec L1.10).
	RegionUpdates,
	/// The world state of a player who connects (spec L11).
	EntryPackets,
	/// A list of chunk requests, each answered in pieces (spec packets-first-set P3.1, P3.2).
	Chunks(Vec<ChunkRequest>),
	/// The object-state packets of chunks (spec P3.7).
	ChunkStates(Vec<(i16, i16)>),
}

/// What one reply is made of.
#[derive(Debug, Clone, PartialEq)]
pub enum ReplyKind {
	/// A message the codec writes.
	Message(u16, Message),
	/// A body that is already bytes.
	Body(u16, Vec<u8>),
	/// A question for the content; the content builder replaces it by packets.
	Ask(ContentAsk),
}

/// One reply to one client. The replies of a tick are kept in the order the requests came in.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
	pub client: SocketAddrV4,
	pub kind: ReplyKind,
}

/// A packet ready to be put on the wire.
#[derive(Debug, Clone, PartialEq)]
pub struct WirePacket {
	pub client: SocketAddrV4,
	pub type_id: u16,
	pub body: Vec<u8>,
	pub delivery: Delivery,
}
