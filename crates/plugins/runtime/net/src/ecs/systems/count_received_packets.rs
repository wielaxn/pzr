//! Counts the client packets received, by type.

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::ClientPackets;
use crate::ecs::resources::net_events::NetEvents;

/// One count per game packet, whether or not the server can answer it.
pub fn count_received_packets(
	packets: In<ClientPackets>,
	mut events: ResMut<NetEvents>,
) {
	for packet in &packets.0 {
		events.count_received(packet.type_id);
	}
}
