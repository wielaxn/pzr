//! A tiny made-up world for the server tests that must run without the recorded captures: a few bytes for every
//! item the replay stub serves, shaped just enough for the client session to accept them.
#![allow(dead_code)]

use pz_net::ReplayContent;
use pz_net::server::ContentPacket;

pub const SPAWN: (f32, f32, f32) = (100.5, 200.5, 0.0);
pub const CHUNK_X: i32 = 12;
pub const CHUNK_Y: i32 = 25;

/// The chunk stream of the synthetic world: 2,500 bytes, so it travels in three pieces.
pub fn chunk_stream() -> Vec<u8> {
	(0..2500).map(|i| (i % 251) as u8).collect()
}

/// The radio data of the synthetic world: one category with one channel, then the silence flag (20 bytes).
pub fn radio_data() -> Vec<u8> {
	let mut body = 1i32.to_be_bytes().to_vec();
	body.extend_from_slice(&[0, 2, b'H', b'i']);
	body.extend_from_slice(&1i32.to_be_bytes());
	body.extend_from_slice(&1000i32.to_be_bytes());
	body.extend_from_slice(&[0, 1, b'a', 1]);
	body
}

/// The fishing data of the synthetic world: two seeds and no points (16 bytes).
pub fn fishing_data() -> Vec<u8> {
	let mut body = vec![8; 8];
	body.extend_from_slice(&[0; 8]);
	body
}

/// An iso region update with no chunk blocks: the time, a zero length and a zero count (16 bytes).
fn region_update(time_byte: u8) -> Vec<u8> {
	let mut body = vec![time_byte; 8];
	body.extend_from_slice(&[0; 8]);
	body
}

pub fn content() -> ReplayContent {
	let data_sets = [
		(0, vec![7; 3000]),
		(1, vec![1; 1500]),
		(2, vec![]),
		(3, vec![3; 100]),
		(4, vec![4; 5]),
		(5, vec![5; 2000]),
	];
	let mut content = ReplayContent {
		regions: vec![region_body(1), region_body(2)],
		data_sets: data_sets.into_iter().collect(),
		radio_data: Some(radio_data()),
		fishing_data: Some(fishing_data()),
		region_updates: vec![region_update(0xAA), region_update(0xBB)],
		new_player: Some(created_player()),
		entry: vec![
			packet(39, vec![0; 19]),
			packet(7, vec![0xFF, 0xFF, 0, 0, 0, 1, 2, 3]),
			packet(110, vec![0; 16]),
		],
		..ReplayContent::default()
	};
	content.periodic.insert(169, vec![0; 70]);
	content.chunks.insert((CHUNK_X, CHUNK_Y), chunk_stream());
	content.chunks.insert((1, 1), vec![0x11; 40]);
	content.chunk_states.insert((12, 25), vec![vec![0, 12, 0, 25, 0xff, 0xff]]);
	content.choose_stand_in();
	content
}

fn packet(
	type_id: u16,
	body: Vec<u8>,
) -> ContentPacket {
	ContentPacket {
		type_id,
		body,
	}
}

/// A region table body: index i32 and an empty table (count 0).
fn region_body(index: i32) -> Vec<u8> {
	let mut body = index.to_be_bytes().to_vec();
	body.extend_from_slice(&0i32.to_be_bytes());
	body
}

/// The create-player answer: slot, ten filler bytes, then the position (spec L10 and the client's reader).
fn created_player() -> Vec<u8> {
	let mut body = vec![0];
	body.extend_from_slice(&[0; 10]);
	for value in [SPAWN.0, SPAWN.1, SPAWN.2] {
		body.extend_from_slice(&value.to_be_bytes());
	}
	body.extend_from_slice(&[0; 20]);
	body
}
