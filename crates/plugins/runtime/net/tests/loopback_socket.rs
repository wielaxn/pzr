//! A socket bound through the host really carries datagrams through the pump's `read_socket` and `write_socket` systems, on the loopback
//! interface and with no stock server: an offline connection request goes in and the server's reply comes out.

mod common;

use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::time::{Duration, Instant};

use common::synthetic;
use pz_net::socket::UdpSocketHandle;
use pz_net::{ServerHost, ServerOptions};
use pz_protocol::{Datagram, OfflineFields};

const LOOPBACK_ANY_PORT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0);
const SERVER_GUID: u64 = 0x0006_5A0F_1234_5678;
const PROTOCOL: u8 = 6;
const MTU: u16 = 1492;
const WAIT: Duration = Duration::from_secs(5);

fn request() -> Vec<u8> {
	let fields = OfflineFields::OpenRequest1 {
		protocol: PROTOCOL,
		mtu: MTU,
	};
	Datagram::Offline(fields.to_message().unwrap()).encode().unwrap()
}

/// Sends the request to `server`, ticks the host until a datagram comes back, and returns its fields.
fn ask(
	host: &mut ServerHost,
	server: SocketAddr,
) -> OfflineFields {
	let client = UdpSocket::bind(LOOPBACK_ANY_PORT).unwrap();
	client.set_nonblocking(true).unwrap();
	client.send_to(&request(), server).unwrap();
	let deadline = Instant::now() + WAIT;
	let mut buffer = [0u8; 2048];
	while Instant::now() < deadline {
		host.step_socket();
		if let Ok((length, _)) = client.recv_from(&mut buffer) {
			let Datagram::Offline(message) = Datagram::decode(&buffer[..length]).unwrap() else {
				panic!("the reply is not an offline message");
			};
			return message.fields().unwrap();
		}
		std::thread::sleep(Duration::from_millis(1));
	}
	panic!("no reply came back through the sockets within {WAIT:?}");
}

fn is_the_server_reply(fields: &OfflineFields) -> bool {
	matches!(
		fields,
		OfflineFields::OpenReply1 {
			server_guid: SERVER_GUID,
			mtu: MTU,
			..
		}
	)
}

#[test]
fn a_host_made_with_listen_answers_a_request_on_its_socket() {
	let options = ServerOptions::new(LOOPBACK_ANY_PORT, SERVER_GUID);
	let (mut host, address) =
		ServerHost::listen(options, Box::new(synthetic::content()), LOOPBACK_ANY_PORT).unwrap();
	assert!(is_the_server_reply(&ask(&mut host, address)));
}

#[test]
fn a_socket_attached_after_the_app_is_finished_is_used_by_the_next_tick() {
	let options = ServerOptions::new(LOOPBACK_ANY_PORT, SERVER_GUID);
	let mut host = ServerHost::new(options, Box::new(synthetic::content()), 0).unwrap();
	assert_eq!(host.socket_now(), None, "no socket yet");
	let socket = UdpSocketHandle::bind(LOOPBACK_ANY_PORT).unwrap();
	let address = socket.local_addr().unwrap();
	host.attach(socket);
	assert!(host.socket_now().is_some());
	assert!(is_the_server_reply(&ask(&mut host, address)));
}
