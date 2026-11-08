//! Writes the answers as the packets that go on the wire.

use pz_entities::In;

use crate::ecs::handoffs::{PeriodicReplies, ReadyReplies, WirePackets};
use crate::logic::encode::wire_packet;

/// The answers to this tick's requests first, then the repeating packets, each with the body written and the delivery its type calls for.
/// A message that does not fit its layout is dropped.
pub fn encode_packets(
	answers: In<ReadyReplies>,
	periodic: In<PeriodicReplies>,
) -> WirePackets {
	let packets = answers
		.0
		.iter()
		.chain(periodic.0.iter())
		.filter_map(|reply| wire_packet(reply.client, &reply.kind))
		.collect();
	WirePackets(packets)
}
