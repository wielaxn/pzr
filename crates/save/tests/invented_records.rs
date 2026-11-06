//! Round trips of records built from invented values: the container file, items, containers and
//! the refusals the format asks for. No game files are needed.

use pz_save::chunk::{
	AttachmentState, Blending, ChunkFile, LevelSquare, NaturalGround, SAVE_VERSION, Square,
	SquareColumn, SquareExtras,
};
use pz_save::item::{
	Container, Item, ItemGroup, ItemKind, ItemKindData, ItemOptions, ItemOrRaw, KindTable, Weapon,
};
use pz_save::object::{CommonObject, ObjectBody, ObjectKind, SquareObject, TileObject};
use pz_save::{Reader, SaveErrorKind, Writer};

const AXE_ID: i16 = 12;
const SCOPE_ID: i16 = 13;
const PLASTER_ID: i16 = 14;
const UNKNOWN_ID: i16 = 999;

fn kinds() -> KindTable {
	let mut table = KindTable::default();
	table.insert(AXE_ID, ItemKind::Weapon);
	table.insert(SCOPE_ID, ItemKind::Plain);
	table.insert(PLASTER_ID, ItemKind::Plain);
	table
}

fn plain_item(registry_id: i16, id: i32) -> Item {
	Item {
		registry_id,
		save_type: -1,
		id,
		use_count: None,
		condition: None,
		visual: None,
		colour: None,
		item_capacity: None,
		options: ItemOptions {
			initialised: true,
			wet_cooldown: Some(0.0),
			..Default::default()
		},
		kind_data: ItemKindData::Plain,
	}
}

fn one_object_square(sprite: i32) -> Square {
	let object = SquareObject {
		in_special_list: false,
		in_world_item_list: false,
		body: ObjectBody::Tile(Box::new(TileObject {
			common: CommonObject {
				sprite,
				..CommonObject::plain(sprite)
			},
			kind: ObjectKind::Plain,
		})),
	};
	Square {
		natural_ground: NaturalGround::Uninitialised,
		objects: vec![object],
		overlay_done: true,
		has_roof: false,
		extras: SquareExtras::default(),
		seen: 0,
	}
}

fn small_chunk() -> ChunkFile {
	let mut columns = vec![SquareColumn::default(); 64];
	columns[0].squares.push(LevelSquare {
		level: 0,
		square: one_object_square(100),
	});
	columns[0].squares.push(LevelSquare {
		level: 1,
		square: one_object_square(101),
	});
	columns[63].squares.push(LevelSquare {
		level: -1,
		square: one_object_square(7),
	});
	ChunkFile {
		blending: Blending {
			done_full: false,
			modified_sides: 0x0F,
			done_partial: false,
			depth: None,
		},
		attachments: AttachmentState {
			done_full: true,
			state: 31,
			partial_squares: Vec::new(),
		},
		highest_level: 1,
		lowest_level: -1,
		floor_blood: Vec::new(),
		columns,
		erosion: None,
		generators: Vec::new(),
		loot_respawn_hour: -1,
		spawned_rooms: vec![1234],
	}
}

#[test]
fn chunk_file_head_holds_version_length_and_checksum() {
	let bytes = small_chunk().encode().unwrap();
	assert_eq!(bytes[0], 0);
	assert_eq!(
		i32::from_be_bytes(bytes[1..5].try_into().unwrap()),
		SAVE_VERSION
	);
	assert_eq!(
		i32::from_be_bytes(bytes[5..9].try_into().unwrap()) as usize,
		bytes.len()
	);
	let stored_crc = i64::from_be_bytes(bytes[9..17].try_into().unwrap());
	assert_eq!(stored_crc, i64::from(pz_save::crc32(&bytes[17..])));
}

#[test]
fn chunk_file_survives_a_round_trip_with_levels_in_ascending_order() {
	let chunk = small_chunk();
	let bytes = chunk.encode().unwrap();
	let again = ChunkFile::decode(&bytes, &kinds()).unwrap();
	assert_eq!(again, chunk);
	assert_eq!(again.encode().unwrap(), bytes);
}

#[test]
fn a_flipped_body_byte_fails_the_checksum() {
	let mut bytes = small_chunk().encode().unwrap();
	let last = bytes.len() - 1;
	bytes[last] ^= 0xFF;
	let error = ChunkFile::decode(&bytes, &kinds()).unwrap_err();
	assert!(matches!(error.kind, SaveErrorKind::CrcMismatch { .. }));
}

#[test]
fn a_truncated_file_fails_the_length_check() {
	let bytes = small_chunk().encode().unwrap();
	let error = ChunkFile::decode(&bytes[..bytes.len() - 3], &kinds()).unwrap_err();
	assert!(matches!(error.kind, SaveErrorKind::BadLength { .. }));
}

#[test]
fn another_save_version_is_refused() {
	let mut bytes = small_chunk().encode().unwrap();
	bytes[1..5].copy_from_slice(&250i32.to_be_bytes());
	let error = ChunkFile::decode(&bytes, &kinds()).unwrap_err();
	assert_eq!(error.kind, SaveErrorKind::UnsupportedVersion(250));
}

#[test]
fn levels_out_of_order_cannot_be_written() {
	let mut chunk = small_chunk();
	chunk.columns[0].squares.reverse();
	assert!(chunk.encode().is_err());
}

#[test]
fn recomputing_the_level_range_follows_the_squares() {
	let mut chunk = small_chunk();
	chunk.columns[63].squares.clear();
	chunk.recompute_level_range();
	assert_eq!((chunk.lowest_level, chunk.highest_level), (0, 1));
}

fn container_with(groups: Vec<ItemGroup>) -> Container {
	Container {
		container_type: "crate".into(),
		explored: true,
		groups,
		looted: false,
		capacity: 50,
	}
}

fn round_trip_container(container: &Container) -> Vec<u8> {
	let mut writer = Writer::new();
	container.write(&mut writer).unwrap();
	let bytes = writer.into_bytes();
	let mut reader = Reader::new(&bytes);
	assert_eq!(&Container::read(&mut reader, &kinds()).unwrap(), container);
	reader.expect_end().unwrap();
	bytes
}

#[test]
fn identical_items_are_stored_once_with_the_other_ids() {
	let group = ItemGroup {
		first: ItemOrRaw::Item(Box::new(plain_item(SCOPE_ID, 500))),
		other_ids: vec![501, 502],
	};
	let bytes = round_trip_container(&container_with(vec![group]));
	// type "crate" (2 + 5), explored, u16 group count 1, then the group's i32 count 3
	assert_eq!(&bytes[7..12], &[1, 0, 1, 0, 0]);
	assert_eq!(&bytes[12..14], &[0, 3]);
}

#[test]
fn container_keeps_group_order_as_read() {
	let a = ItemGroup {
		first: ItemOrRaw::Item(Box::new(plain_item(SCOPE_ID, 1))),
		other_ids: vec![],
	};
	let b = ItemGroup {
		first: ItemOrRaw::Item(Box::new(plain_item(PLASTER_ID, 2))),
		other_ids: vec![],
	};
	let c = ItemGroup {
		first: ItemOrRaw::Item(Box::new(plain_item(SCOPE_ID, 3))),
		other_ids: vec![],
	};
	let container = container_with(vec![a, b, c]);
	round_trip_container(&container);
}

#[test]
fn an_item_with_an_unknown_registry_id_is_kept_as_bytes() {
	let known = plain_item(SCOPE_ID, 7);
	let mut writer = Writer::new();
	known.write_unsized(&mut writer).unwrap();
	let mut body = writer.into_bytes();
	body[0..2].copy_from_slice(&UNKNOWN_ID.to_be_bytes());
	let group = ItemGroup {
		first: ItemOrRaw::Raw(body.clone()),
		other_ids: vec![],
	};
	let container = container_with(vec![group]);
	let bytes = round_trip_container(&container);
	assert!(
		bytes
			.windows(body.len())
			.any(|window| window == body.as_slice())
	);
}

#[test]
fn a_weapon_keeps_its_unsized_attachment() {
	let mut weapon = plain_item(AXE_ID, 9);
	weapon.kind_data = ItemKindData::Weapon(Weapon {
		max_range: Some(2.5),
		attachments: Some(vec![plain_item(SCOPE_ID, 10)]),
		..Default::default()
	});
	let group = ItemGroup {
		first: ItemOrRaw::Item(Box::new(weapon)),
		other_ids: vec![],
	};
	round_trip_container(&container_with(vec![group]));
}

#[test]
fn a_sized_item_with_bytes_after_its_known_fields_is_kept_whole() {
	let item = plain_item(SCOPE_ID, 7);
	let mut writer = Writer::new();
	item.write_unsized(&mut writer).unwrap();
	let mut body = writer.into_bytes();
	body.extend_from_slice(&[1, 2, 3]);
	let group = ItemGroup {
		first: ItemOrRaw::Raw(body),
		other_ids: vec![],
	};
	round_trip_container(&container_with(vec![group]));
}

#[test]
fn an_empty_group_count_is_refused() {
	// type "x", explored, one group, group count 0
	let bytes = [0, 1, b'x', 1, 0, 1, 0, 0, 0, 0];
	let error = Container::read(&mut Reader::new(&bytes), &kinds()).unwrap_err();
	assert!(matches!(error.kind, SaveErrorKind::Invalid(_)));
}

fn object_of(kind: ObjectKind) -> SquareObject {
	SquareObject {
		in_special_list: false,
		in_world_item_list: false,
		body: ObjectBody::Tile(Box::new(TileObject {
			common: CommonObject::plain(3),
			kind,
		})),
	}
}

fn assert_object_round_trips(object: &SquareObject, expected_class: u8) {
	let mut writer = Writer::new();
	object.write(&mut writer).unwrap();
	let bytes = writer.into_bytes();
	assert_eq!(bytes[2], expected_class);
	let mut reader = Reader::new(&bytes);
	assert_eq!(&SquareObject::read(&mut reader, &kinds()).unwrap(), object);
	reader.expect_end().unwrap();
}

#[test]
fn classes_without_a_golden_example_round_trip_from_invented_values() {
	use pz_save::object::{Dryer, Fire, Hutch, Trap, Washer, WasherDryer};
	let fire = Fire {
		life: 1,
		spread_delay: 2,
		life_stage_minus_one: 3,
		stage_timer: 4,
		stage_duration: 5,
		energy: 6,
		flame_particles: 7,
		spread_timer: 8,
		age: 9,
		permanent: true,
		light_radius: 4,
		smoke: false,
		saved_time: 1_700_000_000_000,
	};
	assert_object_round_trips(&object_of(ObjectKind::Fire(fire)), 32);
	let stacked = WasherDryer {
		active_half: None,
		washer: Washer {
			activated: true,
			last_update: 1.5,
		},
		dryer: Dryer { activated: false },
	};
	assert_object_round_trips(&object_of(ObjectKind::StackedWasherDryer(stacked)), 35);
	let second_half = Hutch {
		linked_position: [5, 6, 0],
		body: None,
	};
	assert_object_round_trips(&object_of(ObjectKind::Hutch(Box::new(second_half))), 38);
	let trap = Trap {
		sensor_range: 1,
		fire_chance: 2,
		fire_energy: 3,
		fire_range: 4,
		explosion_power: 5,
		explosion_range: 6,
		explosion_duration: 7,
		explosion_start: 0.5,
		smoke_range: 8,
		noise_range: 9,
		noise_duration: 10,
		noise_start: 0.25,
		extra_damage: 2.0,
		remote_id: 11,
		timer: 12,
		countdown_sound: "tick".into(),
		explosion_sound: "boom".into(),
		item: Some(ItemOrRaw::Item(Box::new(plain_item(SCOPE_ID, 4)))),
	};
	assert_object_round_trips(&object_of(ObjectKind::Trap(Box::new(trap))), 19);
}

#[test]
fn a_vehicle_class_in_a_square_stops_the_chunk_with_an_error_naming_the_class() {
	let mut bytes = small_chunk().encode().unwrap();
	// Rewrite the class byte of the first object of the first square to 33 and fix the checksum.
	let class_at = bytes.windows(3).position(|w| w == [0, 1, 0]).unwrap() + 2;
	bytes[class_at] = 33;
	let crc = pz_save::crc32(&bytes[17..]);
	bytes[9..17].copy_from_slice(&i64::from(crc).to_be_bytes());
	let error = ChunkFile::decode(&bytes, &kinds()).unwrap_err();
	assert_eq!(error.kind, SaveErrorKind::ClassNotInSquare(33));
	assert_eq!(error.offset, class_at);
}
