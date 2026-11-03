//! Helpers shared by the test files.
#![allow(dead_code)]

use pz_protocol::{Direction, Packet, Reader, Writer};

/// Bytes from a hex string; spaces are ignored.
pub fn hex(text: &str) -> Vec<u8> {
    let digits: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// A string field: i16 length then the bytes.
pub fn string_field(text: &str) -> Vec<u8> {
    let mut bytes = (text.len() as i16).to_be_bytes().to_vec();
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

/// Joins byte pieces.
pub fn concat(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// Decodes a body and asserts it encodes back to the same bytes; returns the packet.
pub fn round_trip(direction: Direction, type_id: u16, body: &[u8]) -> Packet {
    let packet = Packet::decode(direction, type_id, body);
    assert_eq!(
        packet.encode_body().unwrap(),
        body,
        "type {type_id} re-encode"
    );
    packet
}

/// Reads a value with `read`, requires every byte to be used, and writes it back.
pub fn field_round_trip<T>(
    bytes: &[u8],
    read: impl Fn(&mut Reader) -> pz_protocol::Result<T>,
    write: impl Fn(&T, &mut Writer),
) -> T {
    let mut reader = Reader::new(bytes);
    let value = read(&mut reader).expect("decodes");
    reader.finish().expect("all bytes used");
    let mut writer = Writer::new();
    write(&value, &mut writer);
    assert_eq!(writer.finish().unwrap(), bytes);
    value
}
