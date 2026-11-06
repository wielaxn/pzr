//! Second-set packet bodies on invented bytes, one test per rule family (spec `packets-second-set.md`).

mod common;

use common::{concat, hex, round_trip, string_field};
use pz_protocol::DecodeStatus;
use pz_protocol::fields::{Flag, TileRef};
use pz_protocol::game::{Direction, Message, Packet};
use pz_protocol::messages::combat::HitTarget;
use pz_protocol::messages::items::ContainerRef;
use pz_protocol::messages::zombies::PathGoal;

use Direction::{ClientToServer as C2S, ServerToClient as S2C};

fn decoded(packet: &Packet) -> (&Message, &[u8]) {
	match packet {
		Packet::Decoded { message, tail } => (message, tail),
		other => panic!("expected a decoded packet, got {other:?}"),
	}
}

/// Zombie record head: id 1, update bits `update`, x, y, outfit 7, health 1000, walk type 2.
fn zombie_head(update: u8) -> Vec<u8> {
	concat(&[
		&hex("0001"),
		&[update],
		&hex("3f800000 40000000 00000007 03e8 02"),
	])
}

// Z1: whole list of owned zombie ids.
#[test]
fn zombie_list_is_a_counted_list_of_ids() {
	let packet = round_trip(S2C, 45, &hex("0003 0001 0002 0003"));
	let Message::ZombieList(list) = decoded(&packet).0 else {
		panic!()
	};
	assert_eq!(list.owned, [1, 2, 3]);
	assert_eq!(packet.status(), DecodeStatus::Full);
	assert_eq!(
		Packet::decode(S2C, 45, &hex("0003 0001")).status(),
		DecodeStatus::Failed
	);
	assert_eq!(
		Packet::decode(S2C, 45, &hex("ffff")).status(),
		DecodeStatus::Failed,
		"a negative count is refused"
	);
}

// Z2: the update bits decide which parts follow, in a fixed order.
#[test]
fn zombie_record_parts_follow_the_update_bits() {
	let mut record = zombie_head(1 | 2 | 4 | 8 | 16 | 64 | 128);
	record.extend(hex("0005")); // variables (bit 8)
	record.extend(hex("02")); // level (bit 64)
	record.extend(hex("0004 0010 0020")); // target (bit 2)
	record.extend(hex("3f000000")); // direction
	record.extend(hex("0003 07 41200000 41300000 01")); // prediction (bit 4)
	record.extend(hex("08")); // state (bit 1)
	record.extend(hex("01 0009")); // path goal: character (bit 16)
	record.extend(hex("0006"));
	record.extend(string_field("Grab")); // grapple (bit 128)
	record.extend(hex("0000000b")); // skin
	let body = concat(&[&hex("0001"), &record]);
	let packet = round_trip(C2S, 46, &body);
	assert_eq!(packet.status(), DecodeStatus::Full);
	let Message::ZombieSimulation(simulation) = decoded(&packet).0 else {
		panic!()
	};
	let zombie = &simulation.zombies[0];
	assert_eq!(zombie.variables, Some(5));
	assert_eq!(zombie.path_goal, Some(PathGoal::Character(9)));
	assert_eq!(zombie.state, Some(8));
	assert_eq!(zombie.skin, 11);
	assert_eq!(round_trip(C2S, 47, &body).status(), DecodeStatus::Full);
}

#[test]
fn zombie_path_goals_carry_their_own_data() {
	for (goal, extra) in [
		("00", ""),
		("02", "000000000000000000000000"),
		("03", "000000000000000000000000"),
	] {
		let mut record = zombie_head(16);
		record.extend(hex("3f000000"));
		record.extend(hex(goal));
		record.extend(hex(extra));
		record.extend(hex("00000000"));
		let body = concat(&[&hex("0001"), &record]);
		assert_eq!(round_trip(C2S, 46, &body).status(), DecodeStatus::Full);
	}
	let mut unknown = zombie_head(16);
	unknown.extend(hex("3f000000 09 00000000"));
	let body = concat(&[&hex("0001"), &unknown]);
	assert_eq!(
		round_trip(C2S, 46, &body).status(),
		DecodeStatus::Failed,
		"an unknown goal kind stays raw"
	);
}

#[test]
fn zombie_reanimated_body_bit_is_refused() {
	let mut record = zombie_head(32);
	record.extend(hex("3f000000 00000000"));
	let body = concat(&[&hex("0001"), &record]);
	assert_eq!(round_trip(C2S, 46, &body).status(), DecodeStatus::Failed);
}

// Z4: neighbour flag, then the records; the flag byte is kept as sent.
#[test]
fn zombie_synchronisation_keeps_the_neighbour_byte() {
	let mut record = zombie_head(0);
	record.extend(hex("3f000000 00000000"));
	let body = concat(&[&hex("02 0001"), &record]);
	let packet = round_trip(S2C, 48, &body);
	let Message::ZombieSynchronization(sync) = decoded(&packet).0 else {
		panic!()
	};
	assert_eq!(sync.player_nearby, Flag(2));
	assert_eq!(round_trip(S2C, 49, &body).status(), DecodeStatus::Full);
	assert_eq!(
		round_trip(S2C, 48, &hex("00 0000")).status(),
		DecodeStatus::Full
	);
}

/// A player combatant with empty lists and the given attack type.
fn player_combatant(attack_type: u8) -> Vec<u8> {
	concat(&[
		&hex("0001 01 0000"),
		&string_field(""),
		&string_field(""),
		&string_field(""),
		&hex("0000 3f800000 00000000 3f800000"),
		&[attack_type],
		&hex("00 00 0000 00000000 00000000 00 00"),
		&hex("00"),
	])
}

fn zombie_combatant() -> Vec<u8> {
	concat(&[
		&hex("0002 02 0000"),
		&string_field("a"),
		&string_field("b"),
		&string_field("c"),
		&hex("0040"),
		&string_field("Hit"),
		&string_field("Front"),
	])
}

const HIT: &str = "40a00000 3f800000 00000000 01 01 00 00 42480000";
const FALL: &str = "40000000 40800000 00 3f000000";

// C1, C2: a report on a zombie, with hits and a tracer with both optional parts.
#[test]
fn player_hit_on_a_zombie() {
	let body = concat(&[
		&hex("0000 0000002a 01 0000009c"),
		&player_combatant(6),
		&hex("0000002a"),
		&hex("01"),
		&hex(HIT),
		&hex("01"),
		&hex("01 01 41200000 3f800000 40000000 40400000 00000010 00000020 03"),
		&zombie_combatant(),
		&hex(FALL),
	]);
	let packet = round_trip(C2S, 152, &body);
	assert_eq!(packet.status(), DecodeStatus::Full);
	let Message::PlayerHit(hit) = decoded(&packet).0 else {
		panic!()
	};
	assert_eq!(hit.weapon, 42);
	assert!(matches!(hit.reports[0].target, HitTarget::Zombie { .. }));
	assert_eq!(hit.reports[0].head.hits.len(), 1);
	assert_eq!(
		hit.reports[0].head.tracers[0].square,
		Some(TileRef { x: 16, y: 32, z: 3 })
	);
	assert_eq!(round_trip(S2C, 152, &body).status(), DecodeStatus::Full);
}

// C2: the other report types carry a position, an object index or a vehicle.
#[test]
fn player_hit_other_targets() {
	let head = concat(&[&player_combatant(8), &hex("00000001 00 00")]);
	let square = concat(&[
		&hex("0000 00000001 01 00000099"),
		&head,
		&hex("3f800000 40000000 40400000"),
	]);
	assert_eq!(round_trip(C2S, 152, &square).status(), DecodeStatus::Full);
	let vehicle = concat(&[&hex("0000 00000001 01 0000009b"), &head, &hex("0005")]);
	assert_eq!(round_trip(C2S, 152, &vehicle).status(), DecodeStatus::Full);
	let animal = concat(&[&hex("0000 00000001 01 0000009e"), &head]);
	assert_eq!(
		round_trip(C2S, 152, &animal).status(),
		DecodeStatus::Failed,
		"animal reports stay raw"
	);
}

// C2: a player target is a full combatant followed by the fall.
#[test]
fn player_hit_on_a_player() {
	let body = concat(&[
		&hex("0000 00000001 01 0000009d"),
		&player_combatant(6),
		&hex("00000001 00 00"),
		&player_combatant(9),
		&hex(FALL),
	]);
	assert_eq!(round_trip(S2C, 152, &body).status(), DecodeStatus::Full);
}

// C4: zombie bites player.
#[test]
fn zombie_bite_report() {
	let body = concat(&[
		&zombie_combatant(),
		&player_combatant(2),
		&hex("0002 3f800000"),
		&string_field("Bite"),
		&hex("05"),
	]);
	let packet = round_trip(C2S, 159, &body);
	assert_eq!(packet.status(), DecodeStatus::Full);
	let Message::ZombieBitesPlayer(bite) = decoded(&packet).0 else {
		panic!()
	};
	assert_eq!((bite.hit_reaction.as_str(), bite.body_part), ("Bite", 5));
	assert_eq!(round_trip(S2C, 159, &body).status(), DecodeStatus::Full);
}

// I1: every container reference form.
#[test]
fn container_references() {
	let tile = "0000000a 0000000b 02";
	let forms = [
		"00".to_owned(),
		format!("01 {tile} 0003"),
		format!("02 {tile} 00000007"),
		format!("03 {tile} 0004"),
		format!("04 {tile} 0004 0001"),
		format!("05 {tile} 0009 0002 00000008"),
		format!("06 {tile} 0009 0002"),
		"07 0000".to_owned(),
		"08 0000 00000005".to_owned(),
		format!("09 {tile} 02 00000001 00000002 00000003 00000004"),
	];
	for form in forms {
		let body = concat(&[&hex("0000"), &hex(&form)]);
		let packet = round_trip(C2S, 134, &body);
		assert_eq!(packet.status(), DecodeStatus::Full, "{form}");
		let _: &Message = decoded(&packet).0;
	}
	let packet = round_trip(C2S, 134, &hex("0000 04 0000000a 0000000b 02 0004 0001"));
	let Message::RequestItemsForContainer(request) = decoded(&packet).0 else {
		panic!()
	};
	assert_eq!(
		request.container,
		ContainerRef::ObjectContainer {
			tile: TileRef { x: 10, y: 11, z: 2 },
			object_index: 4,
			container_index: 1
		}
	);
	assert_eq!(
		Packet::decode(C2S, 134, &hex("0000 0a")).status(),
		DecodeStatus::Failed,
		"an unknown container type stays raw"
	);
}

// I2: a rejection is just id and state; a request has entries and optional parts named by flags.
#[test]
fn item_transaction_forms() {
	assert_eq!(
		round_trip(S2C, 120, &hex("05 00")).status(),
		DecodeStatus::Full
	);
	let request = hex("05 01 0000 00000001 00000064 07 0000 08 0000 00000064 00");
	assert_eq!(round_trip(C2S, 120, &request).status(), DecodeStatus::Full);
	let mut accept = hex("05 02 0000 00000000 0f");
	accept.extend(string_field("x"));
	accept.extend(hex("03 0000000000000bb8 3f800000 00000000 40000000"));
	let packet = round_trip(S2C, 120, &accept);
	assert_eq!(packet.status(), DecodeStatus::Full);
	let Message::ItemTransaction(transaction) = decoded(&packet).0 else {
		panic!()
	};
	let details = transaction.details.as_ref().unwrap();
	assert_eq!(
		(details.direction, details.duration_ms),
		(Some(3), Some(3000))
	);
	assert_eq!(
		Packet::decode(S2C, 120, &hex("05 02 0000 00000000 10")).status(),
		DecodeStatus::Failed,
		"flag bits beyond the four known ones stay raw"
	);
}

// I3, I4: add keeps the item list as the tail; remove lists item ids.
#[test]
fn add_and_remove_items() {
	let add = hex("04 0000000a 0000000b 00 0004 0001 deadbeef");
	let packet = round_trip(S2C, 125, &add);
	assert_eq!(packet.status(), DecodeStatus::Partial);
	assert_eq!(decoded(&packet).1, &hex("deadbeef")[..]);
	let remove = hex("07 0000 0002 00000001 00000002");
	assert_eq!(round_trip(S2C, 126, &remove).status(), DecodeStatus::Full);
	assert_eq!(round_trip(C2S, 126, &remove).status(), DecodeStatus::Full);
}

// I6: the client form is plain ids; the server form is decoded only while no hand holds a saved item.
#[test]
fn equip_forms() {
	let request = round_trip(C2S, 19, &hex("0000 00000005 00000005"));
	assert_eq!(request.status(), DecodeStatus::Full);
	assert_eq!(
		round_trip(S2C, 19, &hex("0003 00 00")).status(),
		DecodeStatus::Full
	);
	assert_eq!(
		round_trip(S2C, 19, &hex("0003 00 02")).status(),
		DecodeStatus::Full
	);
	assert_eq!(
		round_trip(S2C, 19, &hex("0003 01 00 aabb")).status(),
		DecodeStatus::Failed
	);
	assert_eq!(
		round_trip(S2C, 19, &hex("0003 00 01 aabb")).status(),
		DecodeStatus::Failed
	);
}

// V1, V2.
#[test]
fn vehicle_packets() {
	for id in [81, 82] {
		assert_eq!(
			round_trip(C2S, id, &hex("0007 0000 00000001")).status(),
			DecodeStatus::Full
		);
		assert_eq!(
			round_trip(S2C, id, &hex("0007 0002 ffffffff")).status(),
			DecodeStatus::Full
		);
	}
	assert_eq!(
		round_trip(C2S, 83, &hex("0007 0000 00000001 00000002")).status(),
		DecodeStatus::Full
	);
	assert_eq!(
		round_trip(S2C, 76, &hex("0007")).status(),
		DecodeStatus::Full
	);
}

// W1.
#[test]
fn weather_packet() {
	let body = concat(&[
		&hex("06 16 00 3e800000 3e000000 3f800000 41200000 42c80000"),
		&string_field("sunny"),
		&hex("00000001 00000002 00000003 00 00 41a00000"),
	]);
	let packet = round_trip(S2C, 188, &body);
	assert_eq!(packet.status(), DecodeStatus::Full);
	let Message::WeatherState(weather) = decoded(&packet).0 else {
		panic!()
	};
	assert_eq!((weather.dawn, weather.weather.as_str()), (6, "sunny"));
}

// H1: tab lists and joins, with and without custom settings and a whisper pair.
#[test]
fn chat_setup() {
	let init = concat(&[
		&hex("0002 0000"),
		&string_field("UI_a"),
		&hex("0001"),
		&string_field("UI_b"),
	]);
	assert_eq!(round_trip(S2C, 269, &init).status(), DecodeStatus::Full);
	let plain = hex("00000000 0000 00000000 00");
	assert_eq!(round_trip(S2C, 270, &plain).status(), DecodeStatus::Full);
	let settings = concat(&[
		&hex("01 3f800000 3f800000 3f800000 3f800000"),
		&string_field("Medium"),
		&hex("00 01 01 01 01 01 01 01 01 01 41f00000 01 41700000"),
	]);
	let say = concat(&[&hex("00000002 0001 00000001 01"), &settings]);
	assert_eq!(round_trip(S2C, 270, &say).status(), DecodeStatus::Full);
	let whisper = concat(&[
		&hex("00000001 0007 00000006 00"),
		&string_field("ann"),
		&string_field("bob"),
	]);
	assert_eq!(round_trip(S2C, 270, &whisper).status(), DecodeStatus::Full);
	assert_eq!(
		Packet::decode(S2C, 270, &hex("00000001 0007 00000006 00")).status(),
		DecodeStatus::Failed,
		"a whisper without members is cut short"
	);
	assert_eq!(
		round_trip(S2C, 271, &hex("00000006 00000001")).status(),
		DecodeStatus::Full
	);
	assert_eq!(
		round_trip(S2C, 275, &hex("0007")).status(),
		DecodeStatus::Full
	);
	assert_eq!(
		round_trip(S2C, 276, &hex("0007")).status(),
		DecodeStatus::Full
	);
	assert_eq!(round_trip(S2C, 277, &[]).status(), DecodeStatus::Full);
	assert_eq!(
		round_trip(S2C, 278, &string_field("zed")).status(),
		DecodeStatus::Full
	);
}

// H2, H3, H4: chat lines keep a per-chat tail; private chat and command are strings.
#[test]
fn chat_messages() {
	let line = concat(&[&hex("00000000"), &string_field("ann"), &string_field("hi")]);
	assert_eq!(round_trip(C2S, 272, &line).status(), DecodeStatus::Full);
	let general = concat(&[&line, &hex("00")]);
	let packet = round_trip(S2C, 273, &general);
	assert_eq!(packet.status(), DecodeStatus::Partial);
	assert_eq!(decoded(&packet).1, &[0u8][..]);
	let private = concat(&[&string_field("ann"), &string_field("bob")]);
	assert_eq!(round_trip(C2S, 274, &private).status(), DecodeStatus::Full);
	assert_eq!(
		round_trip(C2S, 113, &string_field("/players")).status(),
		DecodeStatus::Full
	);
}

// M1 to M5.
#[test]
fn small_packets() {
	let kicked = concat(&[&string_field("UI_Policy_Kick"), &string_field("r")]);
	assert_eq!(round_trip(S2C, 115, &kicked).status(), DecodeStatus::Full);
	assert_eq!(
		round_trip(S2C, 105, &hex("0003")).status(),
		DecodeStatus::Full
	);
	let teleport = hex("0001 41200000 41300000 00000000");
	assert_eq!(round_trip(C2S, 223, &teleport).status(), DecodeStatus::Full);
	assert_eq!(round_trip(S2C, 223, &teleport).status(), DecodeStatus::Full);
	let meta = hex("00000000 00000000 00000000 00000000");
	assert_eq!(round_trip(S2C, 110, &meta).status(), DecodeStatus::Full);
	let with_saves = concat(&[&hex("00000001 00000000 00000000 00000000"), &hex("aabb")]);
	assert_eq!(
		round_trip(S2C, 110, &with_saves).status(),
		DecodeStatus::Partial
	);
	let experience = hex("0003 aabbcc");
	let packet = round_trip(S2C, 172, &experience);
	assert_eq!(decoded(&packet).1, &hex("aabbcc")[..]);
}
