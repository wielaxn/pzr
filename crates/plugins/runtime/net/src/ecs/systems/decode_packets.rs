//! Decodes the game packets clients sent.

use pz_entities::In;
use pz_protocol::{Direction, Packet};

use crate::ecs::handoffs::{ClientPacket, ClientPackets, LinkEvents};
use crate::logic::transport::PeerEvent;

/// Runs each game packet through the codec, in the order it arrived. A packet that does not fit its layout stays in the list marked
/// failed, so the session handling reports it in its place.
pub fn decode_packets(events: In<LinkEvents>) -> ClientPackets {
	let packets = events
		.0
		.iter()
		.filter_map(|(client, event)| match event {
			PeerEvent::Game {
				type_id,
				body,
				..
			} => Some(ClientPacket {
				client: *client,
				type_id: *type_id,
				packet: Packet::decode(Direction::ClientToServer, *type_id, body),
				body: body.clone(),
			}),
			_ => None,
		})
		.collect();
	ClientPackets(packets)
}
