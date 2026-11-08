//! The server end of connecting: answers the offline handshake for any number of clients and keeps one
//! [`Connection`] per client address (spec raknet-transport T1 to T4).
//!
//! Sequence per client: the client's open request 1 and 2 are answered at once, its connection request is answered
//! with "connection accepted", and its "new incoming connection" completes the handshake. Game packets flow after
//! that. Like the rest of the transport this reads no clock and no socket.

use std::collections::{BTreeMap, VecDeque};
use std::net::SocketAddrV4;

use pz_protocol::game::envelope::build_envelope;
use pz_protocol::raknet::connection::INTERNAL_ADDRESS_COUNT;
use pz_protocol::raknet::offline::{PROTOCOL_VERSION, STANDARD_MTU, UDP_HEADER_BYTES};
use pz_protocol::{
	Address, ConnectionMessage, Datagram, OfflineFields, OfflineMessage, Reliability,
};

use crate::logic::transport::connection::{Connection, ConnectionEvent, ConnectionStats};
use crate::logic::transport::delivery::Delivery;
use crate::logic::transport::settings::Settings;
use crate::types::clock::Millis;

/// The channel of the connected handshake messages (spec T4.2).
const HANDSHAKE_CHANNEL: u8 = 0;
/// System index of the server in "connection accepted" (spec T4.2: 0).
const SERVER_SYSTEM_INDEX: u16 = 0;
/// How long a peer that was told to go keeps resending its last messages before it is forgotten (our own choice:
/// long enough for a lost refusal to be sent again several times at the server's 40 ms).
const CLOSING_GRACE: Millis = 1000;

/// Who the server is and how it talks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ServerTransportConfig {
	/// The address clients dial; listed as the server's interface address (spec T4.2).
	pub address: SocketAddrV4,
	/// A 64-bit value naming this server in the offline replies (spec T2.2).
	pub guid: u64,
	/// Timers and sizes of every connection; [`Settings::server`] holds the measured values.
	pub settings: Settings,
	/// Clients at once; further connection requests get "no free connections" (spec T4).
	pub max_connections: usize,
}

/// What the transport tells the server about one client.
#[derive(Debug, Clone, PartialEq)]
pub enum PeerEvent {
	/// The connected handshake finished; game packets may be sent.
	Connected,
	/// A game packet arrived.
	Game {
		/// Packet type id.
		type_id: u16,
		/// The body after the type id.
		body: Vec<u8>,
		/// Reliability of the frame that carried it.
		reliability: Reliability,
		/// Ordering channel, for ordered frames.
		channel: Option<u8>,
	},
	/// The client sent a disconnect notification.
	Disconnected,
	/// The client went silent for the timeout (spec checksum-and-loss L2: 10 s).
	TimedOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
	/// Open request 2 is answered; waiting for the connection request.
	AwaitConnectionRequest,
	/// "Connection accepted" is sent; waiting for "new incoming connection".
	AwaitNewIncoming,
	/// Game packets flow.
	Connected,
	/// We told the client to go; resending until the grace ends.
	Closing {
		since: Millis,
	},
}

#[derive(Debug)]
struct Peer {
	step: Step,
	connection: Connection,
}

/// The server's end of every connection.
#[derive(Debug)]
pub struct ServerTransport {
	config: ServerTransportConfig,
	peers: BTreeMap<SocketAddrV4, Peer>,
	offline_outbox: VecDeque<(SocketAddrV4, Vec<u8>)>,
	events: VecDeque<(SocketAddrV4, PeerEvent)>,
}

impl ServerTransport {
	/// A transport with no clients.
	pub fn new(config: ServerTransportConfig) -> Self {
		Self {
			config,
			peers: BTreeMap::new(),
			offline_outbox: VecDeque::new(),
			events: VecDeque::new(),
		}
	}

	/// Clients with a connection now, including those still connecting.
	pub fn peer_count(&self) -> usize {
		self.peers.len()
	}

	/// The connected-phase counters of one client.
	pub fn stats(
		&self,
		peer: SocketAddrV4,
	) -> Option<ConnectionStats> {
		self.peers.get(&peer).map(|p| p.connection.stats())
	}

	/// True when the client finished the connected handshake and is not leaving.
	pub fn is_connected(
		&self,
		peer: SocketAddrV4,
	) -> bool {
		self.peers.get(&peer).is_some_and(|p| p.step == Step::Connected)
	}

	/// Queues a game packet for a client: the 0x86 envelope is added here. Nothing is sent to a client that is not
	/// connected.
	pub fn send_game(
		&mut self,
		peer: SocketAddrV4,
		type_id: u16,
		body: &[u8],
		delivery: Delivery,
	) {
		if let Some(p) = self.peers.get_mut(&peer)
			&& p.step == Step::Connected
		{
			p.connection.send(&build_envelope(type_id, body), delivery);
		}
	}

	/// Tells a client to go (spec T4.6) and keeps its connection for a moment so the notice can be sent again.
	pub fn disconnect(
		&mut self,
		peer: SocketAddrV4,
		now: Millis,
	) {
		if let Some(p) = self.peers.get_mut(&peer)
			&& !matches!(p.step, Step::Closing { .. })
		{
			p.connection.close(now);
			p.step = Step::Closing {
				since: now,
			};
		}
	}

	/// Takes one UDP payload received from `from`.
	pub fn handle_datagram(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
		bytes: &[u8],
	) {
		match Datagram::decode(bytes) {
			Ok(Datagram::Offline(message)) => self.on_offline_message(now, from, &message),
			Ok(_) => self.on_connected_datagram(now, from, bytes),
			Err(_) => {}
		}
	}

	fn on_connected_datagram(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
		bytes: &[u8],
	) {
		let Some(peer) = self.peers.get_mut(&from) else {
			return;
		};
		peer.connection.handle_datagram(now, bytes);
		self.drain_connection(now, from);
	}

	// ---- the offline handshake

	fn on_offline_message(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
		message: &OfflineMessage,
	) {
		let Ok(fields) = message.fields() else {
			return;
		};
		let reply = match fields {
			OfflineFields::Ping {
				time,
				..
			} => Some(OfflineFields::Pong {
				time,
				server_guid: self.config.guid,
			}),
			OfflineFields::OpenRequest1 {
				protocol,
				mtu,
			} => Some(self.answer_request_1(protocol, mtu)),
			OfflineFields::OpenRequest2 {
				mtu,
				..
			} => self.answer_request_2(now, from, mtu),
			_ => None,
		};
		if let Some(reply) = reply {
			self.queue_offline(from, &reply);
		}
	}

	fn answer_request_1(
		&self,
		protocol: u8,
		mtu: u16,
	) -> OfflineFields {
		if protocol != PROTOCOL_VERSION {
			return OfflineFields::IncompatibleProtocol {
				protocol: PROTOCOL_VERSION,
				server_guid: self.config.guid,
			};
		}
		OfflineFields::OpenReply1 {
			server_guid: self.config.guid,
			security: 0,
			mtu: mtu.min(STANDARD_MTU),
		}
	}

	fn answer_request_2(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
		mtu: u16,
	) -> Option<OfflineFields> {
		let mtu = mtu.min(STANDARD_MTU);
		if !self.peers.contains_key(&from) {
			self.peers.insert(from, self.new_peer(now, mtu));
		}
		Some(OfflineFields::OpenReply2 {
			server_guid: self.config.guid,
			client_address: address_of(from),
			mtu,
			security: 0,
		})
	}

	fn new_peer(
		&self,
		now: Millis,
		mtu: u16,
	) -> Peer {
		let mut connection = Connection::new(self.config.settings, now);
		connection.set_max_datagram_bytes(usize::from(mtu).saturating_sub(UDP_HEADER_BYTES));
		Peer {
			step: Step::AwaitConnectionRequest,
			connection,
		}
	}

	fn queue_offline(
		&mut self,
		to: SocketAddrV4,
		fields: &OfflineFields,
	) {
		let datagram = fields.to_message().map(Datagram::Offline).and_then(|d| d.encode());
		if let Ok(bytes) = datagram {
			self.offline_outbox.push_back((to, bytes));
		}
	}

	// ---- the connected handshake and the events of a connection

	fn drain_connection(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
	) {
		while let Some(event) = self.next_connection_event(from) {
			match event {
				ConnectionEvent::Handshake(message) => {
					self.on_handshake_message(now, from, message)
				}
				ConnectionEvent::Game {
					type_id,
					body,
					reliability,
					channel,
				} => self.on_game_packet(from, type_id, body, reliability, channel),
				ConnectionEvent::Disconnected => self.on_peer_gone(from, PeerEvent::Disconnected),
				ConnectionEvent::TimedOut => self.on_peer_gone(from, PeerEvent::TimedOut),
			}
		}
	}

	fn next_connection_event(
		&mut self,
		from: SocketAddrV4,
	) -> Option<ConnectionEvent> {
		self.peers.get_mut(&from)?.connection.pop_event()
	}

	fn on_handshake_message(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
		message: ConnectionMessage,
	) {
		match message {
			ConnectionMessage::Request {
				time,
				..
			} => self.on_connection_request(now, from, time),
			ConnectionMessage::NewIncomingConnection {
				..
			} => self.on_new_incoming(now, from),
			_ => {}
		}
	}

	fn on_connection_request(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
		request_time: u64,
	) {
		let full = self.peers.len() > self.config.max_connections;
		let Some(peer) = self.peers.get_mut(&from) else {
			return;
		};
		if peer.step != Step::AwaitConnectionRequest {
			return;
		}
		let answer = if full {
			ConnectionMessage::NoFreeConnections
		} else {
			peer.step = Step::AwaitNewIncoming;
			accepted(self.config.address, from, request_time, now)
		};
		peer.connection.send_connection_message(
			&answer,
			Delivery::ReliableOrdered {
				channel: HANDSHAKE_CHANNEL,
			},
		);
	}

	fn on_new_incoming(
		&mut self,
		now: Millis,
		from: SocketAddrV4,
	) {
		let Some(peer) = self.peers.get_mut(&from) else {
			return;
		};
		if peer.step != Step::AwaitNewIncoming {
			return;
		}
		peer.step = Step::Connected;
		peer.connection.start_keepalive(now);
		self.events.push_back((from, PeerEvent::Connected));
	}

	fn on_game_packet(
		&mut self,
		from: SocketAddrV4,
		type_id: u16,
		body: Vec<u8>,
		reliability: Reliability,
		channel: Option<u8>,
	) {
		if self.is_connected(from) {
			self.events.push_back((
				from,
				PeerEvent::Game {
					type_id,
					body,
					reliability,
					channel,
				},
			));
		}
	}

	fn on_peer_gone(
		&mut self,
		from: SocketAddrV4,
		event: PeerEvent,
	) {
		let closing = self.peers.get(&from).is_some_and(|p| matches!(p.step, Step::Closing { .. }));
		if !closing {
			self.events.push_back((from, event));
		}
		self.peers.remove(&from);
	}

	// ---- time

	/// Runs the timers of every connection and forgets clients whose grace is over.
	pub fn update(
		&mut self,
		now: Millis,
	) {
		let addresses: Vec<SocketAddrV4> = self.peers.keys().copied().collect();
		for address in addresses {
			if let Some(peer) = self.peers.get_mut(&address) {
				peer.connection.update(now);
			}
			self.drain_connection(now, address);
			self.forget_if_grace_is_over(now, address);
		}
	}

	fn forget_if_grace_is_over(
		&mut self,
		now: Millis,
		address: SocketAddrV4,
	) {
		let expired = self.peers.get(&address).is_some_and(
			|p| matches!(p.step, Step::Closing { since } if now.saturating_sub(since) >= CLOSING_GRACE),
		);
		if expired {
			self.peers.remove(&address);
		}
	}

	/// The next datagram to put on the wire, with its destination.
	pub fn pop_datagram(&mut self) -> Option<(SocketAddrV4, Vec<u8>)> {
		if let Some(offline) = self.offline_outbox.pop_front() {
			return Some(offline);
		}
		self.peers
			.iter_mut()
			.find_map(|(address, peer)| peer.connection.pop_datagram().map(|d| (*address, d)))
	}

	/// The next event.
	pub fn pop_event(&mut self) -> Option<(SocketAddrV4, PeerEvent)> {
		self.events.pop_front()
	}

	/// The earliest time [`ServerTransport::update`] has work to do.
	pub fn next_wake(&self) -> Option<Millis> {
		self.peers
			.values()
			.filter_map(|peer| match peer.step {
				Step::Closing {
					since,
				} => Some(since + CLOSING_GRACE),
				_ => peer.connection.next_wake(),
			})
			.min()
	}

	/// True when something is queued and a call to [`ServerTransport::update`] would send it.
	pub fn has_pending_output(&self) -> bool {
		!self.offline_outbox.is_empty()
			|| self.peers.values().any(|peer| peer.connection.has_pending_output())
	}
}

/// "Connection accepted" (spec T4.2): the client's address, the server's own address listed as every interface,
/// the time from the request, and the server clock.
fn accepted(
	server: SocketAddrV4,
	client: SocketAddrV4,
	request_time: u64,
	now: Millis,
) -> ConnectionMessage {
	ConnectionMessage::Accepted {
		client_address: address_of(client),
		system_index: SERVER_SYSTEM_INDEX,
		internal_addresses: [address_of(server); INTERNAL_ADDRESS_COUNT],
		request_time,
		server_time: now,
	}
}

fn address_of(address: SocketAddrV4) -> Address {
	Address {
		ip: *address.ip(),
		port: address.port(),
	}
}
