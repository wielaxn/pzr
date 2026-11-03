//! Shared field formats on invented bytes (spec E2 and E4).

mod common;

use common::{field_round_trip, hex, string_field};
use pz_protocol::fields::{
    Flag, LuaTable, ObjectRef, Role, StateTable, StateValue, StringMap, TableForm, TableValue,
};
use pz_protocol::{ProtocolError, Reader, Writer};

// E2.7: strings are an i16 byte length then UTF-8; length 0 is the empty string; multi-byte characters count bytes.
#[test]
fn strings_are_length_prefixed_utf8() {
    let mut w = Writer::new();
    w.string("");
    w.string("héllo");
    assert_eq!(w.finish().unwrap(), hex("0000 0006 68 c3a9 6c6c6f"));
    let bytes = hex("0000 0006 68c3a96c6c6f");
    let mut r = Reader::new(&bytes);
    assert_eq!(r.string().unwrap(), "");
    assert_eq!(r.string().unwrap(), "héllo");
}

#[test]
fn bad_strings_are_errors() {
    assert!(
        Reader::new(&hex("ffff")).string().is_err(),
        "negative length"
    );
    assert!(
        Reader::new(&hex("0005 6162")).string().is_err(),
        "length past the end"
    );
    assert_eq!(
        Reader::new(&hex("0001 ff")).string(),
        Err(ProtocolError::InvalidUtf8)
    );
    let mut w = Writer::new();
    w.string(&"x".repeat(32768));
    assert!(w.finish().is_err(), "longer than i16 can count");
}

// E2.2 to E2.5: big endian numbers; floats keep their exact bits.
#[test]
fn numbers_are_big_endian_and_floats_keep_their_bits() {
    let bytes = hex("0102 01020304 00000000000000ff c0000000 7fc00001");
    let mut r = Reader::new(&bytes);
    assert_eq!(r.u16().unwrap(), 0x0102);
    assert_eq!(r.i32().unwrap(), 0x01020304);
    assert_eq!(r.i64().unwrap(), 255);
    assert_eq!(r.f32().unwrap(), -2.0);
    let odd_nan = r.f32().unwrap();
    assert_eq!(odd_nan.to_bits(), 0x7fc00001);
    let mut w = Writer::new();
    w.f32(odd_nan);
    assert_eq!(w.finish().unwrap(), hex("7fc00001"));
}

// E2.6: a boolean byte other than 0 or 1 is kept; a byte that selects fields must be 0 or 1.
#[test]
fn flags_keep_the_raw_byte_but_selectors_are_strict() {
    let bytes = hex("02");
    let mut r = Reader::new(&bytes);
    assert_eq!(r.flag().unwrap(), Flag(2));
    assert!(Flag(2).is_set());
    assert!(Reader::new(&hex("02")).strict_flag("test").is_err());
    assert!(Reader::new(&hex("01")).strict_flag("test").unwrap());
}

// E4.1: world-save table; entries keep their order; nested tables.
#[test]
fn world_save_table_round_trips_with_nesting() {
    let mut bytes = hex("00000003");
    bytes.extend(hex("00"));
    bytes.extend(string_field("name"));
    bytes.extend(hex("00"));
    bytes.extend(string_field("Muldraugh"));
    bytes.extend(hex("01 3ff0000000000000 03 01"));
    bytes.extend(hex("00"));
    bytes.extend(string_field("sub"));
    bytes.extend(hex("02 00000001 00"));
    bytes.extend(string_field("k"));
    bytes.extend(hex("01 4000000000000000"));
    let table = field_round_trip(
        &bytes,
        |r| LuaTable::read(r, TableForm::WorldSave),
        |t, w| t.write(w),
    );
    assert_eq!(table.entries.len(), 3);
    assert_eq!(table.entries[0].1, TableValue::Text("Muldraugh".into()));
    assert_eq!(
        table.entries[1],
        (TableValue::Number(1.0), TableValue::Flag(Flag(1)))
    );
    let TableValue::Table(inner) = &table.entries[2].1 else {
        panic!("nested table")
    };
    assert_eq!(inner.entries[0].1, TableValue::Number(2.0));
}

// E4.2: the network form also has map direction (type 5); the world-save form refuses it. Types 4 and 6 are not
// specified and stop the decode.
#[test]
fn network_table_adds_direction_and_refuses_unspecified_types() {
    let with_direction = hex("00000001 01 3ff0000000000000 05 03");
    let table = field_round_trip(
        &with_direction,
        |r| LuaTable::read(r, TableForm::Network),
        |t, w| t.write(w),
    );
    assert_eq!(table.entries[0].1, TableValue::Direction(3));
    assert!(LuaTable::read(&mut Reader::new(&with_direction), TableForm::WorldSave).is_err());
    for code in ["04", "06", "07"] {
        let bytes = hex(&format!("00000001 01 3ff0000000000000 {code} 00"));
        assert!(
            LuaTable::read(&mut Reader::new(&bytes), TableForm::Network).is_err(),
            "type {code}"
        );
    }
}

#[test]
fn table_nesting_is_limited_and_counts_cannot_exhaust_memory() {
    let mut deep = Vec::new();
    for _ in 0..300 {
        deep.extend(hex("00000001 01 3ff0000000000000 02"));
    }
    deep.extend(hex("00000000"));
    assert_eq!(
        LuaTable::read(&mut Reader::new(&deep), TableForm::WorldSave),
        Err(ProtocolError::NestingTooDeep)
    );
    let huge_count = hex("7fffffff");
    assert!(LuaTable::read(&mut Reader::new(&huge_count), TableForm::WorldSave).is_err());
    assert!(LuaTable::read(&mut Reader::new(&hex("ffffffff")), TableForm::WorldSave).is_err());
}

// E4.3: state table with its many value types, including a null (no bytes) and a nested world-save table.
#[test]
fn state_table_value_types() {
    let mut bytes = hex("00000004");
    bytes.extend(hex("01"));
    bytes.extend(string_field("sprint"));
    bytes.extend(hex("05 00"));
    bytes.extend(hex("01"));
    bytes.extend(string_field("none"));
    bytes.extend(hex("1b"));
    bytes.extend(hex("1d 0000000000000009 1c 40000000"));
    bytes.extend(hex("28 00000001 00000002 21"));
    bytes.extend(string_field("Idle"));
    let table = field_round_trip(&bytes, StateTable::read, |t, w| t.write(w));
    assert_eq!(
        table.entries[0],
        (StateValue::Text("sprint".into()), StateValue::Flag(Flag(0)))
    );
    assert_eq!(table.entries[1].1, StateValue::Null);
    assert_eq!(
        table.entries[2],
        (StateValue::Long(9), StateValue::Float(2.0))
    );
    assert_eq!(
        table.entries[3],
        (
            StateValue::IntegerPair(1, 2),
            StateValue::StateName("Idle".into())
        )
    );
}

#[test]
fn state_table_refuses_object_reference_types() {
    for code in [6u8, 20, 26, 34, 35, 36, 41] {
        let bytes = hex(&format!("00000001 {code:02x} 00 00"));
        assert!(
            StateTable::read(&mut Reader::new(&bytes)).is_err(),
            "code {code}"
        );
    }
}

// E4.6: string map.
#[test]
fn string_map_round_trips() {
    let mut bytes = hex("00000002");
    for text in ["a", "1", "Turn180Started", ""] {
        bytes.extend(string_field(text));
    }
    let map = field_round_trip(&bytes, StringMap::read, |m, w| m.write(w));
    assert_eq!(map.0[1], ("Turn180Started".to_owned(), String::new()));
}

// E4.4: the default user role from the capture.
#[test]
fn default_user_role() {
    let mut bytes = string_field("user");
    bytes.extend(string_field("Have no capabilities."));
    bytes.extend(hex("3f666666 3f666666 3f666666 3f800000 000007d0 01 01 01"));
    let role = field_round_trip(&bytes, Role::read, |r, w| r.write(w));
    assert_eq!(
        (role.name.as_str(), role.position, role.capabilities.clone()),
        ("user", 2000, vec![1])
    );
    assert_eq!(role.color[3], 1.0);
}

// E4.5: kinds 1, 6 and 7 carry a tile; the others do not.
#[test]
fn object_reference_carries_a_tile_for_three_kinds() {
    let with_tile = hex("01 0003 00002a30 00002634 00");
    let object = field_round_trip(&with_tile, ObjectRef::read, |o, w| o.write(w));
    assert_eq!((object.id, object.tile.unwrap().x), (3, 10800));
    for kind in ["00", "02", "03", "04", "05"] {
        let bytes = hex(&format!("{kind} 0007"));
        assert!(
            field_round_trip(&bytes, ObjectRef::read, |o, w| o.write(w))
                .tile
                .is_none()
        );
    }
    for kind in ["06", "07"] {
        let bytes = hex(&format!("{kind} 0001 00000001 00000002 ff"));
        assert_eq!(
            field_round_trip(&bytes, ObjectRef::read, |o, w| o.write(w))
                .tile
                .unwrap()
                .z,
            -1
        );
    }
    let mut w = Writer::new();
    ObjectRef {
        kind: 1,
        id: 0,
        tile: None,
    }
    .write(&mut w);
    assert!(
        w.finish().is_err(),
        "kind 1 without a tile cannot be written"
    );
}
