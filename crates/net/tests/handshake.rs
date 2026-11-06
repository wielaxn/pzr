//! The client handshake against a scripted server: the happy path, repeats of lost offline requests, and the
//! refusals (spec raknet-transport T2.5, T4).

use std::net::{Ipv4Addr, SocketAddrV4};

use pz_net::transport::client::ClientTransportConfig;
use pz_net::transport::{ClientTransport, ConnectFailure, TransportEvent};
use pz_protocol::raknet::connection::INTERNAL_ADDRESS_COUNT;
use pz_protocol::{
	Address, ConnectionMessage, DataDatagram, Datagram, Frame, OfflineFields, OrderingInfo,
};

const SERVER: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 16261);
const SERVER_GUID: u64 = 0x0006_5A0F_1234_5678;

fn transport(now: u64) -> ClientTransport {
	ClientTransport::new(ClientTransportConfig::new(SERVER, 77), now)
}

fn offline(fields: &OfflineFields) -> Vec<u8> {
	Datagram::Offline(fields.to_message().unwrap())
		.encode()
		.unwrap()
}

fn offline_fields(bytes: &[u8]) -> OfflineFields {
	let Datagram::Offline(message) = Datagram::decode(bytes).unwrap() else {
		panic!("not an offline message");
	};
	message.fields().unwrap()
}

fn drain(t: &mut ClientTransport) -> Vec<Vec<u8>> {
	std::iter::from_fn(|| t.pop_datagram()).collect()
}

fn client_address() -> Address {
	Address {
		ip: Ipv4Addr::LOCALHOST,
		port: 50000,
	}
}

fn accepted() -> Vec<u8> {
	let message = ConnectionMessage::Accepted {
		client_address: client_address(),
		system_index: 0,
		internal_addresses: [client_address(); INTERNAL_ADDRESS_COUNT],
		request_time: 5,
		server_time: 99,
	};
	let frame = Frame::reliable_ordered(
		0,
		OrderingInfo {
			index: 0,
			channel: 0,
		},
		message.encode().unwrap(),
	);
	Datagram::Data(DataDatagram::new(0, vec![frame]))
		.encode()
		.unwrap()
}

#[test]
fn the_happy_path_goes_through_both_offline_requests_and_the_connected_handshake() {
	let mut client = transport(0);
	let first = drain(&mut client);
	assert_eq!(first.len(), 1);
	assert_eq!(
		first[0].len(),
		1464,
		"request 1 is padded to the MTU minus 28 (spec T2.1)"
	);
	assert!(matches!(
		offline_fields(&first[0]),
		OfflineFields::OpenRequest1 {
			protocol: 6,
			mtu: 1492
		}
	));

	client.handle_datagram(
		1,
		&offline(&OfflineFields::OpenReply1 {
			server_guid: SERVER_GUID,
			security: 0,
			mtu: 1492,
		}),
	);
	let second = drain(&mut client);
	let OfflineFields::OpenRequest2 {
		server_address,
		mtu,
		client_guid,
	} = offline_fields(&second[0])
	else {
		panic!("request 2 expected");
	};
	assert_eq!((server_address.port, mtu, client_guid), (16261, 1492, 77));

	let reply2 = OfflineFields::OpenReply2 {
		server_guid: SERVER_GUID,
		client_address: client_address(),
		mtu: 1492,
		security: 0,
	};
	client.handle_datagram(2, &offline(&reply2));
	client.update(2);
	assert!(!client.is_connected());
	let request = drain(&mut client);
	let Datagram::Data(data) = Datagram::decode(&request[0]).unwrap() else {
		panic!("data")
	};
	let message = ConnectionMessage::decode(&data.frames[0].payload).unwrap();
	assert_eq!(
		message,
		ConnectionMessage::Request {
			guid: 77,
			time: 2,
			security: 0
		}
	);

	client.handle_datagram(3, &accepted());
	assert!(client.is_connected());
	assert_eq!(client.pop_event(), Some(TransportEvent::Connected));
	client.update(3);
	let sent = drain(&mut client);
	let reply: Vec<_> = sent
		.iter()
		.filter_map(|d| match Datagram::decode(d) {
			Ok(Datagram::Data(data)) => ConnectionMessage::decode(&data.frames[0].payload).ok(),
			_ => None,
		})
		.collect();
	assert!(
		reply.iter().any(|m| matches!(
			m,
			ConnectionMessage::NewIncomingConnection {
				server_time: 99,
				client_time: 3,
				..
			}
		)),
		"the server's time is echoed back (spec T4.3)"
	);
}

#[test]
fn a_lost_request_is_sent_again_after_a_second_and_given_up_after_five_sends() {
	let mut client = transport(0);
	assert_eq!(drain(&mut client).len(), 1);
	client.update(999);
	assert!(drain(&mut client).is_empty());
	for send in 2..=5 {
		client.update(1000 * (send - 1));
		assert_eq!(drain(&mut client).len(), 1, "send {send}");
	}
	client.update(4999);
	assert_eq!(client.pop_event(), None);
	client.update(5000);
	assert!(drain(&mut client).is_empty());
	assert_eq!(
		client.pop_event(),
		Some(TransportEvent::ConnectFailed(ConnectFailure::NoAnswer))
	);
}

#[test]
fn an_incompatible_protocol_reply_fails_the_connect_with_the_servers_version() {
	let mut client = transport(0);
	drain(&mut client);
	client.handle_datagram(
		1,
		&offline(&OfflineFields::IncompatibleProtocol {
			protocol: 11,
			server_guid: SERVER_GUID,
		}),
	);
	assert_eq!(
		client.pop_event(),
		Some(TransportEvent::ConnectFailed(
			ConnectFailure::IncompatibleProtocol {
				server_protocol: 11
			}
		))
	);
}

#[test]
fn game_packets_before_the_handshake_is_done_are_not_sent() {
	let mut client = transport(0);
	drain(&mut client);
	client.send_game(1, b"early", pz_net::Delivery::Reliable);
	client.update(1);
	assert!(drain(&mut client).is_empty());
}
