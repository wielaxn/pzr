//! Envelope and packet bodies on invented bytes, one test per rule family (specs `game-packet-envelope.md`,
//! `login-handshake.md`, `packets-first-set.md`).

mod common;

use common::{concat, hex, round_trip, string_field};
use pz_protocol::game::{Direction, Message, Packet, build_envelope, packet_info, split_envelope};
use pz_protocol::messages::character::PlayerConnected;
use pz_protocol::messages::checksum::{ChecksumReport, ChecksumVerdict};
use pz_protocol::messages::commands::{ChangeDetail, ChangeTarget, GlobalObjectEvent};
use pz_protocol::messages::downloads::DownloadContent;
use pz_protocol::{DecodeStatus, Reliability};

use Direction::{ClientToServer as C2S, ServerToClient as S2C};

fn decoded(packet: &Packet) -> (&Message, &[u8]) {
    match packet {
        Packet::Decoded { message, tail } => (message, tail),
        other => panic!("expected a decoded packet, got {other:?}"),
    }
}

// E1: 0x86, type id u16 BE, body.
#[test]
fn envelope_splits_and_builds() {
    let payload = hex("86 00d0 01 02 03");
    let envelope = split_envelope(&payload).unwrap();
    assert_eq!((envelope.type_id, envelope.body), (208, &[1u8, 2, 3][..]));
    assert_eq!(build_envelope(208, &[1, 2, 3]), payload);
    assert_eq!(split_envelope(&hex("86 0000")).unwrap().body, &[] as &[u8]);
}

#[test]
fn envelope_errors() {
    assert!(split_envelope(&[]).is_err());
    assert!(
        split_envelope(&hex("09 0000")).is_err(),
        "connection message, not a game packet"
    );
    assert!(
        split_envelope(&hex("86 00")).is_err(),
        "cut inside the type id"
    );
}

// E1.2, E3: 303 ids; ids from 303 up do not exist.
#[test]
fn packet_table_covers_ids_0_to_302() {
    assert_eq!(packet_info(0).unwrap().label, "checksum");
    assert_eq!(packet_info(302).unwrap().id, 302);
    assert!(packet_info(303).is_none());
    let player_update = packet_info(13).unwrap();
    assert_eq!(
        (player_update.reliability, player_update.channel),
        (Reliability::ReliableOrdered, 5)
    );
}

// L2: login.
#[test]
fn login_packet() {
    let body = concat(&[
        &string_field("ann"),
        &string_field("hash"),
        &string_field("42.22.0"),
        &hex("00000001"),
    ]);
    let packet = round_trip(C2S, 1, &body);
    let Message::Login(login) = decoded(&packet).0 else {
        panic!()
    };
    assert_eq!(
        (
            login.username.as_str(),
            login.client_version.as_str(),
            login.auth_type
        ),
        ("ann", "42.22.0", 1)
    );
    assert_eq!(packet.status(), DecodeStatus::Full);
}

// L12: refusal reason.
#[test]
fn access_denied_reason() {
    let packet = round_trip(
        S2C,
        102,
        &string_field("ClientVersionMismatch##41.78.16##42.22.0"),
    );
    let Message::AccessDenied(denied) = decoded(&packet).0 else {
        panic!()
    };
    assert!(denied.reason.starts_with("ClientVersionMismatch##"));
}

// L5: checksum kinds in both directions.
#[test]
fn checksum_messages() {
    let totals = concat(&[
        &hex("0001"),
        &string_field("aa"),
        &string_field("bb"),
        &string_field("cc"),
    ]);
    let packet = round_trip(C2S, 0, &totals);
    assert!(matches!(
        decoded(&packet).0,
        Message::ChecksumReport(ChecksumReport::Totals { .. })
    ));
    let packet = round_trip(S2C, 0, &hex("0001 01 00 02"));
    let Message::ChecksumVerdict(ChecksumVerdict::Totals {
        lua_ok,
        animation_ok,
        ..
    }) = decoded(&packet).0
    else {
        panic!()
    };
    assert_eq!((lua_ok.0, animation_ok.0), (1, 2), "the raw byte is kept");
    let groups = hex("0002 0005 0006 0002 abcd 0001 ef");
    let packet = round_trip(C2S, 0, &groups);
    let Message::ChecksumReport(ChecksumReport::GroupDigests { digests, .. }) = decoded(&packet).0
    else {
        panic!()
    };
    assert_eq!(digests.len(), 2);
    round_trip(C2S, 0, &hex("0002 0006 0005"));
    assert_eq!(
        Packet::decode(C2S, 0, &hex("0009")).status(),
        DecodeStatus::Failed
    );
}

// L9: queue reply kind 1 has no more bytes; kind 2 has the whole status.
#[test]
fn login_queue_reply_kinds() {
    let packet = round_trip(S2C, 2, &hex("01"));
    assert_eq!(packet.status(), DecodeStatus::Full);
    let mut status = hex("02 03 0020 0001 00000000");
    status.extend(vec![0u8; 7 * 4]);
    status.extend(hex("0a 0b 0c 0d 07e9"));
    status.extend(vec![0u8; 6 * 4]);
    status.extend(hex("01 02"));
    let packet = round_trip(S2C, 2, &status);
    assert_eq!(packet.status(), DecodeStatus::Full);
    assert_eq!(
        Packet::decode(S2C, 2, &status[..20]).status(),
        DecodeStatus::Failed
    );
}

// L8: saved character reply.
#[test]
fn load_profile_reply_with_and_without_a_character() {
    let none = round_trip(S2C, 4, &hex("00 07"));
    assert_eq!(none.status(), DecodeStatus::Full);
    let mut saved = hex("01 00 3f800000 40000000 00000000 0000002b 00");
    saved.extend(string_field("ann"));
    saved.extend(hex("00000003 010203"));
    assert_eq!(round_trip(S2C, 4, &saved).status(), DecodeStatus::Full);
    assert_eq!(
        Packet::decode(S2C, 4, &hex("02 00")).status(),
        DecodeStatus::Failed,
        "selector must be 0 or 1"
    );
}

// L10: character creation decodes the head; the saved structures after it are the tail.
#[test]
fn create_player_keeps_the_saved_structures_as_tail() {
    let body = concat(&[&hex("00"), &string_field("Muldraugh, KY"), &hex("aabbccdd")]);
    let packet = round_trip(C2S, 5, &body);
    assert_eq!(decoded(&packet).1, &hex("aabbccdd")[..]);
    assert_eq!(packet.status(), DecodeStatus::Partial);
}

// L11: connected player, own form and other form.
#[test]
fn connected_player_forms() {
    let own = round_trip(S2C, 7, &hex("ffff 00 0005 cafe"));
    assert_eq!(
        *decoded(&own).0,
        Message::PlayerConnected(PlayerConnected::Own {
            slot: 0,
            online_id: 5
        })
    );
    let other = round_trip(S2C, 7, &hex("0009"));
    assert_eq!(
        *decoded(&other).0,
        Message::PlayerConnected(PlayerConnected::Other { online_id: 9 })
    );
}

// L4: downloads in parts, whole, and the two-byte echo.
#[test]
fn download_messages() {
    let part = hex("03 00 00000010 00000008 00000002 aabb");
    let packet = round_trip(S2C, 43, &part);
    let Message::DataDownload(download) = decoded(&packet).0 else {
        panic!()
    };
    assert_eq!(
        download.content,
        DownloadContent::Part {
            total: 16,
            offset: 8,
            data: vec![0xaa, 0xbb]
        }
    );
    let whole = round_trip(S2C, 43, &hex("02 04 0102"));
    assert_eq!(whole.status(), DecodeStatus::Full);
    let echo = round_trip(C2S, 43, &hex("03 00"));
    assert!(matches!(decoded(&echo).0, Message::DataRequest(_)));
    assert_eq!(
        Packet::decode(S2C, 43, &hex("03 00 00000010 00000008 00000009 aa")).status(),
        DecodeStatus::Failed
    );
}

// P1.1: player update, 34 + 5 x variables bytes; kind 2 adds a path target.
#[test]
fn player_update_lengths() {
    let mut body = hex("0000 01");
    body.extend(hex("41200000 41200000 00000000")); // position
    body.extend(hex("3f490fdb 00000000 400b851f")); // direction, move direction, speed
    body.extend(hex("00 4100 02 00 3c23d70a 02 3f4ccccd 00 ffff"));
    assert_eq!(body.len(), 34 + 5 * 2);
    for id in [13u16, 14] {
        assert_eq!(round_trip(C2S, id, &body).status(), DecodeStatus::Full);
    }
    let mut path = hex("0000 02");
    path.extend(vec![0u8; 12 + 12 + 1]);
    path.extend(hex("3f800000 40000000 0000 00 00 ffff"));
    assert_eq!(path.len(), 34 + 8);
    assert_eq!(round_trip(C2S, 13, &path).status(), DecodeStatus::Full);
}

// P1.2: character state with a parameter table and an event map.
#[test]
fn character_state() {
    let mut body = hex("3f800000 3f800000 00000000 0000 01");
    body.extend(string_field("zombie.ai.states.IdleState"));
    body.extend(hex("00 00000001 01"));
    body.extend(string_field("run"));
    body.extend(hex("05 00"));
    body.extend(hex("00000000 00000002"));
    for id in [C2S, S2C] {
        assert_eq!(round_trip(id, 87, &body).status(), DecodeStatus::Full);
    }
}

// P1.3 to P1.6.
#[test]
fn small_player_requests() {
    assert_eq!(
        round_trip(C2S, 209, &hex("00 00000000 00000005 00000005")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(C2S, 210, &hex("00 00000001 00000064")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(C2S, 51, &hex("0002 4b50 4b51")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(C2S, 61, &hex("00000000 00000002 2873 2874")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(S2C, 55, &hex("4b53 0000")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        Packet::decode(C2S, 51, &hex("ffff")).status(),
        DecodeStatus::Failed,
        "negative count"
    );
}

// Bodyless client requests: any bytes are kept as the tail.
#[test]
fn bodyless_requests() {
    for id in [2u16, 187, 194, 208, 218, 294] {
        assert_eq!(
            round_trip(C2S, id, &[]).status(),
            DecodeStatus::Full,
            "id {id}"
        );
    }
    assert_eq!(
        round_trip(C2S, 2, &hex("01")).status(),
        DecodeStatus::Partial
    );
}

// P2: server state packets.
#[test]
fn server_state_packets() {
    let mut health = hex("0000");
    health.extend(std::iter::repeat_n(hex("42c80000"), 17).flatten());
    assert_eq!(round_trip(S2C, 169, &health).status(), DecodeStatus::Full);
    assert_eq!(
        Packet::decode(S2C, 169, &health[..40]).status(),
        DecodeStatus::Failed
    );
    assert_eq!(
        round_trip(S2C, 170, &concat(&[&hex("0000"), &[0u8; 20]])).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(S2C, 171, &concat(&[&hex("0000"), &[0u8; 36]])).status(),
        DecodeStatus::Full
    );
    let damage = concat(&[&hex("0000 0000000c 00000000"), &[7u8; 30]]);
    assert_eq!(
        round_trip(S2C, 167, &damage).status(),
        DecodeStatus::Partial
    );
    assert_eq!(
        round_trip(S2C, 168, &hex("0000 aabb")).status(),
        DecodeStatus::Partial
    );
    assert_eq!(
        round_trip(S2C, 106, &hex("00 4118bd0b 00000003")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(S2C, 100, &concat(&[&[1u8; 8], &[0u8; 8]])).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(S2C, 192, &[0u8; 12]).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(S2C, 75, &hex("00000001 0001 0002")).status(),
        DecodeStatus::Full
    );
}

// P2.8: loaded map cells, one flag per remaining byte.
#[test]
fn server_map_cells_flags_run_to_the_end() {
    let body = hex("00 00002a30 00002634 0d 00 01 01 00 00 00 00 00 01");
    let packet = round_trip(S2C, 39, &body);
    let Message::ServerMapCells(cells) = decoded(&packet).0 else {
        panic!()
    };
    assert_eq!((cells.grid_width, cells.loaded.len()), (13, 9));
}

// P2.9, P2.10.
#[test]
fn scoreboard_and_extra_info() {
    let board = concat(&[
        &hex("00000001"),
        &string_field("u"),
        &string_field("n"),
        &hex("0005"),
    ]);
    assert_eq!(round_trip(S2C, 187, &board).status(), DecodeStatus::Full);
    let mut role = string_field("user");
    role.extend(string_field("d"));
    role.extend(hex("3f800000 3f800000 3f800000 3f800000 000007d0 00 00"));
    let body = concat(&[&hex("0000"), &role, &[1u8, 0, 0, 0]]);
    let packet = round_trip(S2C, 222, &body);
    let Message::ExtraInfo(info) = decoded(&packet).0 else {
        panic!()
    };
    assert_eq!(info.flags.len(), 4);
}

// P3: chunk packets.
#[test]
fn chunk_packets() {
    let list = hex("00000001 00000000 00000543 000004c4 0000000000000000");
    assert_eq!(round_trip(C2S, 41, &list).status(), DecodeStatus::Full);
    let piece = hex("00000003 00000002 00000001 000007d1 000003e8 00000003 010203");
    assert_eq!(round_trip(S2C, 40, &piece).status(), DecodeStatus::Full);
    assert_eq!(
        round_trip(C2S, 216, &hex("00000004 0543 04c4 0544 04c4")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(C2S, 216, &hex("00000005 0543 04c4 0544 04c4 ff")).status(),
        DecodeStatus::Partial
    );
    assert_eq!(
        round_trip(C2S, 216, &hex("fffffffe")).status(),
        DecodeStatus::Full
    );
}

// P4: Lua commands and global objects.
#[test]
fn lua_commands() {
    let args = hex("00000001 00");
    let mut with_args = args.clone();
    with_args.extend(string_field("x"));
    with_args.extend(hex("01 4024000000000000"));
    let client = concat(&[
        &hex("ff"),
        &string_field("farming"),
        &string_field("destroy"),
        &hex("01"),
        &with_args,
    ]);
    assert_eq!(round_trip(C2S, 198, &client).status(), DecodeStatus::Full);
    let server = concat(&[
        &string_field("ISLogSystem"),
        &string_field("writeLog"),
        &hex("00"),
    ]);
    assert_eq!(round_trip(S2C, 198, &server).status(), DecodeStatus::Full);
    let global_client = concat(&[
        &hex("00 02"),
        &string_field("farming"),
        &string_field("destroy"),
        &hex("00"),
    ]);
    assert_eq!(
        round_trip(C2S, 144, &global_client).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        Packet::decode(C2S, 144, &hex("00 05")).status(),
        DecodeStatus::Failed
    );
}

#[test]
fn global_object_events() {
    let place = hex("00002a30 00002634 00");
    let table = hex("00000000");
    let added = concat(&[&hex("03"), &string_field("farming"), &place, &table]);
    let packet = round_trip(S2C, 144, &added);
    assert!(matches!(
        decoded(&packet).0,
        Message::GlobalObjectEvent(GlobalObjectEvent::Added(_))
    ));
    let removed = concat(&[&hex("04"), &string_field("trap"), &place]);
    assert!(matches!(
        decoded(&round_trip(S2C, 144, &removed)).0,
        Message::GlobalObjectEvent(GlobalObjectEvent::Removed { .. })
    ));
    assert_eq!(
        round_trip(
            S2C,
            144,
            &concat(&[&hex("05"), &string_field("a"), &place, &table])
        )
        .status(),
        DecodeStatus::Full
    );
    assert_eq!(
        round_trip(
            S2C,
            144,
            &concat(&[
                &hex("01"),
                &string_field("a"),
                &string_field("b"),
                &hex("00")
            ])
        )
        .status(),
        DecodeStatus::Full
    );
}

// P4.4: object mod data.
#[test]
fn object_mod_data() {
    let table = concat(&[
        &hex("00000001 00"),
        &string_field("state"),
        &hex("00"),
        &string_field("seeded"),
    ]);
    let body = concat(&[&hex("01 0002 00002a30 00002634 00 01"), &table]);
    assert_eq!(round_trip(S2C, 199, &body).status(), DecodeStatus::Full);
    assert_eq!(
        round_trip(S2C, 199, &hex("02 0004 00")).status(),
        DecodeStatus::Full
    );
}

// P4.5: object change; only name (5) and sprite (9) are decoded.
#[test]
fn object_change_kinds() {
    let tile = hex("41200000 41200000 00000000 00000001");
    let name = concat(&[&hex("00"), &tile, &hex("05"), &string_field("Crate")]);
    let packet = round_trip(S2C, 200, &name);
    let Message::ObjectChange(change) = decoded(&packet).0 else {
        panic!()
    };
    assert!(matches!(change.target, ChangeTarget::FloorObject(_)));
    assert_eq!(change.detail, ChangeDetail::Name("Crate".into()));
    let sprite = concat(&[
        &hex("00"),
        &tile,
        &hex("09 0000002a"),
        &string_field("floors_01_3"),
    ]);
    assert_eq!(round_trip(S2C, 200, &sprite).status(), DecodeStatus::Full);
    let other = concat(&[&hex("00"), &tile, &hex("0a 01 02 03")]);
    assert_eq!(round_trip(S2C, 200, &other).status(), DecodeStatus::Partial);
    assert_eq!(
        round_trip(S2C, 200, &hex("01 0003 05 0000")).status(),
        DecodeStatus::Full
    );
    assert_eq!(
        Packet::decode(S2C, 200, &hex("09 0000 05")).status(),
        DecodeStatus::Failed
    );
}

// P4.6 to P4.10.
#[test]
fn world_object_packets() {
    assert_eq!(
        round_trip(S2C, 197, &hex("00002a30 00002634 00000000 02 01 00 aabb")).status(),
        DecodeStatus::Partial
    );
    assert_eq!(round_trip(S2C, 94, &[0u8; 28]).status(), DecodeStatus::Full);
    assert_eq!(
        round_trip(S2C, 132, &hex("00002a30 00002634 00 0003")).status(),
        DecodeStatus::Full
    );
    let overlay = concat(&[
        &hex("01 0001 00002a30 00002634 00"),
        &string_field("books_01_58"),
        &[0xbf; 16],
    ]);
    assert_eq!(round_trip(S2C, 211, &overlay).status(), DecodeStatus::Full);
    let overlay_no_object = concat(&[&hex("00"), &string_field("s"), &[0xbf; 16]]);
    assert_eq!(
        round_trip(S2C, 211, &overlay_no_object).status(),
        DecodeStatus::Full
    );
    let entity = concat(&[
        &hex("000000fedcba9876 ffff ffff 03e9"),
        &string_field("Water"),
    ]);
    for id in [C2S, S2C] {
        assert_eq!(round_trip(id, 301, &entity).status(), DecodeStatus::Partial);
    }
    assert_eq!(
        round_trip(S2C, 191, &hex("00 3f800000")).status(),
        DecodeStatus::Partial
    );
}

// Ids with no codec, and ids above 302, keep their bytes.
#[test]
fn undecoded_types_keep_their_bytes() {
    for (direction, id) in [(S2C, 62u16), (C2S, 134), (S2C, 303), (C2S, 65535)] {
        let packet = round_trip(direction, id, &hex("0102 03"));
        assert_eq!(packet.status(), DecodeStatus::NoCodec);
    }
}
