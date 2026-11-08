//! Where datagrams come in and go out of the app: the game socket and two mailboxes the host (a socket system, or a test) fills and empties.
//!
//! One resource, because the four systems that move datagrams each touch two of the three parts, and a lock costs about as much as a
//! small system's work.

use std::collections::VecDeque;
use std::net::SocketAddrV4;

use crate::backend::socket::UdpSocketHandle;

/// UDP payloads with the address they came from or go to.
pub type Datagram = (SocketAddrV4, Vec<u8>);

/// The game socket and the datagrams around it. Always present in the app, so the socket systems find it whenever the socket is attached;
/// with no socket, the host moves datagrams between the mailboxes and its own link.
#[derive(Default)]
pub struct Datagrams {
	/// The game socket, once the host has bound one.
	pub port: Option<UdpSocketHandle>,
	/// Received and not yet given to the link.
	pub inbox: Vec<Datagram>,
	/// What the link wants sent.
	pub outbox: VecDeque<Datagram>,
}
