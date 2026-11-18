//! Packet bodies of the multiplayer sync set on invented bytes (specs `sync-world.md`, `sync-animals.md`, `sync-items.md`,
//! `sync-world-objects.md`): climate manager, animals, items and objects, iso regions, fishing, radio.

mod common;

use common::{concat, hex, round_trip, string_field};
use pz_protocol::DecodeStatus;
use pz_protocol::game::{Direction, Message, Packet};
use pz_protocol::messages::climate::{CLIMATE_BOOLS, CLIMATE_COLORS, CLIMATE_FLOATS, ClimateManager};
use pz_protocol::messages::map_objects::ZoneChange;
use pz_protocol::messages::radio::{RadioDeviceAddress, RadioDeviceState};

use Direction::{ClientToServer as C2S, ServerToClient as S2C};

fn message(packet: &Packet) -> &Message {
	match packet {
		Packet::Decoded { message, tail } => {
			assert!(tail.is_empty(), "every byte decoded");
			message
		}
		other => panic!("expected a fully decoded packet, got {other:?}"),
	}
}

fn zeros(count: usize) -> Vec<u8> {
	vec![0; count]
}

fn full_climate_state(period: &[u8]) -> Vec<u8> {
	concat(&[
		&hex("00"),
		&zeros(4 * (CLIMATE_FLOATS + CLIMATE_COLORS * 8)),
		&zeros(CLIMATE_BOOLS),
		&zeros(4 * 6),
		&hex("00"),
		&zeros(4),
		&hex("01"),
		period,
	])
}

// W3.3: kind 0 is 149 bytes with no weather running.
#[test]
fn climate_full_state_without_weather_is_149_bytes() {
	let body = full_climate_state(&hex("00"));
	assert_eq!(body.len(), 149);
	let packet = round_trip(S2C, 191, &body);
	assert!(matches!(message(&packet), Message::ClimateManager(ClimateManager::FullState(_))));
	assert_eq!(packet.status(), DecodeStatus::Full);
}

// W3.5: a running period adds three flags and four numbers.
#[test]
fn climate_weather_period_and_commands() {
	let running = hex("01 01 00 01 3f800000 4000000000000000 41200000 3f000000");
	let period = concat(&[&hex("01"), &running]);
	assert_eq!(round_trip(S2C, 191, &period).status(), DecodeStatus::Full);
	assert_eq!(round_trip(S2C, 191, &hex("03")).status(), DecodeStatus::Full);
	let thunder = hex("02 00000064 000000c8 01 00 01");
	assert_eq!(round_trip(S2C, 191, &thunder).status(), DecodeStatus::Full);
	assert_eq!(round_trip(C2S, 191, &hex("05 01")).status(), DecodeStatus::Full);
	let command = hex("07 00 01 01 41200000 00 01 00 3f800000 00000003");
	assert_eq!(round_trip(C2S, 191, &command).status(), DecodeStatus::Full);
	let admin = concat(&[&hex("04"), &zeros(CLIMATE_FLOATS * 5 + CLIMATE_COLORS * 33 + CLIMATE_BOOLS * 2)]);
	assert_eq!(round_trip(S2C, 191, &admin).status(), DecodeStatus::Full);
	assert_eq!(round_trip(C2S, 191, &concat(&[&hex("06"), &admin[1..]])).status(), DecodeStatus::Full);
}

#[test]
fn climate_unknown_kind_is_kept_as_bytes() {
	let packet = round_trip(S2C, 191, &hex("09 01 02"));
	assert!(matches!(packet, Packet::Failed { .. }));
}

fn animal_record_in_the_world() -> Vec<u8> {
	// flags 0, variables 0, state 1, location 0, prediction kind 0, vitals.
	concat(&[
		&hex("0000 00 01 00"),
		&hex("00 3f800000 40000000 00000000 3f000000 3e800000 3f800000 05"),
		&hex("0000000a 41200000 01 02 03 04"),
	])
}

// AN1 to AN3: deleted ids, animals sent whole with their save bytes, animals updated.
#[test]
fn animal_update_has_three_lists() {
	let record = animal_record_in_the_world();
	let body = concat(&[
		&hex("00000002 0001 0002"),
		&hex("00000001 0007 00000003"),
		&record,
		&hex("aa bb cc"),
		&hex("00000001 0009"),
		&record,
	]);
	for id in [61, 62] {
		let packet = round_trip(S2C, id, &body);
		let Message::AnimalSync(sync) = message(&packet) else { panic!() };
		assert_eq!(sync.deleted, [1, 2]);
		assert_eq!(sync.requested[0].save, [0xaa, 0xbb, 0xcc]);
		assert_eq!(sync.updated[0].id, 9);
	}
}

#[test]
fn animal_record_flags_select_fields() {
	// idle (2) and name (256): idle action, square, name; vehicle location adds the vehicle id; prediction kind 2 adds a path goal.
	let record = concat(&[
		&hex("0102 00 01 02 0005"),
		&hex("02 00000000 00000000 00000000 00000000 00000000 00000000 00"),
		&hex("40000000 40800000"),
		&string_field("graze"),
		&hex("00000010 00000020 03"),
		&string_field("Bess"),
		&hex("00000001 3f800000 01 02 03 04"),
	]);
	let body = concat(&[&hex("00000000 00000000 00000001 0004"), &record]);
	assert_eq!(round_trip(S2C, 62, &body).status(), DecodeStatus::Full);
}

// Items and objects.
#[test]
fn add_item_to_map_ends_with_an_18_byte_trailer() {
	let body = concat(&[&hex("0102030405"), &hex("00000064 000000c8 00000000 00000002 01 00")]);
	let packet = round_trip(S2C, 129, &body);
	let Message::AddItemToMap(added) = message(&packet) else { panic!() };
	assert_eq!((added.object.len(), added.x, added.y, added.index), (5, 100, 200, 2));
	assert!(matches!(
		round_trip(S2C, 129, &hex("00")).status(),
		DecodeStatus::Failed
	));
}

#[test]
fn chunk_object_state_ends_with_minus_one() {
	let body = concat(&[
		&hex("0003 fffe"),
		&hex("0004 0001 deadbeef 0002 aabb"),
		&hex("0005 0000 00000001 0000"),
		&hex("ffff"),
	]);
	let packet = round_trip(S2C, 215, &body);
	let Message::ChunkObjectState(state) = message(&packet) else { panic!() };
	assert_eq!(state.records.len(), 2);
}

#[test]
fn iso_region_blocks_count_their_own_length() {
	let block = concat(&[&hex("0000001e 00000001 00000002 00000003 00000010 00000004 00000002"), &hex("0a0b")]);
	let body = concat(&[&hex("0000000000001234 00000040 00000001"), &block]);
	let packet = round_trip(S2C, 193, &body);
	let Message::IsoRegionData(data) = message(&packet) else { panic!() };
	assert_eq!((data.server_time, data.chunks[0].flags.as_slice()), (0x1234, &[0x0a, 0x0b][..]));
	let wrong = concat(&[&hex("0000000000001234 00000040 00000001"), &hex("0000001f"), &block[4..]]);
	assert!(matches!(round_trip(S2C, 193, &wrong), Packet::Failed { .. }));
}

#[test]
fn zone_sync_has_three_forms() {
	let added = concat(&[
		&hex("01 01 4000000000000000 00000001 00000002 00000000 00000003 00000004"),
		&string_field("Forest"),
		&string_field("woods"),
		&hex("00000005"),
	]);
	let packet = round_trip(S2C, 244, &added);
	let Message::SyncZone(zone) = message(&packet) else { panic!() };
	assert!(matches!(zone.change, ZoneChange::DesignationAdded(_)));
	assert_eq!(round_trip(S2C, 244, &hex("01 00 4000000000000000")).status(), DecodeStatus::Full);
	let plain = concat(&[&hex("00 00000001 00000002 00000000"), &string_field("Nav"), &hex("00000009")]);
	assert_eq!(round_trip(S2C, 244, &plain).status(), DecodeStatus::Full);
}

#[test]
fn fishing_data_lists_points() {
	let body = hex("00000001 00000002 00000001 0000000000000007 00000001 0000000000000008 00000003");
	assert_eq!(round_trip(S2C, 218, &body).status(), DecodeStatus::Full);
}

// Radio.
#[test]
fn radio_server_data_has_categories_of_channels() {
	let body = concat(&[
		&hex("00000001"),
		&string_field("Emergency"),
		&hex("00000001 000003e8"),
		&string_field("Civil"),
		&hex("01"),
	]);
	assert_eq!(round_trip(S2C, 294, &body).status(), DecodeStatus::Full);
}

#[test]
fn radio_device_state_depends_on_the_direction_for_the_inventory_address() {
	let to_client = hex("00 0003 01 0000 01");
	let packet = round_trip(S2C, 295, &to_client);
	let Message::RadioDeviceToClient(change) = message(&packet) else { panic!() };
	assert_eq!(change.address, RadioDeviceAddress::Inventory { player: 3, hand: 1, item: None });
	assert_eq!(change.state, RadioDeviceState::Power(pz_protocol::fields::Flag(1)));
	let to_server = hex("00 03 00 00000007 0001 00000064");
	assert_eq!(round_trip(C2S, 295, &to_server).status(), DecodeStatus::Full);
	let world = hex("01 00000001 00000002 00000000 00000003 0004 3f000000");
	assert_eq!(round_trip(S2C, 295, &world).status(), DecodeStatus::Full);
	let vehicle = concat(&[&hex("02 0005 0006 0005 00000001"), &string_field("a"), &hex("00000002")]);
	assert_eq!(round_trip(S2C, 295, &vehicle).status(), DecodeStatus::Full);
	assert!(matches!(round_trip(S2C, 295, &hex("07 0000")), Packet::Failed { .. }));
}

#[test]
fn radio_routing_lists_radios_and_the_relay_names_the_player() {
	let radios = hex("00000008 0000006f 0000000a 00000064 000000c8 0000006f 0000000b 00000001 00000002");
	let from_client = concat(&[&hex("01"), &radios]);
	let packet = round_trip(C2S, 297, &from_client);
	let Message::RadioRouting(routing) = message(&packet) else { panic!() };
	assert_eq!((routing.player, routing.radios.len()), (None, 2));
	let relay = concat(&[&hex("0004 00"), &radios]);
	assert_eq!(round_trip(S2C, 297, &relay).status(), DecodeStatus::Full);
	assert!(matches!(round_trip(C2S, 297, &hex("01 00000003 00000000 00000000 00000000")), Packet::Failed { .. }));
}
