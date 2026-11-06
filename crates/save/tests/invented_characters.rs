//! Round trips of dead bodies, mannequins, animals, players and vehicles from invented bytes and
//! values (spec save.corpse.001, save.mannequin.001, save.animal.001, save.player.tail.001,
//! save.db.vehicles.001). The expected layouts are written out byte by byte from the specs. No
//! game files are needed.

use pz_save::animal::{Acceptance, Allele, AnimalRecord, Gene, HutchAnimals};
use pz_save::body::{BodyVisual, DeadBody};
use pz_save::character::{
	HumanVisual, STATISTIC_COUNT, Statistic, Statistics, SurvivorDescription, WornItem,
};
use pz_save::chunk::{NaturalGround, Square, SquareExtras};
use pz_save::item::{Container, ItemKind, ItemOrRaw, KindTable};
use pz_save::lua_table::LuaTable;
use pz_save::object::{Hutch, HutchBody, NestBox, ObjectBody, ObjectKind, SquareObject};
use pz_save::player::{
	AdminFlags, BODY_PART_COUNT, BodyDamage, BodyPart, ChatTag, CheatFlag, CheatFlags, ColdState,
	CraftHistoryEntry, Effects, Experience, FitnessLists, HabitsAndKnowledge, HealingTimers,
	HeldItems, LiteratureRead, MechanicsItem, Named, PlayerHead, PlayerNutrition, PlayerOnly,
	PlayerRecord, ReadingAndCheats, ThermalNode, Thermoregulator, VehicleSeat,
};
use pz_save::vehicle::{
	BloodIntensity, EngineAndBody, PartDoor, PartLight, PartWindow, Towing, VehicleAnimals,
	VehiclePart, VehicleRecord, VehicleSwitches,
};
use pz_save::{Reader, SaveErrorKind, SaveString, Writer};

fn kinds() -> KindTable {
	let mut table = KindTable::default();
	table.insert(1, ItemKind::Plain);
	table
}

/// The bytes of a human visual with nothing optional: rot stage as given, no arrays.
fn plain_visual_bytes(w: &mut Writer, rot_stage: i8) {
	w.u8(0);
	w.i8(0);
	w.i8(0);
	w.i8(rot_stage);
	for _ in 0..4 {
		w.u8(0);
	}
	w.i16(0);
	w.u8(0);
}

fn container_bytes(w: &mut Writer, name: &str, explored: u8, capacity: i32) {
	w.text(&name.into()).unwrap();
	w.u8(explored);
	w.u16(0);
	w.u8(0);
	w.i32(capacity);
}

/// A zombie body as the spec's table K2 lays it out, written field by field.
fn zombie_body_bytes() -> Vec<u8> {
	zombie_body_variant(true, 3, 0)
}

/// The same body with or without a container, with the given fall flags and ragdoll bone count.
fn zombie_body_variant(container: bool, fall_flags: u8, bone_count: i32) -> Vec<u8> {
	let mut w = Writer::new();
	w.u8(1);
	w.u8(11);
	w.f32_array(&[0.0, 0.0]);
	w.f32_array(&[10722.0, 10748.5, 0.0]);
	w.i32(4);
	w.u8(0); // no mod data
	w.u8(1); // female
	w.u8(1); // was zombie
	w.u8(0); // not an animal
	w.i16(77);
	w.u8(4); // id type
	w.u8(1); // server flag
	w.i32(-5);
	w.u8(0); // no description
	w.u8(0); // human visual
	plain_visual_bytes(&mut w, 1);
	w.flag(container);
	if container {
		w.i32(-1);
		container_bytes(&mut w, "inventoryfemale", 0, 12);
		w.u8(1);
		w.text(&"base:shoes".into()).unwrap();
		w.i16(0);
		w.u8(0); // no attached items
	}
	w.f32(2.5);
	w.f32(-1.0);
	w.u8(fall_flags);
	w.u8(0);
	w.f32(1.571);
	w.u8(1);
	w.u8(0);
	w.i16(0);
	w.i16(0);
	w.u8(1); // crawling
	w.u8(0);
	w.u8(1); // ragdoll
	w.i32(bone_count);
	w.into_bytes()
}

fn read_body(bytes: &[u8]) -> DeadBody {
	let mut reader = Reader::new(bytes);
	let body = DeadBody::read(&mut reader, &kinds()).unwrap();
	reader.expect_end().unwrap();
	let mut writer = Writer::new();
	body.write(&mut writer).unwrap();
	assert_eq!(writer.as_bytes(), bytes);
	body
}

#[test]
fn zombie_body_follows_the_spec_layout() {
	let body = read_body(&zombie_body_bytes());
	assert_eq!(body.position, [10722.0, 10748.5, 0.0]);
	assert_eq!(body.direction, 4);
	assert!(body.female && body.was_zombie && body.animal.is_none());
	assert_eq!((body.object_id, body.object_id_type), (77, 4));
	assert_eq!(body.persistent_outfit_id, -5);
	assert!(body.fell_on_front && body.killed_by_fall && body.crawling && !body.fake_dead);
	assert_eq!(body.reanimate_time, -1.0);
	assert_eq!(body.zombie_rot_stage_at_death, 1);
	assert_eq!(body.ragdoll, Some(vec![]));
	let belongings = body.belongings.unwrap();
	assert_eq!(belongings.carried.worn.len(), 1);
	assert_eq!(belongings.carried.worn[0].location, "base:shoes".into());
	assert!(belongings.attached.is_empty());
}

#[test]
fn a_boolean_byte_above_one_reads_as_true_and_is_written_as_one() {
	let mut bytes = zombie_body_bytes();
	let female_at = 2 + 8 + 12 + 4 + 1;
	assert_eq!(bytes[female_at], 1);
	bytes[female_at] = 0x7F;
	let body = DeadBody::read(&mut Reader::new(&bytes), &kinds()).unwrap();
	assert!(body.female);
	let mut writer = Writer::new();
	body.write(&mut writer).unwrap();
	assert_eq!(writer.as_bytes()[female_at], 1);
	assert_eq!(&writer.as_bytes()[female_at + 1..], &bytes[female_at + 1..]);
}

#[test]
fn a_body_without_a_container_has_no_worn_or_attached_lists() {
	let body = read_body(&zombie_body_variant(false, 3, 0));
	assert!(body.belongings.is_none());
	assert_eq!(body.death_time, 2.5);
}

#[test]
fn an_animal_body_carries_genes_and_a_rot_stage_and_ragdoll_bones() {
	let mut w = Writer::new();
	w.u8(1);
	w.u8(11);
	w.f32_array(&[0.0; 2]);
	w.f32_array(&[1.0, 2.0, 0.0]);
	w.i32(6);
	w.u8(1); // has mod data
	w.i32(0); // empty table
	w.u8(0); // female
	w.u8(0); // not a zombie
	w.u8(1); // animal
	w.text(&"cow".into()).unwrap();
	w.f32(0.9);
	w.u8(1); // one gene
	w.i32(3);
	w.text(&"strength".into()).unwrap();
	for dominant in [1u8, 0] {
		w.text(&"strength".into()).unwrap();
		w.f32(0.5);
		w.f32(0.25);
		w.u8(dominant);
		w.i16(0);
	}
	w.u8(1); // one disorder
	w.text(&"blind".into()).unwrap();
	w.text(&"Angus Cow".into()).unwrap();
	w.i16(0); // no carcass item
	w.f32(235.18);
	w.text(&"Item_Cow_Dead".into()).unwrap();
	w.f32_array(&[2.0, 3.0, 1.0]);
	w.i16(5);
	w.u8(4);
	w.u8(1);
	w.i32(0);
	w.u8(0); // no description
	w.u8(1); // animal visual
	w.text(&"Cow_Black".into()).unwrap();
	w.i8(2);
	w.u8(0); // no container
	w.f32(1.0);
	w.f32(-1.0);
	w.u8(0);
	w.u8(0);
	w.f32(0.0);
	w.u8(255);
	w.u8(2);
	w.text(&"Cow_Rotting".into()).unwrap();
	w.text(&"Item_Skeleton_Cow".into()).unwrap();
	w.u8(0);
	w.u8(0);
	w.u8(1); // ragdoll with one bone
	w.i32(1);
	w.i32(9);
	w.f32_array(&[1.0, 2.0, 3.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
	let body = read_body(w.as_bytes());
	let animal = body.animal.as_ref().unwrap();
	assert_eq!(animal.animal_type, "cow".into());
	assert_eq!(animal.genes.len(), 1);
	assert!(animal.genes[0].first.dominant && !animal.genes[0].second.dominant);
	assert_eq!(animal.disorders, vec!["blind".into()]);
	assert_eq!(animal.shadow, [2.0, 3.0, 1.0]);
	let BodyVisual::Animal(visual) = &body.visual else {
		panic!("an animal body has an animal visual")
	};
	assert_eq!(visual.rot_stage, 2);
	assert_eq!(body.zombie_rot_stage_at_death, 255);
	assert_eq!(body.animal_rot_stage_at_death, 2);
	let bones = body.ragdoll.unwrap();
	assert_eq!((bones.len(), bones[0].index), (1, 9));
	assert_eq!(bones[0].rotation, [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn a_body_record_with_another_class_names_the_class_and_its_offset() {
	let mut bytes = zombie_body_bytes();
	bytes[1] = 33;
	let error = DeadBody::read(&mut Reader::new(&bytes), &kinds()).unwrap_err();
	assert_eq!(error.kind, SaveErrorKind::UnknownObjectClass(33));
	assert_eq!(error.offset, 1);
}

#[test]
fn a_fall_flag_bit_beyond_the_two_listed_is_refused() {
	let bytes = zombie_body_variant(true, 7, 0);
	let error = DeadBody::read(&mut Reader::new(&bytes), &kinds()).unwrap_err();
	assert!(matches!(
		error.kind,
		SaveErrorKind::UnlistedFlag { bits: 4, .. }
	));
}

#[test]
fn more_than_256_ragdoll_bones_are_refused() {
	let bytes = zombie_body_variant(true, 3, 257);
	assert!(DeadBody::read(&mut Reader::new(&bytes), &kinds()).is_err());
}

#[test]
fn a_square_with_only_bodies_has_the_extra_block_and_no_objects() {
	let body_bytes = zombie_body_bytes();
	let mut w = Writer::new();
	w.u8(0); // no natural ground
	w.u8(1 << 6); // header: extra block only
	w.u8(1); // extra: bodies
	w.u16(2);
	w.bytes(&body_bytes);
	w.bytes(&body_bytes);
	w.u8(0); // seen
	let bytes = w.into_bytes();
	let square = Square::read(&mut Reader::new(&bytes), &kinds()).unwrap();
	assert!(square.objects.is_empty());
	assert_eq!(square.extras.dead_bodies.as_ref().map(Vec::len), Some(2));
	let mut writer = Writer::new();
	square.write(&mut writer).unwrap();
	assert_eq!(writer.as_bytes(), bytes);
}

#[test]
fn squares_keep_an_empty_body_list_apart_from_none() {
	let bytes = [0, 1 << 6, 1, 0, 0, 0];
	let square = Square::read(&mut Reader::new(&bytes), &kinds()).unwrap();
	assert_eq!(square.extras.dead_bodies, Some(vec![]));
	let mut writer = Writer::new();
	square.write(&mut writer).unwrap();
	assert_eq!(writer.as_bytes(), bytes);
	let none = Square {
		natural_ground: NaturalGround::Uninitialised,
		objects: vec![],
		overlay_done: false,
		has_roof: false,
		extras: SquareExtras::default(),
		seen: 0,
	};
	let mut writer = Writer::new();
	none.write(&mut writer).unwrap();
	assert_eq!(writer.as_bytes(), [0, 0, 0]);
}

fn object_bytes(class: u8, extras: impl FnOnce(&mut Writer)) -> Vec<u8> {
	let mut w = Writer::new();
	w.u8(0); // list flags
	w.u8(1); // serialise
	w.u8(class);
	w.i32(121921); // sprite
	w.u8(0); // header
	extras(&mut w);
	w.into_bytes()
}

fn read_object(bytes: &[u8]) -> SquareObject {
	let mut reader = Reader::new(bytes);
	let object = SquareObject::read(&mut reader, &kinds()).unwrap();
	reader.expect_end().unwrap();
	let mut writer = Writer::new();
	object.write(&mut writer).unwrap();
	assert_eq!(writer.as_bytes(), bytes);
	object
}

fn tile_kind(object: SquareObject) -> ObjectKind {
	let ObjectBody::Tile(tile) = object.body else {
		panic!("expected a tile object")
	};
	tile.kind
}

#[test]
fn mannequin_worn_list_has_no_attached_list_after_it() {
	let bytes = object_bytes(24, |w| {
		w.u8(5); // direction SE
		w.u8(1); // init
		w.u8(1); // female
		w.u8(0);
		w.u8(0);
		w.text(&"FemaleWhite01".into()).unwrap();
		w.text(&"pose02".into()).unwrap();
		plain_visual_bytes(w, -1);
		w.u8(1); // container
		w.i32(-1);
		container_bytes(w, "mannequin", 1, 50);
		w.u8(1);
		w.text(&"base:tshirt".into()).unwrap();
		w.i16(0);
	});
	let ObjectKind::Mannequin(mannequin) = tile_kind(read_object(&bytes)) else {
		panic!("expected a mannequin")
	};
	assert_eq!(mannequin.direction, 5);
	assert!(mannequin.female && mannequin.initialised && !mannequin.zombie);
	assert_eq!(mannequin.script_name, "FemaleWhite01".into());
	assert_eq!(mannequin.pose, "pose02".into());
	let carried = mannequin.carried.unwrap();
	assert_eq!(carried.container.capacity, 50);
	assert_eq!(
		carried.worn,
		vec![WornItem {
			location: "base:tshirt".into(),
			index: 0
		}]
	);
}

#[test]
fn a_mannequin_without_a_container_ends_after_the_container_flag() {
	let bytes = object_bytes(24, |w| {
		w.bytes(&[0, 1, 0, 0, 0]);
		w.i16(0);
		w.i16(0);
		plain_visual_bytes(w, -1);
		w.u8(0);
	});
	let ObjectKind::Mannequin(mannequin) = tile_kind(read_object(&bytes)) else {
		panic!("expected a mannequin")
	};
	assert!(mannequin.carried.is_none());
}

#[test]
fn animal_track_has_an_optional_direction() {
	for direction in [None, Some(3)] {
		let bytes = object_bytes(39, |w| {
			w.text(&"hen".into()).unwrap();
			w.text(&"droppings".into()).unwrap();
			w.i32(10);
			w.i32(20);
			match direction {
				Some(d) => {
					w.u8(1);
					w.i32(d);
				}
				None => w.u8(0),
			}
			w.i64(1_700_000_000_000);
			w.u8(1);
		});
		let ObjectKind::AnimalTrack(track) = tile_kind(read_object(&bytes)) else {
			panic!("expected an animal track")
		};
		assert_eq!(track.direction, direction);
		assert_eq!((track.x, track.y), (10, 20));
		assert!(track.added_to_world);
	}
}

fn gene(id: i32) -> Gene {
	let allele = |dominant| Allele {
		name: "strength".into(),
		current_value: 0.5,
		true_ratio: 0.25,
		dominant,
		disorder: SaveString::default(),
	};
	Gene {
		id,
		name: "strength".into(),
		first: allele(true),
		second: allele(false),
	}
}

fn animal(animal_type: &str) -> AnimalRecord {
	let mut statistics = Statistics::from_values([0.0; STATISTIC_COUNT]);
	statistics.set(Statistic::Hunger, 0.3);
	AnimalRecord {
		zone_id: [0, 0],
		position: [10915.5, 10041.5, 0.0],
		direction: 2,
		statistics,
		animal_type: animal_type.into(),
		breed: "rhodeisland".into(),
		custom_name: SaveString::default(),
		mod_data: LuaTable::default(),
		item_id: 5,
		female: true,
		animal_id: 9001,
		genes: vec![gene(1), gene(2)],
		attached_tree: None,
		age: 126,
		hours_survived: 3.5,
		saved_at_ms: 1_700_000_000_000,
		size: 0.7,
		attach_back_to_mother: 0,
		mother_id: Some(8000),
		pregnancy_time: None,
		can_have_milk: false,
		milk_quantity: 0.0,
		max_milk: 0.0,
		milk_removed: 0,
		preferred_hutch_position: 255,
		wool: None,
		fertilized_time: 0,
		fertilized: false,
		eggs_today: None,
		stress: 0.0,
		acceptance: vec![Acceptance {
			player: 1,
			value: 0.5,
		}],
		weight: 1.4,
		last_pregnancy_time: 0,
		last_milk_timer: 0,
		last_impregnate_time: 0,
		health: 1.0,
		virtual_id: 0.0,
		migration_group: SaveString::default(),
		clutch_size: 0,
		on_hook: Some([1, 2, 3]),
		pet_timer: 0.0,
		wild: false,
		online_id: 9606,
	}
}

fn round_trip_animal(animal: &AnimalRecord) -> Vec<u8> {
	let mut writer = Writer::new();
	animal.write(&mut writer).unwrap();
	let bytes = writer.into_bytes();
	let mut reader = Reader::new(&bytes);
	assert_eq!(&AnimalRecord::read(&mut reader).unwrap(), animal);
	reader.expect_end().unwrap();
	bytes
}

#[test]
fn hens_save_eggs_today_and_ewes_save_wool_and_cockerels_neither() {
	// "cow", "hen" and "ewe" are all three letters long, so only the species fields differ.
	let cow = round_trip_animal(&animal("cow"));
	let hen = round_trip_animal(&AnimalRecord {
		eggs_today: Some(1),
		..animal("hen")
	});
	let ewe = round_trip_animal(&AnimalRecord {
		wool: Some(2.5),
		..animal("ewe")
	});
	round_trip_animal(&animal("cockerel"));
	assert_eq!(hen.len(), cow.len() + 4);
	assert_eq!(ewe.len(), cow.len() + 4);
}

#[test]
fn an_animal_field_that_does_not_match_its_species_cannot_be_written() {
	let hen_without_eggs = animal("hen");
	assert!(hen_without_eggs.write(&mut Writer::new()).is_err());
	let cow_with_wool = AnimalRecord {
		wool: Some(1.0),
		..animal("cow")
	};
	assert!(cow_with_wool.write(&mut Writer::new()).is_err());
}

fn hutch_object(animals: HutchAnimals, nest_animal: Option<AnimalRecord>) -> SquareObject {
	let mut object = pz_save::object::TileObject {
		common: pz_save::object::CommonObject::plain(5),
		kind: ObjectKind::Plain,
	};
	object.kind = ObjectKind::Hutch(Box::new(Hutch {
		linked_position: [0, 0, 0],
		body: Some(HutchBody {
			sprite_name: "hutch_01".into(),
			open: true,
			egg_door_open: false,
			saved_position: [10915, 10041, 0],
			animals,
			hutch_dirt: 0.5,
			nest_dirt: 0.25,
			nest_boxes: vec![
				NestBox {
					eggs: vec![],
					animal: nest_animal,
				},
				NestBox {
					eggs: vec![],
					animal: None,
				},
			],
		}),
	}));
	SquareObject {
		in_special_list: true,
		in_world_item_list: false,
		body: ObjectBody::Tile(Box::new(object)),
	}
}

#[test]
fn hutch_holds_animals_with_class_bytes_and_nest_box_animals_without() {
	let inside = AnimalRecord {
		eggs_today: Some(0),
		..animal("hen")
	};
	let in_box = AnimalRecord {
		eggs_today: Some(1),
		..animal("hen")
	};
	let object = hutch_object(
		HutchAnimals::Records(vec![inside, animal("cockerel")]),
		Some(in_box),
	);
	let mut writer = Writer::new();
	object.write(&mut writer).unwrap();
	let bytes = writer.into_bytes();
	let again = read_object(&bytes);
	assert_eq!(again, object);
}

#[test]
fn an_empty_hutch_writes_a_one_byte_animal_block() {
	let object = hutch_object(HutchAnimals::Records(vec![]), None);
	let mut writer = Writer::new();
	object.write(&mut writer).unwrap();
	let bytes = writer.into_bytes();
	let marker = bytes.windows(5).position(|w| w == [0, 0, 0, 1, 0]).unwrap();
	assert!(marker > 0);
	assert_eq!(read_object(&bytes), object);
}

#[test]
fn a_hutch_animal_block_that_does_not_decode_is_kept_as_bytes() {
	// count 1, serialise 1, class 36, then bytes that end too early
	let raw = HutchAnimals::Raw(vec![1, 1, 36, 0, 0, 0]);
	let object = hutch_object(raw, None);
	let mut writer = Writer::new();
	object.write(&mut writer).unwrap();
	let bytes = writer.into_bytes();
	let again = read_object(&bytes);
	assert_eq!(again, object);
}

fn description() -> SurvivorDescription {
	SurvivorDescription {
		id: 3,
		forename: "Sim".into(),
		surname: "Bot".into(),
		torso: "Base_Torso".into(),
		gender: 0,
		profession: "base:unemployed".into(),
		extra: Some(vec!["x".into()]),
		boosts: vec![],
		voice_prefix: "VoiceMale".into(),
		voice_pitch: 1.0,
		voice_type: 0,
	}
}

fn body_part(index: usize) -> BodyPart {
	let mut part = BodyPart {
		health: 100.0 - index as f32,
		..Default::default()
	};
	if index == 0 {
		part.wounds.bandaged = true;
		part.bandage_life = Some(12.0);
		part.bandage_type = "Base.Bandage".into();
	}
	if index == 3 {
		part.infected_wound = true;
		part.wound_infection_level = Some(0.5);
		part.splint = true;
		part.splint_factor = Some(0.9);
		part.splint_item = "Base.Splint".into();
	}
	part
}

fn invented_player() -> PlayerRecord {
	let mut statistics = Statistics::from_values([0.0; STATISTIC_COUNT]);
	statistics.set(Statistic::Temperature, 37.0);
	let mut cheat_flags = CheatFlags::default();
	cheat_flags.set(CheatFlag::Build, true);
	PlayerRecord {
		head: PlayerHead {
			display_offsets: [0.0, 0.0],
			position: [10776.5, 9764.5, 0.0],
			direction: 4,
			mod_data: Some(LuaTable::default()),
		},
		description: Some(Box::new(description())),
		visual: HumanVisual::default(),
		inventory: Container {
			container_type: "none".into(),
			explored: false,
			groups: vec![],
			looted: false,
			capacity: 50,
		},
		asleep: true,
		forced_wake_up_time: 9.5,
		statistics,
		body_damage: Box::new(BodyDamage {
			parts: (0..BODY_PART_COUNT).map(body_part).collect(),
			cold: ColdState {
				catch_a_cold: 0.1,
				has_a_cold: true,
				cold_strength: 0.2,
				time_to_sneeze: -1,
				reduce_fake_infection: false,
			},
			timers: HealingTimers {
				health_from_food: 1.0,
				pain_reduction: 2.0,
				cold_reduction: 3.0,
				infection_time: 4.0,
				infection_mortality_duration: 5.0,
				cold_damage_stage: 6.0,
			},
			thermoregulator: Some(Thermoregulator {
				values: [1.0; 9],
				nodes: (0..3)
					.map(|body_part| ThermalNode {
						body_part,
						values: [body_part as f32; 9],
					})
					.collect(),
			}),
		}),
		experience: Experience {
			traits: vec!["base:brave".into()],
			total_experience: 10.0,
			level: 2,
			last_level: 1,
			skill_experience: vec![pz_save::player::SkillExperience {
				perk: "Fitness".into(),
				experience: 37500.0,
			}],
			skill_levels: vec![pz_save::player::SkillLevel {
				perk: "Fitness".into(),
				level: 5,
			}],
			multipliers: vec![pz_save::player::SkillMultiplier {
				perk: "Cooking".into(),
				multiplier: 1.5,
				minimum_level: 0,
				maximum_level: 5,
			}],
		},
		held_items: HeldItems {
			primary: 2,
			secondary: -1,
		},
		habits: HabitsAndKnowledge {
			effects: Effects {
				on_fire: false,
				depression_effect: 1.0,
				depression_first_take_time: 2.0,
				beta_blocker_effect: 3.0,
				beta_blocker_delta: 4.0,
				pain_killer_effect: 5.0,
				pain_killer_delta: 6.0,
				sleeping_tablet_effect: 7.0,
				sleeping_tablet_delta: 8.0,
			},
			books: vec![pz_save::player::BookProgress {
				full_type: "Base.BookCarpentry1".into(),
				pages: 40,
			}],
			reduce_infection_power: 0.5,
			known_recipes: vec!["Herbalist".into()],
			last_hour_slept: 7,
			time_since_last_smoke: 0.0,
			beard_growth_timer: -1.0,
			hair_growth_timer: -1.0,
		},
		reading_and_cheats: ReadingAndCheats {
			cheat_flags,
			literature: vec![LiteratureRead {
				name: "Base.Note".into(),
				day: 12,
			}],
			print_media: vec!["Base.Newspaper".into()],
			last_animal_pet: 99,
			cheats: vec![1, 7],
		},
		player_only: Box::new(PlayerOnly {
			hours_survived: 12.5,
			zombie_kills: 4,
			worn: vec![WornItem {
				location: "base:back".into(),
				index: 3,
			}],
			primary_hand_index: 2,
			secondary_hand_index: -1,
			survivor_kills: 0,
			nutrition: PlayerNutrition {
				calories: 800.0,
				proteins: 1.0,
				lipids: 2.0,
				carbohydrates: 3.0,
				weight: 80.0,
			},
			chat_tag: ChatTag {
				all_chat_muted: false,
				prefix: "Admin".into(),
				colour: [1.0, 0.5, 0.0],
				display_name: "Sim".into(),
				show_tag: true,
				faction_pvp: false,
				auto_drink: true,
			},
			admin_flags: AdminFlags {
				god_mode: true,
				hears_all: true,
				..Default::default()
			},
			vehicle_seat: Some(VehicleSeat {
				x: 1.0,
				y: 2.0,
				seat: 1,
				engine_running: true,
			}),
			mechanics_items: vec![MechanicsItem {
				item_id: 5,
				time: 6,
			}],
			fitness: FitnessLists {
				stiffness_increase: vec![Named {
					name: "squats".into(),
					value: 0.5,
				}],
				stiffness_timer: vec![Named {
					name: "squats".into(),
					value: 9,
				}],
				regularity: vec![Named {
					name: "squats".into(),
					value: 0.25,
				}],
				body_parts_to_stiffen: vec!["legs".into()],
				execution_timer: vec![Named {
					name: "squats".into(),
					value: 1 << 40,
				}],
			},
			already_read_books: vec![101, 102],
			known_media_lines: vec!["guid-1".into()],
			voice_type: 2,
			craft_history: vec![CraftHistoryEntry {
				key: "Make Mildew Cure".encode_utf16().collect(),
				count: 3,
				last_craft_time: 55.5,
			}],
		}),
	}
}

#[test]
fn a_player_with_every_list_filled_round_trips() {
	let player = invented_player();
	let bytes = player.encode().unwrap();
	assert_eq!(&bytes[..2], &[1, 1]);
	let again = PlayerRecord::decode(&bytes, &kinds()).unwrap();
	assert_eq!(again, player);
	assert_eq!(again.encode().unwrap(), bytes);
}

#[test]
fn a_player_with_empty_lists_and_no_thermoregulator_round_trips() {
	let mut player = invented_player();
	player.body_damage.thermoregulator = None;
	player.description = None;
	player.head.mod_data = None;
	player.reading_and_cheats.literature.clear();
	player.reading_and_cheats.cheats.clear();
	player.player_only.fitness = FitnessLists::default();
	player.player_only.craft_history.clear();
	player.player_only.vehicle_seat = None;
	let bytes = player.encode().unwrap();
	assert_eq!(PlayerRecord::decode(&bytes, &kinds()).unwrap(), player);
}

#[test]
fn a_player_blob_with_bytes_after_the_craft_history_is_refused() {
	let mut bytes = invented_player().encode().unwrap();
	bytes.push(0);
	let error = PlayerRecord::decode(&bytes, &kinds()).unwrap_err();
	assert_eq!(error.kind, SaveErrorKind::TrailingBytes(1));
}

#[test]
fn a_player_blob_cut_short_names_the_offset() {
	let bytes = invented_player().encode().unwrap();
	let error = PlayerRecord::decode(&bytes[..bytes.len() - 3], &kinds()).unwrap_err();
	assert!(matches!(error.kind, SaveErrorKind::UnexpectedEnd { .. }));
	assert!(error.offset >= bytes.len() - 20);
}

#[test]
fn a_player_needs_exactly_17_body_parts_to_be_written() {
	let mut player = invented_player();
	player.body_damage.parts.pop();
	assert!(player.encode().is_err());
}

/// An item body with a registry id the kind table does not know: kept as bytes.
fn unknown_item_bytes() -> ItemOrRaw {
	ItemOrRaw::Raw(vec![3, 231, 0, 0, 0, 0, 5, 0])
}

fn invented_vehicle() -> VehicleRecord {
	let part = VehiclePart {
		id: "Engine".into(),
		created: true,
		last_updated: 2.0,
		item: Some(unknown_item_bytes()),
		container: None,
		mod_data: None,
		device: None,
		light: Some(PartLight {
			active: true,
			x: 1.0,
			y: 2.0,
			intensity: 3.0,
			distance: 4.0,
			focusing: 5,
		}),
		door: Some(PartDoor {
			open: false,
			locked: true,
			lock_broken: false,
		}),
		window: Some(PartWindow {
			condition: -3,
			open: true,
		}),
		condition: 80,
		wheel_friction: 1.5,
		mechanic_skill_needed: 2,
		suspension_compression: 0.1,
		suspension_damping: 0.2,
		entity: None,
	};
	VehicleRecord {
		display_offsets: [0.0, 0.0],
		position: [10800.5, 9700.5, 0.0],
		direction: 0,
		mod_data: None,
		physics_z: 0.0,
		rotation: [0.0, 0.0, 0.0, 1.0],
		script_name: "Base.CarNormal".into(),
		skin_index: 1,
		engine_running: false,
		engine_and_body: EngineAndBody {
			front_end_durability: 1,
			rear_end_durability: 2,
			current_front_durability: 3,
			current_rear_durability: 4,
			engine_loudness: 5,
			engine_quality: 6,
			key_id: 7,
		},
		switches: VehicleSwitches {
			key_spawned: true,
			headlights_on: false,
			created: true,
			horn_on: false,
			back_move_sound_on: false,
			lightbar_light_mode: 2,
			lightbar_siren_mode: 3,
		},
		parts: vec![part],
		key_on_door: false,
		hotwired: false,
		hotwire_broken: false,
		keys_in_ignition: true,
		rust: 0.1,
		hue: 0.2,
		saturation: 0.3,
		value: 0.4,
		engine_power: 90,
		vehicle_id: 12,
		mechanical_id: 345,
		alarmed: false,
		alarm_start_time: 0.0,
		alarm_sound: SaveString::default(),
		siren_start_time: 0.0,
		current_key: Some(unknown_item_bytes()),
		blood: vec![BloodIntensity {
			part: "Front".into(),
			amount: 4,
		}],
		towing: Some(Towing {
			towed_vehicle_id: 13,
			own_attachment: "trailer".into(),
			other_attachment: "trailer".into(),
			constraint_z_offset: 0.5,
		}),
		towed_by_id: -1,
		regulator_speed: 0.0,
		previously_entered: true,
		previously_moved: false,
		attempted_key_drop: false,
		animals: VehicleAnimals::Records(None),
	}
}

fn vehicle_round_trip(vehicle: &VehicleRecord) -> Vec<u8> {
	let bytes = vehicle.encode().unwrap();
	let again = VehicleRecord::decode(&bytes, &kinds()).unwrap();
	assert_eq!(&again, vehicle);
	assert_eq!(again.encode().unwrap(), bytes);
	bytes
}

#[test]
fn a_vehicle_with_parts_a_key_towing_and_blood_round_trips() {
	let bytes = vehicle_round_trip(&invented_vehicle());
	assert_eq!(&bytes[..2], &[1, 33]);
}

#[test]
fn vehicle_animals_are_a_counted_block_without_class_bytes() {
	let mut vehicle = invented_vehicle();
	vehicle.animals = VehicleAnimals::Records(Some(vec![AnimalRecord {
		eggs_today: Some(0),
		..animal("hen")
	}]));
	vehicle_round_trip(&vehicle);
	vehicle.animals = VehicleAnimals::Records(Some(vec![]));
	vehicle_round_trip(&vehicle);
	vehicle.animals = VehicleAnimals::Raw(vec![1, 0, 0, 0, 1, 7]);
	vehicle_round_trip(&vehicle);
}

#[test]
fn a_vehicle_record_with_another_class_is_refused() {
	let mut bytes = invented_vehicle().encode().unwrap();
	bytes[1] = 1;
	let error = VehicleRecord::decode(&bytes, &kinds()).unwrap_err();
	assert_eq!(error.kind, SaveErrorKind::UnknownObjectClass(1));
}
