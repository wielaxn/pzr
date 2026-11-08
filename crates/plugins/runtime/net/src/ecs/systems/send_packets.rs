//! Hands the packets to the link, which sends them reliably, in order or as their delivery says.

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::WirePackets;
use crate::ecs::resources::link::RakNetLink;

/// Queues each packet on the connection of its client.
pub fn send_packets(
	packets: In<WirePackets>,
	mut link: ResMut<RakNetLink>,
) {
	for packet in &packets.0 {
		link.0.send_game(packet.client, packet.type_id, &packet.body, packet.delivery);
	}
}
