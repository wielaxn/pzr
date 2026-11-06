//! The one place that touches the network: non-blocking `std::net::UdpSocket`s and loops that move datagrams
//! between them and the state machines. The state machines never see a socket, so tests do not need one.
//!
//! - [`UdpEndpoint`]: a client socket aimed at one server, driving a [`crate::ClientSession`].
//! - [`ServerEndpoint`]: a server socket for many clients, driving a [`crate::Server`].
//! - [`UdpSocketHandle`] (in this file): what both share, the bound socket with its receive buffer and its clock.

mod client;
mod server;

use std::io::{self, ErrorKind};
use std::net::{SocketAddr, SocketAddrV4, UdpSocket};
use std::time::Instant;

use socket2::{Domain, Socket, Type};

use crate::clock::Millis;

pub use client::UdpEndpoint;
pub use server::ServerEndpoint;

/// Largest UDP payload we expect to receive.
const MAX_UDP_PAYLOAD: usize = 65_535;
/// Receive buffer asked of the operating system: a chunk burst arrives in a few milliseconds (the bot uses 8 MB).
const RECEIVE_BUFFER_BYTES: usize = 8 << 20;

/// A bound non-blocking UDP socket, a receive buffer and a millisecond clock that starts when it is made.
#[derive(Debug)]
pub struct UdpSocketHandle {
	socket: UdpSocket,
	started: Instant,
	buffer: Vec<u8>,
}

impl UdpSocketHandle {
	/// Binds `local` with the large receive buffer.
	pub fn bind(local: SocketAddrV4) -> io::Result<Self> {
		let socket = Socket::new(Domain::IPV4, Type::DGRAM, None)?;
		socket.set_recv_buffer_size(RECEIVE_BUFFER_BYTES)?;
		socket.bind(&SocketAddr::V4(local).into())?;
		socket.set_nonblocking(true)?;
		Ok(Self {
			socket: UdpSocket::from(socket),
			started: Instant::now(),
			buffer: vec![0; MAX_UDP_PAYLOAD],
		})
	}

	/// Milliseconds since the socket was made.
	pub fn now(&self) -> Millis {
		self.started.elapsed().as_millis() as Millis
	}

	/// The local address.
	pub fn local_addr(&self) -> io::Result<SocketAddr> {
		self.socket.local_addr()
	}

	/// The next waiting datagram with its sender and the time it was read, or `None` when nothing waits. A connection
	/// reset reported by the system for an earlier send is skipped.
	pub fn receive(&mut self) -> io::Result<Option<(SocketAddr, Millis, &[u8])>> {
		loop {
			match self.socket.recv_from(&mut self.buffer) {
				Ok((length, from)) => {
					let now = self.started.elapsed().as_millis() as Millis;
					return Ok(Some((from, now, &self.buffer[..length])));
				}
				Err(error) if error.kind() == ErrorKind::WouldBlock => return Ok(None),
				Err(error) if error.kind() == ErrorKind::ConnectionReset => continue,
				Err(error) => return Err(error),
			}
		}
	}

	/// Sends one datagram. A full send buffer drops it, as the network would; the transport sends reliable frames
	/// again.
	pub fn send(&self, bytes: &[u8], to: SocketAddrV4) -> io::Result<()> {
		match self.socket.send_to(bytes, to) {
			Ok(_) => Ok(()),
			Err(error) if error.kind() == ErrorKind::WouldBlock => Ok(()),
			Err(error) => Err(error),
		}
	}
}
