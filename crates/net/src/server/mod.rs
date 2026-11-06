//! The server role of `pz-net`: transport for every client, one [`ServerSession`] each, and the seam to the world.
//!
//! [`Server`] is a pure state machine like the client's: datagrams (with the address they came from) and the time go
//! in; datagrams (with the address to send to) and [`ServerEvent`]s come out. The socket adapter is
//! [`crate::socket::ServerEndpoint`].
//!
//! What the server sends that comes from the world is asked of a [`ServerContent`]. The only implementation is the
//! REPLAY STUB in [`crate::replay_content`]: recorded stock-server traffic, no world, no simulation. It exists to test a
//! vanilla client against our server early (owner decision 2026-11-05); the world and simulation replace it.

pub mod accounts;
pub mod content;
pub mod events;
pub mod options;
pub mod session;

use std::collections::{BTreeMap, VecDeque};
use std::net::SocketAddrV4;

use crate::clock::Millis;
use crate::transport::{Delivery, PeerEvent, ServerTransport, ServerTransportConfig};

pub use accounts::{AccountBook, Refusal};
pub use content::{ContentPacket, ServerContent};
pub use events::{LeftReason, ServerEvent, ServerEventKind, ServerPhase, ServerStats};
pub use options::{MissingChunk, ServerOptions};
pub use session::{Outgoing, ServerEnv, ServerSession};

/// Clients the transport holds at once. Our own bound; the stock server's is the `MaxPlayers` option, which the login
/// checks (spec L12), and a few more connections may be in the handshake.
const TRANSPORT_HEADROOM: usize = 16;

/// A server for any number of clients.
pub struct Server {
	options: ServerOptions,
	content: Box<dyn ServerContent>,
	transport: ServerTransport,
	accounts: AccountBook,
	sessions: BTreeMap<SocketAddrV4, ServerSession>,
	world_started: Millis,
	events: VecDeque<ServerEvent>,
	stats: ServerStats,
}

impl Server {
	/// A server that starts its world clock at `now`.
	pub fn new(options: ServerOptions, content: Box<dyn ServerContent>, now: Millis) -> Self {
		let transport = ServerTransport::new(ServerTransportConfig {
			address: options.address,
			guid: options.guid,
			settings: options.transport,
			max_connections: options.max_players + TRANSPORT_HEADROOM,
		});
		Self {
			options,
			content,
			transport,
			accounts: AccountBook::default(),
			sessions: BTreeMap::new(),
			world_started: now,
			events: VecDeque::new(),
			stats: ServerStats::default(),
		}
	}

	/// Counters so far.
	pub fn stats(&self) -> &ServerStats {
		&self.stats
	}

	/// Clients with a session now.
	pub fn client_count(&self) -> usize {
		self.sessions.len()
	}

	/// The session of a client.
	pub fn session(&self, client: SocketAddrV4) -> Option<&ServerSession> {
		self.sessions.get(&client)
	}

	/// The accounts and users connected now.
	pub fn accounts(&self) -> &AccountBook {
		&self.accounts
	}

	/// Takes one UDP payload received from `from`.
	pub fn handle_datagram(&mut self, now: Millis, from: SocketAddrV4, bytes: &[u8]) {
		self.transport.handle_datagram(now, from, bytes);
		self.pump(now);
	}

	/// Runs the timers: the transport's, then the periodic packets of every session.
	pub fn update(&mut self, now: Millis) {
		self.transport.update(now);
		self.tick_sessions(now);
		self.pump(now);
		self.transport.update(now);
	}

	/// The next datagram to put on the wire, with its destination.
	pub fn pop_datagram(&mut self) -> Option<(SocketAddrV4, Vec<u8>)> {
		self.transport.pop_datagram()
	}

	/// The next event.
	pub fn pop_event(&mut self) -> Option<ServerEvent> {
		self.events.pop_front()
	}

	/// The earliest time [`Server::update`] has work to do.
	pub fn next_wake(&self) -> Option<Millis> {
		let sessions = self.sessions.values().filter_map(ServerSession::next_wake);
		self.transport.next_wake().into_iter().chain(sessions).min()
	}

	/// True when something is queued for sending.
	pub fn has_pending_output(&self) -> bool {
		self.transport.has_pending_output()
	}

	// ---- moving packets between the transport and the sessions

	fn pump(&mut self, now: Millis) {
		while let Some((client, event)) = self.transport.pop_event() {
			match event {
				PeerEvent::Connected => self.on_connected(now, client),
				PeerEvent::Game { type_id, body, .. } => {
					self.on_game_packet(now, client, type_id, &body)
				}
				PeerEvent::Disconnected => self.on_gone(client, LeftReason::Disconnected),
				PeerEvent::TimedOut => self.on_gone(client, LeftReason::TimedOut),
			}
		}
	}

	fn on_connected(&mut self, now: Millis, client: SocketAddrV4) {
		self.sessions.insert(client, ServerSession::new(now));
		self.record(client, ServerEventKind::Connected);
	}

	fn on_game_packet(&mut self, now: Millis, client: SocketAddrV4, type_id: u16, body: &[u8]) {
		*self.stats.received.entry(type_id).or_insert(0) += 1;
		let Some(session) = self.sessions.get_mut(&client) else {
			return;
		};
		let mut env = ServerEnv {
			options: &self.options,
			content: self.content.as_ref(),
			accounts: &mut self.accounts,
			world_started: self.world_started,
		};
		session.handle_packet(now, &mut env, type_id, body);
		self.flush_session(now, client);
	}

	fn tick_sessions(&mut self, now: Millis) {
		let clients: Vec<SocketAddrV4> = self.sessions.keys().copied().collect();
		for client in clients {
			let Some(session) = self.sessions.get_mut(&client) else {
				continue;
			};
			let mut env = ServerEnv {
				options: &self.options,
				content: self.content.as_ref(),
				accounts: &mut self.accounts,
				world_started: self.world_started,
			};
			session.tick(now, &mut env);
			self.flush_session(now, client);
		}
	}

	/// Moves what a session produced to the transport and the event queue, and disconnects a refused client.
	fn flush_session(&mut self, now: Millis, client: SocketAddrV4) {
		let Some(session) = self.sessions.get_mut(&client) else {
			return;
		};
		let mut packets = Vec::new();
		while let Some(packet) = session.pop_outgoing() {
			packets.push(packet);
		}
		let mut kinds = Vec::new();
		while let Some(kind) = session.pop_event() {
			kinds.push(kind);
		}
		let close = session.wants_to_close();
		for packet in packets {
			self.send(client, packet.type_id, &packet.body, packet.delivery);
		}
		for kind in kinds {
			self.record(client, kind);
		}
		if close {
			self.remove_client(now, client);
		}
	}

	fn send(&mut self, client: SocketAddrV4, type_id: u16, body: &[u8], delivery: Delivery) {
		*self.stats.sent.entry(type_id).or_insert(0) += 1;
		self.transport.send_game(client, type_id, body, delivery);
	}

	/// A refused client: what the session queued is sent, then the disconnect notice (spec L12).
	fn remove_client(&mut self, now: Millis, client: SocketAddrV4) {
		self.transport.disconnect(client, now);
		self.finish_session(client, LeftReason::Removed);
	}

	fn on_gone(&mut self, client: SocketAddrV4, reason: LeftReason) {
		self.finish_session(client, reason);
	}

	fn finish_session(&mut self, client: SocketAddrV4, reason: LeftReason) {
		let Some(mut session) = self.sessions.remove(&client) else {
			return;
		};
		let mut env = ServerEnv {
			options: &self.options,
			content: self.content.as_ref(),
			accounts: &mut self.accounts,
			world_started: self.world_started,
		};
		session.on_left(&mut env);
		self.record(client, ServerEventKind::Left(reason));
	}

	fn record(&mut self, client: SocketAddrV4, kind: ServerEventKind) {
		self.stats.count(&kind);
		self.events.push_back(ServerEvent { client, kind });
	}
}
