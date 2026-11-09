//! A client session on a UDP socket: the login script of [`ClientSession`] played against a server, a few non-blocking steps at a time.

use std::io::ErrorKind;
use std::net::{SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use crate::logic::client_session::{ClientSession, SessionConfig, SessionEvent};
use crate::types::clock::Millis;

/// A datagram of the transport fits in this many bytes.
const DATAGRAM_BUFFER: usize = 4096;

/// A session and the socket it runs on. The caller steps it often (once a frame is enough).
pub struct UdpClient {
	socket: UdpSocket,
	server: SocketAddrV4,
	session: ClientSession,
	begun: Instant,
	datagrams_sent: u64,
	buffer: Vec<u8>,
}

impl UdpClient {
	/// Opens a socket and starts the login of `config`; the answers come in the steps that follow.
	pub fn connect(config: SessionConfig) -> Result<UdpClient, String> {
		let socket =
			UdpSocket::bind("0.0.0.0:0").map_err(|why| format!("cannot open a socket: {why}"))?;
		socket.set_nonblocking(true).map_err(|why| why.to_string())?;
		let server = config.server;
		Ok(UdpClient {
			socket,
			server,
			session: ClientSession::new(config, 0),
			begun: Instant::now(),
			datagrams_sent: 0,
			buffer: vec![0; DATAGRAM_BUFFER],
		})
	}

	/// Milliseconds since the socket was opened, the session's clock.
	pub fn now(&self) -> Millis {
		self.begun.elapsed().as_millis() as Millis
	}

	/// Takes in what the server sent, runs the session's timers and sends what it wants sent. Returns the phase changes seen.
	pub fn step(&mut self) -> Vec<SessionEvent> {
		self.step_walking(None)
	}

	/// Like [`UdpClient::step`], with the real time the player walked since the last step (a frame loop knows it to the nanosecond;
	/// the session's clock counts whole milliseconds). Without it the walk uses the milliseconds that passed.
	pub fn step_walking(
		&mut self,
		walked: Option<Duration>,
	) -> Vec<SessionEvent> {
		let now = self.now();
		loop {
			match self.socket.recv_from(&mut self.buffer) {
				Ok((length, _)) => self.session.handle_datagram(now, &self.buffer[..length]),
				Err(why) if why.kind() == ErrorKind::WouldBlock => break,
				Err(why) => {
					eprintln!("net: {why}");
					break;
				}
			}
		}
		match walked {
			Some(walked) => self.session.update_walking(now, walked.as_secs_f64()),
			None => self.session.update(now),
		}
		while let Some(datagram) = self.session.pop_datagram() {
			if self.socket.send_to(&datagram, self.server).is_ok() {
				self.datagrams_sent += 1;
			}
		}
		std::iter::from_fn(|| self.session.pop_event())
			.filter(|event| matches!(event, SessionEvent::PhaseChanged(_)))
			.collect()
	}

	/// Tells the server the client is leaving, and sends it.
	pub fn leave(&mut self) {
		let now = self.now();
		self.session.leave(now);
		self.step();
	}

	/// The session, to ask where the player stands and to give it walking commands.
	pub fn session(&self) -> &ClientSession {
		&self.session
	}

	pub fn session_mut(&mut self) -> &mut ClientSession {
		&mut self.session
	}

	/// Datagrams sent so far.
	pub fn datagrams_sent(&self) -> u64 {
		self.datagrams_sent
	}
}
