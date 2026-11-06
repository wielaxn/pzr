//! Helpers shared by the replay tests: reading a proxy capture, driving a session on recorded times, and decoding the
//! datagrams the session sends.
#![allow(dead_code)]

pub mod link;
pub mod synthetic;

use std::collections::BTreeMap;
use std::path::PathBuf;

use std::net::SocketAddrV4;

use pz_net::session::character::parse_request;
use pz_net::session::config::ChecksumDigests;
use pz_net::{ClientSession, Millis, SessionConfig, SessionEvent};
use pz_protocol::messages::checksum::ChecksumReport;
use pz_protocol::{
	AckDatagram, AckRecord, Datagram, Direction, Message as Decoded, OfflineFields, Packet,
	Reassembler, Reliability,
};
use serde_json::Value;

/// One captured UDP datagram.
#[derive(Clone)]
pub struct Row {
	pub time: Millis,
	pub direction: Direction,
	pub client: String,
	pub bytes: Vec<u8>,
}

fn captures_dir() -> PathBuf {
	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.local/captures")
}

/// The rows of one connection of a capture (the first client address unless `client_index` says otherwise), times in
/// milliseconds from the first row of that connection. `None` when the capture is not on this machine: the replay
/// tests then skip, because the captures are class B data that never leave `.local/`.
pub fn load_connection(name: &str, client_index: usize) -> Option<Vec<Row>> {
	let text = std::fs::read_to_string(captures_dir().join(name).join("datagrams.jsonl")).ok()?;
	let mut rows = Vec::new();
	let mut clients: Vec<String> = Vec::new();
	let mut first_mono = None;
	for line in text.lines().filter(|l| !l.trim().is_empty()) {
		let row: Value = serde_json::from_str(line).ok()?;
		let client = row["client"].as_str()?.to_owned();
		if !clients.contains(&client) {
			clients.push(client.clone());
		}
		if clients.get(client_index) != Some(&client) {
			continue;
		}
		let mono = row["mono"].as_f64()?;
		let origin = *first_mono.get_or_insert(mono);
		rows.push(Row {
			time: ((mono - origin) * 1000.0).round() as Millis,
			direction: Direction::from_short_name(row["dir"].as_str()?)?,
			client,
			bytes: hex(row["hex"].as_str()?),
		});
	}
	Some(rows)
}

fn hex(text: &str) -> Vec<u8> {
	(0..text.len() / 2)
		.map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
		.collect()
}

/// A message completed from frames.
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
	pub time: Millis,
	pub reliability: Reliability,
	pub channel: Option<u8>,
	pub payload: Vec<u8>,
}

impl Message {
	pub fn is_game(&self) -> bool {
		self.payload.first() == Some(&0x86)
	}

	pub fn type_id(&self) -> u16 {
		u16::from_be_bytes([self.payload[1], self.payload[2]])
	}

	pub fn body(&self) -> &[u8] {
		&self.payload[3..]
	}
}

/// Decodes a stream of datagrams the plain way: frames, reassembly of split pieces, no deduplication.
#[derive(Default)]
pub struct StreamDecoder {
	reassembler: Reassembler,
	pub messages: Vec<Message>,
	pub acknowledged: Vec<(Millis, Vec<u32>)>,
	pub data_numbers: Vec<(Millis, u32)>,
}

impl StreamDecoder {
	pub fn push(&mut self, time: Millis, bytes: &[u8]) {
		match Datagram::decode(bytes) {
			Ok(Datagram::Data(data)) => {
				self.data_numbers.push((time, data.number));
				for frame in &data.frames {
					if let Ok(Some(payload)) = self.reassembler.push(frame) {
						self.messages.push(Message {
							time,
							reliability: frame.reliability,
							channel: frame.ordering.map(|o| o.channel),
							payload,
						});
					}
				}
			}
			Ok(Datagram::Ack(ack)) if !ack.is_negative() => {
				self.acknowledged.push((time, ack.numbers().collect()));
			}
			_ => {}
		}
	}

	pub fn game_messages(&self) -> impl Iterator<Item = &Message> {
		self.messages.iter().filter(|m| m.is_game())
	}
}

pub fn decode_rows(rows: &[Row], direction: Direction) -> StreamDecoder {
	let mut decoder = StreamDecoder::default();
	for row in rows.iter().filter(|r| r.direction == direction) {
		decoder.push(row.time, &row.bytes);
	}
	decoder
}

/// Plays the server's recorded datagrams into a session at their recorded times, answers the session's own
/// datagrams with acknowledgements 1 ms later (the recording holds the acknowledgements of the stock client's
/// datagrams, not of ours), and records everything the session sends and says.
pub struct Replay {
	pub session: ClientSession,
	pub now: Millis,
	pub sent: StreamDecoder,
	pub sent_datagrams: Vec<(Millis, Vec<u8>)>,
	pub events: Vec<(Millis, SessionEvent)>,
	pending_acks: Vec<(Millis, u32)>,
}

impl Replay {
	pub fn new(config: SessionConfig) -> Self {
		Self {
			session: ClientSession::new(config, 0),
			now: 0,
			sent: StreamDecoder::default(),
			sent_datagrams: Vec::new(),
			events: Vec::new(),
			pending_acks: Vec::new(),
		}
	}

	/// Feeds every server datagram of the rows in order.
	pub fn play(&mut self, rows: &[Row]) {
		self.collect();
		for row in rows
			.iter()
			.filter(|r| r.direction == Direction::ServerToClient)
		{
			self.advance_to(row.time);
			self.session.handle_datagram(row.time, &row.bytes);
			self.collect();
		}
	}

	/// Runs the timers and the acknowledgements due up to `time`.
	pub fn advance_to(&mut self, time: Millis) {
		loop {
			let ack_due = self.pending_acks.iter().map(|a| a.0).min();
			let wake = [self.session.next_wake(), ack_due]
				.into_iter()
				.flatten()
				.min();
			let Some(wake) = wake.filter(|&w| w <= time) else {
				break;
			};
			self.now = wake.max(self.now);
			self.deliver_due_acks();
			self.session.update(self.now);
			self.collect();
		}
		self.now = time.max(self.now);
		self.deliver_due_acks();
		self.session.update(self.now);
		self.collect();
	}

	fn deliver_due_acks(&mut self) {
		let (due, later): (Vec<_>, Vec<_>) =
			self.pending_acks.drain(..).partition(|a| a.0 <= self.now);
		self.pending_acks = later;
		if due.is_empty() {
			return;
		}
		let records = due.iter().map(|a| AckRecord::Single(a.1)).collect();
		let ack = Datagram::Ack(AckDatagram::acknowledgement(records))
			.encode()
			.unwrap();
		self.session.handle_datagram(self.now, &ack);
	}

	fn collect(&mut self) {
		while let Some(datagram) = self.session.pop_datagram() {
			self.sent.push(self.now, &datagram);
			if let Ok(Datagram::Data(data)) = Datagram::decode(&datagram) {
				self.pending_acks.push((self.now + 1, data.number));
			}
			self.sent_datagrams.push((self.now, datagram));
		}
		while let Some(event) = self.session.pop_event() {
			self.events.push((self.now, event));
		}
	}
}

/// Packets by type id in a list of messages.
pub fn count_by_type<'a>(messages: impl Iterator<Item = &'a Message>) -> BTreeMap<u16, u64> {
	let mut counts = BTreeMap::new();
	for message in messages {
		*counts.entry(message.type_id()).or_insert(0) += 1;
	}
	counts
}

/// The config a recording implies: the login, the character and the addresses are read from what the recorded client
/// sent, so a faithful session reproduces its bytes.
pub fn config_from(rows: &[Row], with_checksums: bool) -> SessionConfig {
	let sent = decode_rows(rows, Direction::ClientToServer);
	let body_of = |type_id| {
		sent.game_messages()
			.find(|m| m.type_id() == type_id)
			.map(|m| m.body().to_vec())
	};
	let Packet::Decoded {
		message: Decoded::Login(login),
		..
	} = Packet::decode(Direction::ClientToServer, 1, &body_of(1).unwrap())
	else {
		panic!("the recording has no login");
	};
	let (server, guid) = request_2_fields(rows);
	let mut config = SessionConfig::new(server, guid, &login.username, &login.password_hash);
	config.client_version = login.client_version;
	if let Some(request) = body_of(5) {
		config.character = parse_request(&request).expect("the create request parses");
	}
	if with_checksums {
		config.checksums = Some(recorded_digests(&body_of(0).unwrap()));
	}
	config
}

pub fn request_2_fields(rows: &[Row]) -> (SocketAddrV4, u64) {
	for row in rows
		.iter()
		.filter(|r| r.direction == Direction::ClientToServer)
	{
		if let Ok(Datagram::Offline(message)) = Datagram::decode(&row.bytes)
			&& let Ok(OfflineFields::OpenRequest2 {
				server_address,
				client_guid,
				..
			}) = message.fields()
		{
			return (
				SocketAddrV4::new(server_address.ip, server_address.port),
				client_guid,
			);
		}
	}
	panic!("the recording has no open request 2");
}

pub fn recorded_digests(body: &[u8]) -> ChecksumDigests {
	let Packet::Decoded {
		message:
			Decoded::ChecksumReport(ChecksumReport::Totals {
				lua,
				script,
				animation,
			}),
		..
	} = Packet::decode(Direction::ClientToServer, 0, body)
	else {
		panic!("not a totals report");
	};
	ChecksumDigests {
		lua,
		script,
		animation,
	}
}
