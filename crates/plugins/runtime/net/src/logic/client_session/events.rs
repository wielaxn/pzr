//! What a session tells its owner, as a typed stream.

use pz_protocol::streams::ConnectionDetails;
use pz_protocol::{DecodeStatus, Packet, Reliability};

use crate::logic::transport::ConnectFailure;
use crate::types::clock::Millis;

/// Where the login script stands (spec login-handshake L1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
	/// The transport handshake is running.
	Connecting,
	/// The login packet is sent; waiting for the connection details download.
	LoggingIn,
	/// Asking for the saved characters, slot by slot.
	FetchingCharacters,
	/// Waiting for the login queue to let us in.
	Queued,
	/// Waiting for the checksum verdict.
	Checking,
	/// Downloading data sets 1 to 5.
	Downloading,
	/// Waiting for the server to create the character.
	CreatingCharacter,
	/// Player connect sent; waiting for the server's answer.
	EnteringWorld,
	/// In the world: updates and chunk requests run.
	InWorld,
	/// The server refused the login.
	Denied,
	/// The server removed us.
	Kicked,
	/// The connection ended.
	Closed,
}

/// Why the session ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseReason {
	/// The server sent a disconnect notification.
	ServerClosed,
	/// The server stopped answering.
	TimedOut,
	/// The transport handshake failed.
	ConnectFailed(ConnectFailure),
	/// The checksum report was rejected.
	ChecksumRejected,
	/// We left.
	Left,
}

/// One game packet from the server, decoded as far as the spec goes.
#[derive(Debug, Clone, PartialEq)]
pub struct ReceivedPacket {
	/// When it was completed, on the session's clock.
	pub at: Millis,
	/// Packet type id.
	pub type_id: u16,
	/// Body length in bytes.
	pub body_len: usize,
	/// How much of the body the codec decoded.
	pub status: DecodeStatus,
	/// Reliability of the frame that carried it.
	pub reliability: Reliability,
	/// Ordering channel, for ordered frames.
	pub channel: Option<u8>,
	/// The decoded packet (the body is kept inside).
	pub packet: Packet,
}

/// An event of a client session.
#[derive(Debug, Clone, PartialEq)]
pub enum SessionEvent {
	/// The session moved to another phase.
	PhaseChanged(Phase),
	/// The transport handshake finished.
	Connected,
	/// Every game packet received, in arrival order, before the events it caused.
	Packet(Box<ReceivedPacket>),
	/// A spawn-region table arrived (spec L7).
	SpawnRegion {
		/// 1-based index.
		index: i32,
		/// The region's name, when the table has one.
		name: Option<String>,
	},
	/// The connection details download is complete and its first sections decoded (spec L4).
	DetailsReceived(Box<ConnectionDetails>),
	/// A saved character answer (spec L8).
	SavedCharacter {
		/// The slot asked.
		slot: u8,
		/// Whether the slot holds a character.
		exists: bool,
	},
	/// The login queue answered (spec L9).
	QueueAnswer {
		/// True for "enter now", false for a place in the queue.
		enter_now: bool,
		/// The place in the queue, when queued.
		place: Option<u8>,
	},
	/// The checksum verdict (spec L5).
	ChecksumVerdict {
		/// All three digests matched.
		accepted: bool,
	},
	/// A data set arrived in full.
	DataSetComplete {
		/// Which set, 0 to 5.
		set: u8,
		/// Bytes received.
		bytes: usize,
	},
	/// The server placed the new character (spec L10).
	CharacterPlaced {
		/// Tile x.
		x: f32,
		/// Tile y.
		y: f32,
		/// Floor.
		z: f32,
	},
	/// The server answered the player connect: we are in the world (spec L11).
	EnteredWorld {
		/// The id the server gave the player.
		online_id: i16,
	},
	/// A map chunk arrived whole.
	ChunkLoaded {
		/// Chunk x.
		chunk_x: i32,
		/// Chunk y.
		chunk_y: i32,
	},
	/// The server refused the login (spec L12).
	Denied {
		/// The reason string, `Code` or `Code##arg##arg`.
		reason: String,
	},
	/// The server removed us.
	Kicked {
		/// Translation key of the description.
		description: String,
		/// Translation key of the reason.
		reason: String,
	},
	/// The session is over.
	Closed(CloseReason),
}
