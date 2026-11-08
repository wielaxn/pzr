//! Puts the outbox on the game socket.

use pz_entities::ResMut;

use crate::ecs::resources::datagrams::Datagrams;

/// Sends each datagram and empties the outbox. A host with no socket (a test) empties the outbox itself.
pub fn write_socket(mut datagrams: ResMut<Datagrams>) {
	let Datagrams {
		port,
		outbox,
		..
	} = &mut *datagrams;
	let Some(socket) = port.as_ref() else {
		return;
	};
	for (to, datagram) in outbox.drain(..) {
		let _ = socket.send(&datagram, to);
	}
}
