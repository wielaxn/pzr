//! Moves the datagrams waiting on the game socket into the inbox.

use std::net::SocketAddr;

use pz_entities::ResMut;

use crate::ecs::resources::datagrams::Datagrams;

/// Reads everything the socket holds without waiting. A host with no socket (a test) fills the inbox itself.
pub fn read_socket(mut datagrams: ResMut<Datagrams>) {
	let Datagrams {
		port,
		inbox,
		..
	} = &mut *datagrams;
	let Some(socket) = port.as_mut() else {
		return;
	};
	while let Ok(Some((from, _, bytes))) = socket.receive() {
		if let SocketAddr::V4(from) = from {
			inbox.push((from, bytes.to_vec()));
		}
	}
}
