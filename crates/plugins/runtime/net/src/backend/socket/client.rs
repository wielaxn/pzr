//! The client's socket loop: a [`UdpSocketHandle`] aimed at one server, driving a [`ClientSession`].

use std::io;
use std::net::{SocketAddr, SocketAddrV4};
use std::thread;
use std::time::{Duration, Instant};

use crate::backend::socket::UdpSocketHandle;
use crate::logic::client_session::ClientSession;
use crate::types::clock::Millis;

/// Longest sleep between polls, so a quiet link still runs the timers promptly.
const MAX_SLEEP: Duration = Duration::from_millis(2);

/// A UDP socket aimed at one server, with a millisecond clock that starts when it is made.
#[derive(Debug)]
pub struct UdpEndpoint {
	socket: UdpSocketHandle,
	server: SocketAddrV4,
}

impl UdpEndpoint {
	/// Binds an ephemeral local port and aims at `server`.
	pub fn connect(server: SocketAddrV4) -> io::Result<Self> {
		let any_port = SocketAddrV4::new([0, 0, 0, 0].into(), 0);
		Ok(Self {
			socket: UdpSocketHandle::bind(any_port)?,
			server,
		})
	}

	/// Milliseconds since the endpoint was made.
	pub fn now(&self) -> Millis {
		self.socket.now()
	}

	/// Our local address.
	pub fn local_addr(&self) -> io::Result<SocketAddr> {
		self.socket.local_addr()
	}

	/// Moves everything waiting on the socket into the session, runs its timers and sends what it produced.
	/// Returns the number of datagrams received.
	pub fn step(
		&mut self,
		session: &mut ClientSession,
	) -> io::Result<usize> {
		let mut received = 0;
		while let Some((from, now, bytes)) = self.socket.receive()? {
			if from == SocketAddr::V4(self.server) {
				session.handle_datagram(now, bytes);
				received += 1;
			}
		}
		session.update(self.socket.now());
		self.send_all(session)?;
		Ok(received)
	}

	fn send_all(
		&self,
		session: &mut ClientSession,
	) -> io::Result<()> {
		while let Some(datagram) = session.pop_datagram() {
			self.socket.send(&datagram, self.server)?;
		}
		Ok(())
	}

	/// Runs the session for `duration`, handing every event to `on_event`. Stops early when `on_event` returns
	/// false. Sleeps a little when nothing arrived.
	pub fn run_for(
		&mut self,
		session: &mut ClientSession,
		duration: Duration,
		mut on_event: impl FnMut(&mut ClientSession, crate::logic::client_session::SessionEvent) -> bool,
	) -> io::Result<()> {
		let end = Instant::now() + duration;
		while Instant::now() < end {
			let received = self.step(session)?;
			while let Some(event) = session.pop_event() {
				if !on_event(session, event) {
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
