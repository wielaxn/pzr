//! The server's socket loop: a [`UdpSocketHandle`] bound to the game port, driving a [`Server`].

use std::io;
use std::net::{SocketAddr, SocketAddrV4};
use std::thread;
use std::time::{Duration, Instant};

use crate::clock::Millis;
use crate::server::{Server, ServerEvent};
use crate::socket::UdpSocketHandle;

/// Longest sleep between polls, so a quiet link still runs the timers promptly.
const MAX_SLEEP: Duration = Duration::from_millis(2);

/// A UDP socket bound to the game port of a [`Server`].
#[derive(Debug)]
pub struct ServerEndpoint {
	socket: UdpSocketHandle,
}

impl ServerEndpoint {
	/// Binds `local`. Port 0 picks a free port; [`ServerEndpoint::local_addr`] says which.
	pub fn bind(local: SocketAddrV4) -> io::Result<Self> {
		Ok(Self {
			socket: UdpSocketHandle::bind(local)?,
		})
	}

	/// Milliseconds since the endpoint was made; the server runs on this clock.
	pub fn now(&self) -> Millis {
		self.socket.now()
	}

	/// The bound address.
	pub fn local_addr(&self) -> io::Result<SocketAddr> {
		self.socket.local_addr()
	}

	/// Moves everything waiting on the socket into the server, runs its timers and sends what it produced.
	/// Returns the number of datagrams received.
	pub fn step(&mut self, server: &mut Server) -> io::Result<usize> {
		let mut received = 0;
		while let Some((from, now, bytes)) = self.socket.receive()? {
			if let SocketAddr::V4(from) = from {
				server.handle_datagram(now, from, bytes);
				received += 1;
			}
		}
		server.update(self.socket.now());
		self.send_all(server)?;
		Ok(received)
	}

	fn send_all(&self, server: &mut Server) -> io::Result<()> {
		while let Some((to, datagram)) = server.pop_datagram() {
			self.socket.send(&datagram, to)?;
		}
		Ok(())
	}

	/// Runs the server for `duration` (or until `on_event` returns false), handing every event to `on_event`.
	pub fn run_for(
		&mut self,
		server: &mut Server,
		duration: Duration,
		mut on_event: impl FnMut(&Server, ServerEvent) -> bool,
	) -> io::Result<()> {
		let end = Instant::now() + duration;
		while Instant::now() < end {
			let received = self.step(server)?;
			while let Some(event) = server.pop_event() {
				if !on_event(server, event) {
					return Ok(());
				}
			}
			if received == 0 {
				thread::sleep(MAX_SLEEP);
			}
		}
		Ok(())
	}
}
