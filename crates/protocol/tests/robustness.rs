//! Truncated and garbage input never panics, and nothing a decoder accepts is lost on re-encode.

mod common;

use common::{concat, hex, string_field};
use pz_protocol::raknet::{AckDatagram, ConnectionMessage, Datagram, Reassembler};
use pz_protocol::{DecodeStatus, Direction, Packet, split_envelope};

/// A small deterministic generator (xorshift), so a failure can be reproduced from the seed.
struct Noise(u64);

impl Noise {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// Bytes that are mostly zero or small, so that counts and tags are often valid.
    fn bytes(&mut self, length: usize) -> Vec<u8> {
        (0..length)
            .map(|_| match self.next() % 8 {
                0..=3 => 0,
                4 | 5 => (self.next() % 4) as u8,
                6 => (self.next() % 64) as u8,
                _ => self.next() as u8,
            })
            .collect()
    }
}

const BOTH_WAYS: [Direction; 2] = [Direction::ClientToServer, Direction::ServerToClient];

// The spec's rule for packets: decoding keeps every byte, whatever the input.
#[test]
fn garbage_bodies_decode_or_stay_raw_and_re_encode_exactly() {
    let mut noise = Noise(0x9e3779b97f4a7c15);
    let mut decoded = 0;
    for round in 0..40_000u32 {
        let length = (noise.next() % 80) as usize;
        let body = noise.bytes(length);
        let type_id = (round % 310) as u16;
        for direction in BOTH_WAYS {
            let packet = Packet::decode(direction, type_id, &body);
            assert_eq!(
                packet.encode_body().unwrap(),
                body,
                "{direction:?} {type_id} {body:?}"
            );
            decoded += usize::from(matches!(
                packet.status(),
                DecodeStatus::Full | DecodeStatus::Partial
            ));
        }
    }
    assert!(
        decoded > 2_000,
        "the generator should reach the decoders ({decoded})"
    );
}

fn sample_bodies() -> Vec<(Direction, u16, Vec<u8>)> {
    let table = concat(&[
        &hex("00000001 00"),
        &string_field("k"),
        &hex("01 3ff0000000000000"),
    ]);
    vec![
        (
            Direction::ClientToServer,
            1,
            concat(&[
                &string_field("a"),
                &string_field("b"),
                &string_field("c"),
                &hex("00000001"),
            ]),
        ),
        (
            Direction::ServerToClient,
            117,
            concat(&[&hex("00000001"), &table]),
        ),
        (
            Direction::ServerToClient,
            144,
            concat(&[
                &hex("03"),
                &string_field("farming"),
                &hex("00000001 00000002 00"),
                &table,
            ]),
        ),
        (
            Direction::ClientToServer,
            87,
            concat(&[
                &hex("3f800000 3f800000 00000000 0000 01"),
                &string_field("S"),
                &hex("00 00000000 00000000 00000002"),
            ]),
        ),
        (
            Direction::ServerToClient,
            40,
            hex("00000003 00000002 00000001 000007d1 000003e8 00000003 010203"),
        ),
        (
            Direction::ServerToClient,
            222,
            concat(&[
                &hex("0000"),
                &string_field("user"),
                &string_field("d"),
                &hex("3f800000 3f800000 3f800000 3f800000 000007d0 01 01 01 01 00"),
            ]),
        ),
    ]
}

// Every cut of a valid body is an error or a shorter valid packet, never a panic or a lost byte.
#[test]
fn every_prefix_of_a_valid_body_is_safe() {
    for (direction, type_id, body) in sample_bodies() {
        assert_eq!(
            Packet::decode(direction, type_id, &body).status(),
            DecodeStatus::Full,
            "sample {type_id}"
        );
        for cut in 0..body.len() {
            let packet = Packet::decode(direction, type_id, &body[..cut]);
            assert_eq!(
                packet.encode_body().unwrap(),
                &body[..cut],
                "type {type_id} cut {cut}"
            );
        }
    }
}

// A flipped byte anywhere in a valid body is also safe.
#[test]
fn every_single_byte_change_of_a_valid_body_is_safe() {
    for (direction, type_id, body) in sample_bodies() {
        for position in 0..body.len() {
            for value in [0x00, 0x01, 0x7f, 0x80, 0xff] {
                let mut changed = body.clone();
                changed[position] = value;
                let packet = Packet::decode(direction, type_id, &changed);
                assert_eq!(
                    packet.encode_body().unwrap(),
                    changed,
                    "type {type_id} byte {position}"
                );
            }
        }
    }
}

// Transport: decode, and when it decodes, encode to the same bytes.
#[test]
fn garbage_datagrams_error_or_round_trip() {
    let mut noise = Noise(42);
    let mut decoded = 0;
    for round in 0..60_000u32 {
        let length = (noise.next() % 60) as usize + 1;
        let mut bytes = noise.bytes(length);
        bytes[0] = match round % 6 {
            0 => 0x84,
            1 => 0xc0,
            2 => 0xa0,
            3 => (noise.next() % 0x20) as u8,
            4 => 0x05 + (round % 4) as u8,
            _ => noise.next() as u8,
        };
        if let Ok(datagram) = Datagram::decode(&bytes) {
            assert_eq!(datagram.encode().unwrap(), bytes, "{bytes:?}");
            decoded += 1;
        }
        if let Ok(message) = ConnectionMessage::decode(&bytes) {
            assert_eq!(message.encode().unwrap(), bytes);
        }
        let _ = split_envelope(&bytes);
    }
    assert!(
        decoded > 1_000,
        "the generator should reach the decoders ({decoded})"
    );
}

#[test]
fn every_prefix_of_a_valid_datagram_is_safe() {
    let valid = hex("84 010000 60 0018 030201 070000 0a 010203  00 0008 aa");
    assert!(Datagram::decode(&valid).is_ok());
    for cut in 0..valid.len() {
        if let Ok(datagram) = Datagram::decode(&valid[..cut]) {
            assert_eq!(datagram.encode().unwrap(), &valid[..cut]);
        }
    }
    let ack = hex("c0 0002 01 050000 00 0a0000 140000");
    for cut in 0..ack.len() {
        assert!(AckDatagram::read(&mut pz_protocol::Reader::new(&ack[..cut])).is_err());
    }
}

// A reassembler fed random split frames never panics and never grows without bound on one message id.
#[test]
fn reassembler_survives_hostile_pieces() {
    use pz_protocol::{Frame, SplitInfo};
    let mut noise = Noise(7);
    let mut reassembler = Reassembler::new();
    for _ in 0..5_000 {
        let split = SplitInfo {
            count: (noise.next() % 6) as u32,
            id: (noise.next() % 4) as u16,
            index: (noise.next() % 8) as u32,
        };
        let frame = Frame::reliable(0, noise.bytes(4)).with_split(split);
        let _ = reassembler.push(&frame);
    }
    assert!(reassembler.pending_messages() <= 4);
}
