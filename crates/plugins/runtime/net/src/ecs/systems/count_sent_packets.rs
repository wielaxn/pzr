//! Counts the server packets sent, by type.

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::WirePackets;
use crate::ecs::resources::net_events::NetEvents;

/// One count per packet handed to the link.
pub fn count_sent_packets(
	packets: In<WirePackets>,
	mut events: ResMut<NetEvents>,
) {
	for packet in &packets.0 {
		events.count_sent(packet.type_id);
	}
}
