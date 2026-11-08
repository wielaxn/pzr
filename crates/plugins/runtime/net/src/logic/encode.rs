//! A reply message as the bytes of a packet body, and how the packet is delivered.

use pz_protocol::{Message, Writer};

use crate::logic::client_session::delivery_for;
use crate::logic::transport::Delivery;
use crate::types::reply::{ReplyKind, WirePacket};

/// The wire form of a message body, or `None` when it does not fit its layout.
pub fn write_message(message: &Message) -> Option<Vec<u8>> {
	let mut writer = Writer::new();
	message.write(&mut writer);
	writer.finish().ok()
}

/// The packet a finished reply is: the body written and the delivery its type calls for. An ask has no bytes yet.
pub fn wire_packet(
	client: std::net::SocketAddrV4,
	kind: &ReplyKind,
) -> Option<WirePacket> {
	let (type_id, body) = match kind {
		ReplyKind::Message(type_id, message) => (*type_id, write_message(message)?),
		ReplyKind::Body(type_id, body) => (*type_id, body.clone()),
		ReplyKind::Ask(_) => return None,
	};
	Some(WirePacket {
		client,
		type_id,
		body,
		delivery: delivery_of(type_id),
	})
}

/// How a packet of this type is delivered.
pub fn delivery_of(type_id: u16) -> Delivery {
	delivery_for(type_id)
}
