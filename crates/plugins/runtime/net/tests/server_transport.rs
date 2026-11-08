//! The server's transport against the client's: the offline handshake, the connected handshake, game packets both
//! ways, a disconnect and the silence timeout (spec raknet-transport T1 to T4, checksum-and-loss L2).

use std::net::{Ipv4Addr, SocketAddrV4};

use pz_net::Millis;
use pz_net::transport::client::ClientTransportConfig;
use pz_net::transport::{
	ClientTransport, Delivery, PeerEvent, ServerTransport, ServerTransportConfig, Settings,
	TransportEvent,
};
use pz_protocol::{Datagram, OfflineFields};

const SERVER: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 16261);
const CLIENT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 50001);
const SERVER_GUID: u64 = 0x0006_5A0F_1234_5678;

fn server_transport() -> ServerTransport {
	ServerTransport::new(ServerTransportConfig {
		address: SERVER,
		guid: SERVER_GUID,
		settings: Settings::server(),
		max_connections: 8,
	})
}

fn offline(fields: &OfflineFields) -> Vec<u8> {
	Datagram::Offline(fields.to_message().unwrap()).encode().unwrap()
}

fn offline_fields(bytes: &[u8]) -> OfflineFields {
	let Datagram::Offline(message) = Datagram::decode(bytes).unwrap() else {
		panic!("not an offline message");
	};
	message.fields().unwrap()
}

/// A client and a server wired directly to each other, one millisecond per step.
struct Wire {
	client: ClientTransport,
	server: ServerTransport,
	now: Millis,
	client_events: Vec<TransportEvent>,
	server_events: Vec<PeerEvent>,
}

impl Wire {
	fn new() -> Self {
		Self {
			client: ClientTransport::new(ClientTransportConfig::new(SERVER, 77), 0),
			server: server_transport(),
			now: 0,
			client_events: Vec::new(),
			server_events: Vec::new(),
		}
	}

	fn run(
		&mut self,
		milliseconds: Millis,
	) {
		for _ in 0..milliseconds {
			self.now += 1;
			self.client.update(self.now);
			self.server.update(self.now);
			while let Some(datagram) = self.client.pop_datagram() {
				self.server.handle_datagram(self.now, CLIENT, &datagram);
			}
			while let Some((to, datagram)) = self.server.pop_datagram() {
				assert_eq!(to, CLIENT);
				self.client.handle_datagram(self.now, &datagram);
			}
			while let Some(event) = self.client.pop_event() {
				self.client_events.push(event);
			}
			while let Some((from, event)) = self.server.pop_event() {
				assert_eq!(from, CLIENT);
				self.server_events.push(event);
			}
		}
	}

	fn game_packets_at_server(&self) -> Vec<(u16, Vec<u8>)> {
		self.server_events
			.iter()
			.filter_map(|e| match e {
				PeerEvent::Game {
					type_id,
					body,
					..
				} => Some((*type_id, body.clone())),
				_ => None,
			})
			.collect()
	}
}

#[test]
fn request_1_is_answered_with_the_same_mtu_and_the_server_guid() {
	let mut server = server_transport();
	let request = OfflineFields::OpenRequest1 {
		protocol: 6,
		mtu: 1492,
	};
	server.handle_datagram(0, CLIENT, &offline(&request));
	let (to, reply) = server.pop_datagram().unwrap();
	assert_eq!(to, CLIENT);
	assert_eq!(reply.len(), 28, "spec T1.3");
	assert!(matches!(
		offline_fields(&reply),
		OfflineFields::OpenReply1 {
			server_guid: SERVER_GUID,
			security: 0,
			mtu: 1492
		}
	));
}

#[test]
fn a_request_1_from_another_protocol_version_is_told_which_one_is_accepted() {
	let mut server = server_transport();
	for protocol in [5u8, 11] {
		let request = OfflineFields::OpenRequest1 {
			protocol,
			mtu: 1492,
		};
		server.handle_datagram(0, CLIENT, &offline(&request));
		let (_, reply) = server.pop_datagram().unwrap();
		assert_eq!(reply.len(), 26, "spec T2.5");
		assert!(matches!(
			offline_fields(&reply),
			OfflineFields::IncompatibleProtocol {
				protocol: 6,
				..
			}
		));
	}
}

#[test]
fn request_2_is_answered_with_the_clients_address_as_the_server_sees_it() {
	let mut server = server_transport();
	let request = OfflineFields::OpenRequest2 {
		server_address: pz_protocol::Address {
			ip: *SERVER.ip(),
			port: SERVER.port(),
		},
		mtu: 1492,
		client_guid: 77,
	};
	server.handle_datagram(0, CLIENT, &offline(&request));
	let (_, reply) = server.pop_datagram().unwrap();
	assert_eq!(reply.len(), 35, "spec T1.5");
	let OfflineFields::OpenReply2 {
		client_address,
		mtu,
		..
	} = offline_fields(&reply)
	else {
		panic!("reply 2");
	};
	assert_eq!((client_address.port, mtu), (CLIENT.port(), 1492));
	assert_eq!(server.peer_count(), 1);
}

#[test]
fn an_unconnected_ping_gets_a_pong_with_the_same_time() {
	let mut server = server_transport();
	let ping = OfflineFields::Ping {
		open_connections_only: true,
		time: 4242,
		client_guid: 1,
	};
	server.handle_datagram(0, CLIENT, &offline(&ping));
	let (_, reply) = server.pop_datagram().unwrap();
	assert_eq!(reply.len(), 33, "spec T1.7");
	assert!(matches!(
		offline_fields(&reply),
		OfflineFields::Pong {
			time: 4242,
			server_guid: SERVER_GUID
		}
	));
}

#[test]
fn garbage_and_data_from_a_stranger_get_no_reply() {
	let mut server = server_transport();
	server.handle_datagram(0, CLIENT, &[0x42, 1, 2, 3]);
	server.handle_datagram(0, CLIENT, &[0x84, 0, 0, 0]);
	server.update(10);
	assert!(server.pop_datagram().is_none());
	assert_eq!(server.peer_count(), 0);
}

#[test]
fn the_client_transport_connects_to_the_server_transport() {
	let mut wire = Wire::new();
	wire.run(100);
	assert!(wire.client.is_connected());
	assert!(wire.server.is_connected(CLIENT));
	assert_eq!(wire.server_events, vec![PeerEvent::Connected]);
	assert!(wire.client_events.contains(&TransportEvent::Connected));
}

#[test]
fn game_packets_travel_both_ways_after_the_handshake() {
	let mut wire = Wire::new();
	wire.run(100);
	wire.client.send_game(
		1,
		b"login",
		Delivery::ReliableOrdered {
			channel: 0,
		},
	);
	wire.server.send_game(CLIENT, 117, &[5; 3000], Delivery::Reliable);
	wire.run(100);
	assert_eq!(wire.game_packets_at_server(), vec![(1, b"login".to_vec())]);
	let at_client: Vec<_> = wire
		.client_events
		.iter()
		.filter_map(|e| match e {
			TransportEvent::Game {
				type_id,
				body,
				..
			} => Some((*type_id, body.len())),
			_ => None,
		})
		.collect();
	assert_eq!(at_client, vec![(117, 3000)], "a split message arrives whole");
}

#[test]
fn nothing_is_sent_to_a_client_that_has_not_finished_the_handshake() {
	let mut server = server_transport();
	server.send_game(CLIENT, 117, &[1], Delivery::Reliable);
	assert!(!server.has_pending_output());
}

#[test]
fn the_server_pings_the_client_so_a_quiet_session_stays_alive() {
	let mut wire = Wire::new();
	wire.run(30_000);
	assert!(wire.client.is_connected());
	assert!(wire.server.is_connected(CLIENT));
	let stats = wire.server.stats(CLIENT).unwrap();
	assert!(stats.pings_sent >= 5, "a ping about every 5 s: {}", stats.pings_sent);
}

#[test]
fn a_disconnect_by_the_server_reaches_the_client_and_the_peer_is_forgotten() {
	let mut wire = Wire::new();
	wire.run(100);
	wire.server.disconnect(CLIENT, wire.now);
	wire.run(1500);
	assert!(wire.client_events.contains(&TransportEvent::Disconnected));
	assert_eq!(wire.server.peer_count(), 0);
}

#[test]
fn a_disconnect_by_the_client_is_reported_once() {
	let mut wire = Wire::new();
	wire.run(100);
	wire.client.disconnect(wire.now);
	wire.run(100);
	let gone = wire.server_events.iter().filter(|e| **e == PeerEvent::Disconnected).count();
	assert_eq!(gone, 1);
	assert_eq!(wire.server.peer_count(), 0);
}

#[test]
fn a_client_that_goes_silent_is_dropped_after_ten_seconds() {
	let mut server = server_transport();
	let mut client = ClientTransport::new(ClientTransportConfig::new(SERVER, 77), 0);
	let mut now = 0;
	for _ in 0..100 {
		now += 1;
		client.update(now);
		while let Some(d) = client.pop_datagram() {
			server.handle_datagram(now, CLIENT, &d);
		}
		server.update(now);
		while let Some((_, d)) = server.pop_datagram() {
			client.handle_datagram(now, &d);
		}
	}
	assert!(server.is_connected(CLIENT));
	let silent_since = now;
	server.update(silent_since + 9_900);
	assert!(server.is_connected(CLIENT), "not yet");
	server.update(silent_since + 10_100);
	let events: Vec<_> = std::iter::from_fn(|| server.pop_event()).collect();
	assert!(events.iter().any(|(_, e)| *e == PeerEvent::TimedOut));
	assert_eq!(server.peer_count(), 0);
}

#[test]
fn a_second_request_2_from_the_same_address_does_not_make_a_second_peer() {
	let mut server = server_transport();
	let request = OfflineFields::OpenRequest2 {
		server_address: pz_protocol::Address {
			ip: *SERVER.ip(),
			port: SERVER.port(),
		},
		mtu: 1492,
		client_guid: 77,
	};
	server.handle_datagram(0, CLIENT, &offline(&request));
	server.handle_datagram(1, CLIENT, &offline(&request));
	assert_eq!(server.peer_count(), 1);
}
