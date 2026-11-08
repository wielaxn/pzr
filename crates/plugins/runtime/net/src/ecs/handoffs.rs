//! What the systems of one pump hand to each other. Each lives until the end of the tick.

use std::net::SocketAddrV4;

use pz_entities::Handoff;
use pz_protocol::Packet;

use crate::logic::changes::ChunkPos;
use crate::logic::schedule::Periodic;
use crate::logic::transport::PeerEvent;
use crate::types::reply::{Reply, WirePacket};

macro_rules! list_handoff {
	($(#[$doc:meta])* $name:ident($item:ty)) => {
		$(#[$doc])*
		#[derive(Debug, Default)]
		pub struct $name(pub Vec<$item>);

		impl Handoff for $name {
			fn clear(&mut self) {
				self.0.clear();
			}

			fn is_empty(&self) -> bool {
				self.0.is_empty()
			}
		}
	};
}

/// A game packet of a client with its body decoded as far as the codec goes.
#[derive(Debug)]
pub struct ClientPacket {
	pub client: SocketAddrV4,
	pub type_id: u16,
	pub body: Vec<u8>,
	pub packet: Packet,
}

list_handoff!(
	/// The chunks of the world that changed since the net layer last looked.
	ChangedChunks(ChunkPos)
);
list_handoff!(
	/// What the link reported this tick, per client, oldest first.
	LinkEvents((SocketAddrV4, PeerEvent))
);
list_handoff!(
	/// The game packets clients sent this tick, in the order they arrived, decoded.
	ClientPackets(ClientPacket)
);
list_handoff!(
	/// What the sessions answer, in the order the requests came in; some answers still wait for the content.
	Replies(Reply)
);
list_handoff!(
	/// The answers with the content put in.
	ReadyReplies(Reply)
);
list_handoff!(
	/// The repeating packets that came due this tick.
	PeriodicDue((SocketAddrV4, Periodic))
);
list_handoff!(
	/// The repeating packets with their bodies.
	PeriodicReplies(Reply)
);
list_handoff!(
	/// Every packet to put on the wire this tick, answers first, then the repeating ones.
	WirePackets(WirePacket)
);
