//! Transport layer rules on invented bytes (spec `raknet-transport.md`).

mod common;

use common::hex;
use pz_protocol::raknet::address::Address;
use pz_protocol::raknet::frame::{SPLIT_PIECE_BYTES, split_pieces};
use pz_protocol::raknet::offline::{OFFLINE_MAGIC, PROTOCOL_VERSION, STANDARD_MTU};
use pz_protocol::{
    AckDatagram, AckRecord, ConnectionMessage, DataDatagram, Datagram, Frame, OfflineFields,
    OfflineMessage, OrderingInfo, Reassembler, Reliability, SplitInfo,
};

fn round_trip(bytes: &[u8]) -> Datagram {
    let datagram = Datagram::decode(bytes).expect("decodes");
    assert_eq!(datagram.encode().unwrap(), bytes);
    datagram
}

// T5, T6.3: header 0x84, number LE24, an unreliable frame (3-byte header) and a reliable one (6-byte header).
#[test]
fn data_datagram_with_unreliable_and_reliable_frames() {
    let bytes = hex("84 010000 00 0010 aa bb  40 0008 050000 cc");
    let Datagram::Data(data) = round_trip(&bytes) else {
        panic!("expected a data datagram");
    };
    assert_eq!((data.header, data.number), (0x84, 1));
    assert_eq!(data.frames[0], Frame::unreliable(vec![0xaa, 0xbb]));
    assert_eq!(data.frames[1], Frame::reliable(5, vec![0xcc]));
}

// T6.5, T6.6: reliable ordered frame carries reliable index, ordering index and channel (10-byte header).
#[test]
fn reliable_ordered_frame_header_is_ten_bytes() {
    let ordering = OrderingInfo {
        index: 7,
        channel: 10,
    };
    let frame = Frame::reliable_ordered(0x010203, ordering, vec![1, 2, 3]);
    let bytes = Datagram::Data(DataDatagram::new(0, vec![frame]))
        .encode()
        .unwrap();
    assert_eq!(bytes.len(), 4 + 10 + 3);
    assert_eq!(&bytes[4..14], &hex("60 0018 030201 070000 0a")[..]);
    round_trip(&bytes);
}

// T6.7 to T6.9: a split frame adds count u32 BE, id u16 BE, index u32 BE (10 more bytes).
#[test]
fn split_fields_follow_the_indices() {
    let split = SplitInfo {
        count: 3,
        id: 9,
        index: 1,
    };
    let frame = Frame::reliable(2, vec![0xee]).with_split(split);
    let bytes = Datagram::Data(DataDatagram::new(0, vec![frame.clone()]))
        .encode()
        .unwrap();
    assert_eq!(
        &bytes[4..],
        &hex("50 0008 020000 00000003 0009 00000001 ee")[..]
    );
    let Datagram::Data(data) = round_trip(&bytes) else {
        panic!()
    };
    assert_eq!(data.frames[0], frame);
}

// T6.1: the four low flag bits are kept even though the stock peers send zero.
#[test]
fn reserved_flag_bits_survive() {
    round_trip(&hex("84 000000 0f 0008 aa"));
}

// T7: which reliability types carry which indices.
#[test]
fn reliability_types_carry_the_documented_indices() {
    let wanted = [
        (Reliability::Unreliable, false, false, false),
        (Reliability::UnreliableSequenced, false, true, true),
        (Reliability::Reliable, true, false, false),
        (Reliability::ReliableOrdered, true, false, true),
        (Reliability::ReliableSequenced, true, true, true),
        (Reliability::UnreliableWithReceipt, false, false, false),
        (Reliability::ReliableWithReceipt, true, false, false),
        (Reliability::ReliableOrderedWithReceipt, true, false, true),
    ];
    for (reliability, reliable, sequence, ordering) in wanted {
        assert_eq!(
            reliability.has_reliable_index(),
            reliable,
            "{reliability:?}"
        );
        assert_eq!(
            reliability.has_sequence_index(),
            sequence,
            "{reliability:?}"
        );
        assert_eq!(reliability.has_ordering(), ordering, "{reliability:?}");
    }
}

// A frame whose indices do not match its reliability cannot be written.
#[test]
fn frame_with_wrong_indices_is_refused() {
    let mut frame = Frame::reliable(1, vec![1]);
    frame.reliable_index = None;
    assert!(
        Datagram::Data(DataDatagram::new(0, vec![frame]))
            .encode()
            .is_err()
    );
}

// T9.3: single and range records, LE24 numbers, whole datagram consumed.
#[test]
fn ack_records_single_and_range() {
    let bytes = hex("c0 0002 01 050000 00 0a0000 140000");
    let Datagram::Ack(ack) = round_trip(&bytes) else {
        panic!()
    };
    assert_eq!(
        ack.records,
        vec![AckRecord::Single(5), AckRecord::Range(10, 20)]
    );
    assert!(!ack.is_negative());
    assert_eq!(ack.numbers().collect::<Vec<_>>().len(), 1 + 11);
}

#[test]
fn nak_uses_the_other_header_and_the_same_records() {
    let nak = AckDatagram::negative(vec![AckRecord::Single(3)]);
    assert!(nak.is_negative());
    let bytes = Datagram::Ack(nak).encode().unwrap();
    assert_eq!(bytes, hex("a0 0001 01 030000"));
    round_trip(&bytes);
}

#[test]
fn ack_with_trailing_bytes_or_bad_record_flag_is_an_error() {
    assert!(Datagram::decode(&hex("c0 0001 01 050000 ff")).is_err());
    assert!(Datagram::decode(&hex("c0 0001 02 050000")).is_err());
    assert!(Datagram::decode(&hex("c0 0002 01 050000")).is_err());
}

// T3.1: 127.0.0.1 port 16261 is `04 80 ff ff fe 3f 85`.
#[test]
fn address_bytes_are_inverted() {
    let address = Address {
        ip: [127, 0, 0, 1].into(),
        port: 16261,
    };
    let mut w = pz_protocol::Writer::new();
    address.write(&mut w);
    assert_eq!(w.finish().unwrap(), hex("04 80 ff ff fe 3f 85"));
    let back = Address::read(&mut pz_protocol::Reader::new(&hex("04 80 ff ff fe 3f 85"))).unwrap();
    assert_eq!(back, address);
    assert!(Address::read(&mut pz_protocol::Reader::new(&hex("06 80 ff ff fe 3f 85"))).is_err());
}

// T2.1: request 1 of MTU 1,492 is a 1,464-byte datagram; the MTU is recovered from the length.
#[test]
fn open_request_1_is_padded_to_the_mtu() {
    let request = OfflineFields::OpenRequest1 {
        protocol: PROTOCOL_VERSION,
        mtu: STANDARD_MTU,
    };
    let message = request.to_message().unwrap();
    let bytes = Datagram::Offline(message.clone()).encode().unwrap();
    assert_eq!(bytes.len(), 1464);
    assert_eq!(&bytes[..2], &[0x05, 0x00]);
    assert_eq!(&bytes[17..18], &[6]);
    assert!(bytes[18..].iter().all(|&b| b == 0));
    assert_eq!(round_trip(&bytes), Datagram::Offline(message.clone()));
    assert_eq!(message.fields().unwrap(), request);
}

// T1.3 to T1.7: sizes of the other offline messages (28, 34, 35, 26, 33 bytes) and field round trips.
#[test]
fn offline_messages_have_the_documented_sizes() {
    let server = Address {
        ip: [127, 0, 0, 1].into(),
        port: 16261,
    };
    let cases = [
        (
            OfflineFields::OpenReply1 {
                server_guid: 11,
                security: 0,
                mtu: 1492,
            },
            28,
        ),
        (
            OfflineFields::OpenRequest2 {
                server_address: server,
                mtu: 1492,
                client_guid: 12,
            },
            34,
        ),
        (
            OfflineFields::OpenReply2 {
                server_guid: 11,
                client_address: server,
                mtu: 1492,
                security: 0,
            },
            35,
        ),
        (
            OfflineFields::IncompatibleProtocol {
                protocol: 6,
                server_guid: 11,
            },
            26,
        ),
        (
            OfflineFields::Pong {
                time: 99,
                server_guid: 11,
            },
            33,
        ),
        (
            OfflineFields::Ping {
                open_connections_only: true,
                time: 1,
                client_guid: 2,
            },
            33,
        ),
    ];
    for (fields, size) in cases {
        let message = fields.to_message().unwrap();
        let bytes = Datagram::Offline(message.clone()).encode().unwrap();
        assert_eq!(bytes.len(), size, "{fields:?}");
        assert_eq!(round_trip(&bytes), Datagram::Offline(message.clone()));
        assert_eq!(message.fields().unwrap(), fields);
    }
}

#[test]
fn offline_message_without_the_magic_has_no_fields() {
    let mut body = OFFLINE_MAGIC.to_vec();
    body[3] ^= 1;
    body.extend_from_slice(&[6, 0, 0, 0]);
    let message = OfflineMessage { id: 0x05, body };
    assert!(message.fields().is_err());
}

// T4: sizes of the connected handshake messages: request 18, ping 9, pong 17, accepted 96, new incoming 94.
#[test]
fn connection_messages_have_the_documented_sizes() {
    let any = Address {
        ip: [10, 0, 0, 2].into(),
        port: 1,
    };
    let cases = [
        (
            ConnectionMessage::Request {
                guid: 1,
                time: 2,
                security: 0,
            },
            18,
        ),
        (ConnectionMessage::Ping { time: 3 }, 9),
        (
            ConnectionMessage::Pong {
                ping_time: 3,
                pong_time: 4,
            },
            17,
        ),
        (
            ConnectionMessage::Accepted {
                client_address: any,
                system_index: 0,
                internal_addresses: [any; 10],
                request_time: 5,
                server_time: 6,
            },
            96,
        ),
        (
            ConnectionMessage::NewIncomingConnection {
                server_address: any,
                internal_addresses: [any; 10],
                server_time: 6,
                client_time: 7,
            },
            94,
        ),
        (ConnectionMessage::DisconnectNotification, 1),
    ];
    for (message, size) in cases {
        let bytes = message.encode().unwrap();
        assert_eq!(bytes.len(), size, "{message:?}");
        assert_eq!(ConnectionMessage::decode(&bytes).unwrap(), message);
    }
}

#[test]
fn connection_message_with_extra_bytes_or_unknown_id_is_an_error() {
    assert!(ConnectionMessage::decode(&hex("15 00")).is_err());
    assert!(ConnectionMessage::decode(&hex("2b")).is_err());
    assert!(ConnectionMessage::decode(&hex("00 0102")).is_err());
}

// T8.1, T8.3: pieces of 1,432 bytes, reassembled from any order and from several datagrams.
#[test]
fn split_message_reassembles_from_any_order() {
    let message: Vec<u8> = (0..3500u32).map(|n| (n % 251) as u8).collect();
    let pieces: Vec<&[u8]> = split_pieces(&message).collect();
    assert_eq!(
        pieces.iter().map(|p| p.len()).collect::<Vec<_>>(),
        [SPLIT_PIECE_BYTES, SPLIT_PIECE_BYTES, 636]
    );
    let mut frames: Vec<Frame> = pieces
        .iter()
        .enumerate()
        .map(|(index, piece)| {
            let split = SplitInfo {
                count: 3,
                id: 4,
                index: index as u32,
            };
            Frame::reliable(index as u32, piece.to_vec()).with_split(split)
        })
        .collect();
    frames.reverse();
    let mut reassembler = Reassembler::new();
    assert_eq!(reassembler.push(&frames[0]).unwrap(), None);
    assert_eq!(reassembler.pending_messages(), 1);
    assert_eq!(reassembler.push(&frames[1]).unwrap(), None);
    assert_eq!(reassembler.push(&frames[2]).unwrap(), Some(message));
    assert_eq!(reassembler.pending_messages(), 0);
}

#[test]
fn unsplit_frame_passes_straight_through() {
    let mut reassembler = Reassembler::new();
    let frame = Frame::unreliable(vec![1, 2]);
    assert_eq!(reassembler.push(&frame).unwrap(), Some(vec![1, 2]));
}

#[test]
fn impossible_split_fields_are_refused() {
    let mut reassembler = Reassembler::new();
    for (count, index) in [(0, 0), (2, 2), (u32::MAX, 0)] {
        let frame = Frame::reliable(0, vec![1]).with_split(SplitInfo {
            count,
            id: 1,
            index,
        });
        assert!(
            reassembler.push(&frame).is_err(),
            "count {count} index {index}"
        );
    }
    let first = Frame::reliable(0, vec![1]).with_split(SplitInfo {
        count: 3,
        id: 2,
        index: 0,
    });
    let disagreeing = Frame::reliable(1, vec![2]).with_split(SplitInfo {
        count: 4,
        id: 2,
        index: 1,
    });
    reassembler.push(&first).unwrap();
    assert!(reassembler.push(&disagreeing).is_err());
}

// T5.1: a first byte outside every class is an error; an empty datagram too.
#[test]
fn unknown_datagram_classes_are_errors() {
    assert!(Datagram::decode(&[]).is_err());
    assert!(Datagram::decode(&hex("00 00")).is_err());
    assert!(Datagram::decode(&hex("42 00 00 00")).is_err());
}
