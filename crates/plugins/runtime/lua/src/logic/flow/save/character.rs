//! The played character as the row of `players.db` (spec/save/vehicles-players.md D4 to D16) and back: where it stands and faces, who it is, how it looks, what it
//! carries and wears, the statistics, the traits and skills, the recipes and the body weight. The parts of the record this build has no rule for (the wounds, the
//! medicine, the fitness lists) are written as a healthy character's and ignored when the record is read.

use pz_actors::CharacterSpec;
use pz_actors::ecs::components::known_recipes::KnownRecipes;
use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_actors::ecs::components::nutrition::Nutrition;
use pz_actors::ecs::components::skills::Skills;
use pz_actors::experience::ProfessionBoosts;
use pz_actors::stats::{BodyStats, Stat};
use pz_actors::perks::Perk;
use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{ContainerId, ItemId, ItemStore};
use pz_lua_classes::support::client::human_look::HumanLook;
use pz_lua_classes::support::client::survivor_fields::SurvivorFields;
use pz_lua_classes::support::host::Host;
use pz_save::SaveString;
use pz_save::character::{
	HumanVisual, STATISTIC_COUNT, Statistics, SurvivorDescription, WornItem as SavedWorn,
};
use pz_save::database::{LOCAL_PLAYER_ID, LocalPlayerRow};
use pz_save::item::{Container, ItemGroup, ItemOrRaw};
use pz_save::player::{
	AdminFlags, BODY_PART_COUNT, BodyDamage, BodyPart, ChatTag, CheatFlags, ColdState, Effects,
	Experience, FitnessLists, HabitsAndKnowledge, HealingTimers, HeldItems, PlayerHead,
	PlayerNutrition, PlayerOnly, PlayerRecord, ReadingAndCheats, SkillExperience, SkillLevel,
};

use super::items::restore_item;
use super::registry::ItemRegistry;

/// A character faces one of eight ways; the record's direction counts them from north (0) round the compass in steps of 45 degrees.
const DIRECTIONS: i32 = 8;
const DIRECTION_STEP_DEGREES: f64 = 45.0;
/// The direction of a character facing the way a new one does, south-east (5), is the facing angle of 45 degrees: the angle zero is direction 4.
const DIRECTION_OF_ANGLE_ZERO: i32 = 4;
/// The value of a statistic nobody has touched, for the ones this build keeps no number for: endurance, morale and sanity start full, the body at 37 degrees.
const FULL: f32 = 1.0;
const BODY_TEMPERATURE: f32 = 37.0;
const FULL_HEALTH: f32 = 100.0;
/// The torso model of the description: the stock names it after the body.
const TORSO_MODEL: &str = "Base_Torso";
const MALE_VOICE: &str = "VoiceMale";
const FEMALE_VOICE: &str = "VoiceFemale";
const NO_TIME_TO_SNEEZE: i32 = -1;
const NO_GROWTH_TIMER: f32 = -1.0;
const NO_HAND_ITEM: i16 = -1;
/// A colour channel in the record is a byte.
const CHANNEL_MAX: f32 = 255.0;
/// The type and the capacity of a character's inventory record (a new character's inventory holds 50).
const CHARACTER_CONTAINER_TYPE: &str = "none";
const CHARACTER_CAPACITY: i32 = 50;

/// The statistics of the record that this build keeps, by their place in the record, with the statistic they are.
const KEPT_STATISTICS: [(usize, Stat); 13] = [
	(0, Stat::Anger),
	(1, Stat::Boredom),
	(3, Stat::Endurance),
	(4, Stat::Fatigue),
	(7, Stat::Hunger),
	(8, Stat::Idleness),
	(9, Stat::Intoxication),
	(13, Stat::Panic),
	(16, Stat::Sickness),
	(17, Stat::Stress),
	(19, Stat::Thirst),
	(20, Stat::Unhappiness),
	(21, Stat::Wetness),
];
/// The places of the statistics the record starts full or warm.
const ENDURANCE_PLACE: usize = 3;
const MORALE_PLACE: usize = 10;
const SANITY_PLACE: usize = 15;
const TEMPERATURE_PLACE: usize = 18;

/// What the world holds of the played character that the record is made from, besides the character's own parts.
pub struct Who<'a> {
	pub survivor: &'a SurvivorFields,
	pub look: &'a HumanLook,
}

/// Why a row could not be made or read, in words.
#[derive(Debug)]
pub struct CharacterError(pub String);

fn busy<T>(_: T) -> CharacterError {
	CharacterError("the world is busy".to_owned())
}

fn missing(part: &'static str) -> impl Fn(pz_actors::headless::HostError) -> CharacterError {
	move |_| CharacterError(format!("the character has no {part}"))
}

fn record_error(why: impl std::fmt::Debug) -> CharacterError {
	CharacterError(format!("the record is not valid: {why:?}"))
}

// pzr:dev D675 the row is written with a healthy body, fresh statistics this build has no number for, the direction from the facing angle and a torso named after the body
/// The row of `players.db` for the character.
pub fn capture(
	host: &Host,
	player: Entity,
	who: &Who<'_>,
	registry: &ItemRegistry,
) -> Result<LocalPlayerRow, CharacterError> {
	let world = host.world().map_err(busy)?;
	let position: Position = world.part(player).map_err(missing("position"))?;
	let facing: Facing = world.part(player).map_err(missing("facing"))?;
	let stats: BodyStats = world.part(player).map_err(missing("statistics"))?;
	let skills: Skills = world.part(player).map_err(missing("skills"))?;
	let traits: KnownTraits = world.part(player).map_err(missing("traits"))?;
	let recipes: KnownRecipes = world.part(player).map_err(missing("recipes"))?;
	let nutrition: Nutrition = world.part(player).map_err(missing("nutrition"))?;
	let inventory = world.inventory_of(player).map_err(missing("inventory"))?;
	let items = world.items();
	let carried = Carried::of(&items, inventory);
	let record = PlayerRecord {
		head: PlayerHead {
			display_offsets: [0.0, 0.0],
			position: [position.x as f32, position.y as f32, position.level as f32],
			direction: direction_of(facing.0),
			mod_data: None,
		},
		description: Some(Box::new(description(who.survivor))),
		visual: visual(who.look),
		inventory: carried.container_record(&items, registry),
		asleep: false,
		forced_wake_up_time: NO_GROWTH_TIMER,
		statistics: statistics(&stats),
		body_damage: Box::new(healthy_body()),
		experience: experience(&traits, &skills),
		held_items: carried.held_items(),
		habits: habits(&recipes),
		reading_and_cheats: reading_and_cheats(),
		player_only: Box::new(player_only(&carried, &nutrition)),
	};
	let data = record.encode().map_err(record_error)?;
	Ok(LocalPlayerRow {
		id: LOCAL_PLAYER_ID,
		name: format!("{} {}", who.survivor.forename, who.survivor.surname),
		x: position.x as f32,
		y: position.y as f32,
		z: position.level as f32,
		data,
		is_dead: false,
	})
}

/// The items of a character in the order the record saves them: what the inventory holds, then what is worn and held without being in it.
struct Carried {
	items: Vec<ItemId>,
	worn: Vec<(String, usize)>,
	primary: Option<usize>,
	secondary: Option<usize>,
}

impl Carried {
	fn of(
		store: &ItemStore,
		inventory: ContainerId,
	) -> Carried {
		let mut items: Vec<ItemId> = store.container(inventory).items().to_vec();
		let place_of = |item: ItemId, items: &mut Vec<ItemId>| match items.iter().position(|held| *held == item) {
			Some(at) => at,
			None => {
				items.push(item);
				items.len() - 1
			}
		};
		let worn = store
			.worn_entries(inventory)
			.iter()
			.map(|entry| (entry.location.clone(), place_of(entry.item, &mut items)))
			.collect();
		let primary = store.primary_hand(inventory).map(|item| place_of(item, &mut items));
		let secondary = store.secondary_hand(inventory).map(|item| place_of(item, &mut items));
		Carried {
			items,
			worn,
			primary,
			secondary,
		}
	}

	/// The inventory record: every carried item in its own group, bags with their contents.
	fn container_record(
		&self,
		store: &ItemStore,
		registry: &ItemRegistry,
	) -> Container {
		let groups = self
			.items
			.iter()
			.filter_map(|&item| super::items::item_record(store, item, registry))
			.map(|record| ItemGroup {
				first: ItemOrRaw::Item(Box::new(record)),
				other_ids: Vec::new(),
			})
			.collect();
		Container {
			container_type: SaveString::from(CHARACTER_CONTAINER_TYPE),
			explored: false,
			groups,
			looted: false,
			capacity: CHARACTER_CAPACITY,
		}
	}

	fn held_items(&self) -> HeldItems {
		HeldItems {
			primary: self.primary.map_or(-1, |at| at as i32),
			secondary: self.secondary.map_or(-1, |at| at as i32),
		}
	}
}

fn description(survivor: &SurvivorFields) -> SurvivorDescription {
	let profession = survivor.profession.as_ref().map(|(_, text)| text.as_str()).unwrap_or_default();
	SurvivorDescription {
		id: 0,
		forename: SaveString::from(survivor.forename.as_str()),
		surname: SaveString::from(survivor.surname.as_str()),
		torso: SaveString::from(TORSO_MODEL),
		gender: i32::from(survivor.female),
		profession: SaveString::from(profession),
		extra: None,
		boosts: survivor
			.boosts
			.iter()
			.map(|(perk, level)| pz_save::character::PerkBoost {
				perk: SaveString::from(perk.id()),
				level,
			})
			.collect(),
		voice_prefix: SaveString::from(if survivor.female { FEMALE_VOICE } else { MALE_VOICE }),
		voice_pitch: survivor.voice_pitch as f32,
		voice_type: survivor.voice_type.parse().unwrap_or(0),
	}
}

fn visual(look: &HumanLook) -> HumanVisual {
	let named = |text: &str| (!text.is_empty()).then(|| SaveString::from(text));
	HumanVisual {
		hair_colour: Some(channels(look.hair_colour)),
		beard_colour: Some(channels(look.beard_colour)),
		skin_colour: None,
		body_hair: look.body_hair_index as i8,
		skin_texture: look.skin_index as i8,
		zombie_rot_stage: -1,
		skin_texture_name: None,
		beard_model: named(&look.beard_model),
		hair_model: named(&look.hair_model),
		blood: vec![0; BODY_PART_COUNT + 1],
		dirt: vec![0; BODY_PART_COUNT + 1],
		holes: vec![0; BODY_PART_COUNT + 1],
		body_visuals: Vec::new(),
		non_attached_hair: SaveString::default(),
		natural_hair_colour: Some(channels(look.natural_hair_colour)),
		natural_beard_colour: Some(channels(look.natural_beard_colour)),
	}
}

fn channels(colour: [f32; 3]) -> [u8; 3] {
	colour.map(|channel| (channel.clamp(0.0, 1.0) * CHANNEL_MAX).round() as u8)
}

fn unchannels(colour: [u8; 3]) -> [f32; 3] {
	colour.map(|channel| f32::from(channel) / CHANNEL_MAX)
}

fn direction_of(angle: f64) -> i32 {
	let steps = (angle.to_degrees() / DIRECTION_STEP_DEGREES).round() as i32;
	(steps + DIRECTION_OF_ANGLE_ZERO).rem_euclid(DIRECTIONS)
}

fn angle_of(direction: i32) -> f64 {
	f64::from(direction - DIRECTION_OF_ANGLE_ZERO).mul_add(DIRECTION_STEP_DEGREES, 0.0).to_radians()
}

fn statistics(stats: &BodyStats) -> Statistics {
	let mut values = [0.0; STATISTIC_COUNT];
	values[ENDURANCE_PLACE] = FULL;
	values[MORALE_PLACE] = FULL;
	values[SANITY_PLACE] = FULL;
	values[TEMPERATURE_PLACE] = BODY_TEMPERATURE;
	for (place, stat) in KEPT_STATISTICS {
		values[place] = stats.get(stat);
	}
	Statistics::from_values(values)
}

fn healthy_body() -> BodyDamage {
	BodyDamage {
		parts: (0..BODY_PART_COUNT)
			.map(|_| BodyPart {
				health: FULL_HEALTH,
				..BodyPart::default()
			})
			.collect(),
		cold: ColdState {
			catch_a_cold: 0.0,
			has_a_cold: false,
			cold_strength: 0.0,
			time_to_sneeze: NO_TIME_TO_SNEEZE,
			reduce_fake_infection: false,
		},
		timers: HealingTimers {
			health_from_food: 0.0,
			pain_reduction: 0.0,
			cold_reduction: 0.0,
			infection_time: 0.0,
			infection_mortality_duration: 0.0,
			cold_damage_stage: 0.0,
		},
		thermoregulator: None,
	}
}

fn experience(
	traits: &KnownTraits,
	skills: &Skills,
) -> Experience {
	let perks: Vec<Perk> = Perk::all().collect();
	Experience {
		traits: traits.identifiers().iter().map(|id| SaveString::from(id.as_str())).collect(),
		total_experience: perks.iter().map(|perk| skills.points(*perk)).sum(),
		level: 0,
		last_level: 0,
		skill_experience: perks
			.iter()
			.map(|perk| SkillExperience {
				perk: SaveString::from(perk.id()),
				experience: skills.points(*perk),
			})
			.collect(),
		skill_levels: perks
			.iter()
			.map(|perk| SkillLevel {
				perk: SaveString::from(perk.id()),
				level: i32::from(skills.level(*perk)),
			})
			.collect(),
		multipliers: Vec::new(),
	}
}

fn habits(recipes: &KnownRecipes) -> HabitsAndKnowledge {
	HabitsAndKnowledge {
		effects: Effects {
			on_fire: false,
			depression_effect: 0.0,
			depression_first_take_time: -1.0,
			beta_blocker_effect: 0.0,
			beta_blocker_delta: 0.0,
			pain_killer_effect: 0.0,
			pain_killer_delta: 0.0,
			sleeping_tablet_effect: 0.0,
			sleeping_tablet_delta: 0.0,
		},
		books: Vec::new(),
		reduce_infection_power: 0.0,
		known_recipes: recipes.names().iter().map(|name| SaveString::from(name.as_str())).collect(),
		last_hour_slept: 0,
		time_since_last_smoke: 0.0,
		beard_growth_timer: NO_GROWTH_TIMER,
		hair_growth_timer: NO_GROWTH_TIMER,
	}
}

fn reading_and_cheats() -> ReadingAndCheats {
	ReadingAndCheats {
		cheat_flags: CheatFlags::default(),
		literature: Vec::new(),
		print_media: Vec::new(),
		last_animal_pet: 0,
		cheats: Vec::new(),
	}
}

fn player_only(
	carried: &Carried,
	nutrition: &Nutrition,
) -> PlayerOnly {
	PlayerOnly {
		hours_survived: 0.0,
		zombie_kills: 0,
		worn: carried
			.worn
			.iter()
			.map(|(location, at)| SavedWorn {
				location: SaveString::from(location.as_str()),
				index: *at as i16,
			})
			.collect(),
		primary_hand_index: carried.primary.map_or(NO_HAND_ITEM, |at| at as i16),
		secondary_hand_index: carried.secondary.map_or(NO_HAND_ITEM, |at| at as i16),
		survivor_kills: 0,
		nutrition: PlayerNutrition {
			calories: nutrition.calories,
			proteins: nutrition.proteins,
			lipids: nutrition.lipids,
			carbohydrates: nutrition.carbohydrates,
			weight: nutrition.weight_kg,
		},
		chat_tag: ChatTag {
			all_chat_muted: false,
			prefix: SaveString::default(),
			colour: [1.0, 1.0, 1.0],
			display_name: SaveString::default(),
			show_tag: false,
			faction_pvp: false,
			auto_drink: false,
		},
		admin_flags: AdminFlags::default(),
		vehicle_seat: None,
		mechanics_items: Vec::new(),
		fitness: FitnessLists::default(),
		already_read_books: Vec::new(),
		known_media_lines: Vec::new(),
		voice_type: 0,
		craft_history: Vec::new(),
	}
}

/// What reading a row gives: the character is made in the host's world.
pub struct Restored {
	pub player: Entity,
	pub survivor: SurvivorFields,
	pub look: HumanLook,
}

/// Makes the character a row describes in the host's world: where it stood, what it carried and wore, its skills and traits.
pub fn restore(
	host: &Host,
	row: &LocalPlayerRow,
	registry: &ItemRegistry,
	scripts: &ItemEnvironment,
) -> Result<Restored, CharacterError> {
	let record = PlayerRecord::decode(&row.data, registry.kinds())
		.map_err(record_error)?;
	let mut world = host.world_mut().map_err(busy)?;
	let ids: Vec<String> = record.experience.traits.iter().map(|id| id.to_text()).collect();
	let player = world.spawn_character(CharacterSpec {
		known_traits: KnownTraits::from_identifiers(&ids),
		..CharacterSpec::default()
	});
	let [x, y, level] = record.head.position;
	let _ = world.insert_part(player, Position { x: f64::from(x), y: f64::from(y), level: level as i32 });
	let _ = world.insert_part(player, Facing(angle_of(record.head.direction)));
	let survivor = survivor_of(&record);
	let _ = world.change_part(player, |stats: &mut BodyStats| set_statistics(stats, &record.statistics));
	let _ = world.change_part(player, |skills: &mut Skills| set_skills(skills, &record.experience, &survivor));
	let _ = world.change_part(player, |held: &mut KnownRecipes| {
		for name in &record.habits.known_recipes {
			held.append(&name.to_text());
		}
	});
	let _ = world.change_part(player, |held: &mut Nutrition| {
		let saved = &record.player_only.nutrition;
		*held = Nutrition {
			weight_kg: saved.weight,
			calories: saved.calories,
			lipids: saved.lipids,
			carbohydrates: saved.carbohydrates,
			proteins: saved.proteins,
		};
	});
	let inventory = world.inventory_of(player).map_err(missing("inventory"))?;
	{
		let mut items = world.items_mut();
		carry(&record, scripts, &mut items, registry, inventory);
	}
	Ok(Restored {
		player,
		look: look_of(&record.visual),
		survivor,
	})
}

fn set_statistics(
	stats: &mut BodyStats,
	saved: &Statistics,
) {
	let values = saved.values();
	for (place, stat) in KEPT_STATISTICS {
		stats.set(stat, f64::from(values[place]));
	}
}

fn set_skills(
	skills: &mut Skills,
	saved: &Experience,
	survivor: &SurvivorFields,
) {
	for entry in &saved.skill_experience {
		if let Some(perk) = Perk::from_id(&entry.perk.to_text()) {
			skills.add_plain(perk, entry.experience - skills.points(perk));
		}
	}
	skills.set_profession(survivor.boosts.clone());
}

fn survivor_of(record: &PlayerRecord) -> SurvivorFields {
	let Some(saved) = &record.description else {
		return SurvivorFields::default();
	};
	let mut boosts = ProfessionBoosts::none();
	for boost in &saved.boosts {
		if let Some(perk) = Perk::from_id(&boost.perk.to_text()) {
			boosts.set_level(perk, boost.level);
		}
	}
	SurvivorFields {
		forename: saved.forename.to_text(),
		surname: saved.surname.to_text(),
		female: saved.gender == 1,
		voice_prefix: saved.voice_prefix.to_text(),
		voice_type: saved.voice_type.to_string(),
		voice_pitch: f64::from(saved.voice_pitch),
		profession: None,
		boosts,
	}
}

fn look_of(saved: &HumanVisual) -> HumanLook {
	let text = |name: &Option<SaveString>| name.as_ref().map(SaveString::to_text).unwrap_or_default();
	HumanLook {
		hair_model: text(&saved.hair_model),
		beard_model: text(&saved.beard_model),
		hair_colour: saved.hair_colour.map_or([0.0; 3], unchannels),
		beard_colour: saved.beard_colour.map_or([0.0; 3], unchannels),
		natural_hair_colour: saved.natural_hair_colour.map_or([0.0; 3], unchannels),
		natural_beard_colour: saved.natural_beard_colour.map_or([0.0; 3], unchannels),
		skin_index: i32::from(saved.skin_texture),
		body_hair_index: i32::from(saved.body_hair),
		body_visuals: Vec::new(),
		non_attached_hair: false,
	}
}

/// Puts the saved items into the character's inventory, worn items at their locations and held items in their hands.
fn carry(
	record: &PlayerRecord,
	scripts: &ItemEnvironment,
	store: &mut ItemStore,
	registry: &ItemRegistry,
	inventory: ContainerId,
) {
	let made: Vec<Option<ItemId>> = record
		.inventory
		.groups
		.iter()
		.map(|group| match &group.first {
			ItemOrRaw::Item(item) => restore_item(item, scripts, store, registry).ok(),
			ItemOrRaw::Raw(_) => None,
		})
		.collect();
	for item in made.iter().flatten() {
		store.add_item(inventory, *item);
	}
	for worn in &record.player_only.worn {
		if let Some(Some(item)) = made.get(worn.index as usize) {
			store.wear_at(inventory, &worn.location.to_text(), *item);
		}
	}
	let in_hand = |index: i16| usize::try_from(index).ok().and_then(|at| made.get(at).copied().flatten());
	store.set_primary_hand(inventory, in_hand(record.player_only.primary_hand_index));
	store.set_secondary_hand(inventory, in_hand(record.player_only.secondary_hand_index));
}
