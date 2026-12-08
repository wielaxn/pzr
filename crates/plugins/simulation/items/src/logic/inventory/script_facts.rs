//! What an item's script says about it that never changes: its display category, whether it is cookable and the creation hook it
//! names (spec: sim/inventory-engine.md CR4, CR6).

use pz_data_items::items::{ComponentKind, ItemScript};

use super::hands::Hand;
use super::script_models::ScriptModels;
use crate::logic::clothing_cover::ClothingCover;
use crate::logic::script_values::number_or;

const FOOD_TYPE: &str = "base:food";
const DRAINABLE_TYPE: &str = "base:drainable";
/// `StompPower` of a script without the key (the clothing getter answers 1.0: sim/clothing.md, `getStompPower`).
const DEFAULT_STOMP_POWER: f32 = 1.0;

/// The script keys whose value a new item keeps in its mod data table, with the name the table gives them (measured on all 5,092 scripts of
/// the build: exactly these three keys, and no other, appear in the mod data of a new item before a creation hook runs).
const DEFAULT_MOD_DATA_KEYS: [(&str, &str); 3] =
	[("tooltip", "Tooltip"), ("rainfactor", "RainFactor"), ("iswatersource", "IsWaterSource")];

/// The script values of an item that are read and never written.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptFacts {
	display_category: String,
	cookable: bool,
	on_create: Option<String>,
	default_mod_data: Vec<(&'static str, String)>,
	fluid_container: Option<FluidContainerFacts>,
	tags: Vec<String>,
	clothing_item: Option<String>,
	cover: ClothingCover,
	vehicle_type: Option<i32>,
	models: ScriptModels,
	primary_hand_mask: Option<String>,
	secondary_hand_mask: Option<String>,
	primary_hand_replacement: Option<String>,
	secondary_hand_replacement: Option<String>,
	stomp_power: f32,
}

/// What the script's fluid container component says about the container's name and whether it starts open.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidContainerFacts {
	/// `ContainerName`: the part of a translation key that names the kind of container (`BottlePlastic`).
	pub container_name: String,
	/// `Opened`: false for a container that is sold sealed.
	pub opened: bool,
}

impl ScriptFacts {
	pub(super) fn from_script(script: &ItemScript) -> ScriptFacts {
		ScriptFacts {
			display_category: script.display_category().unwrap_or_default().to_owned(),
			cookable: (script.is_type(FOOD_TYPE) || script.is_type(DRAINABLE_TYPE))
				&& script.key_is_true("iscookable"),
			on_create: script.key_text("oncreate").map(str::to_owned),
			default_mod_data: default_mod_data_of(script),
			fluid_container: fluid_container_facts(script),
			tags: script_tags(script),
			clothing_item: script.clothing_item().map(str::to_owned),
			cover: ClothingCover::from_script(script),
			vehicle_type: script.key_integer("vehicletype"),
			models: ScriptModels::from_script(script),
			primary_hand_mask: hand_mask_of(script, "replaceinprimaryhand", "primaryanimmask"),
			secondary_hand_mask: hand_mask_of(script, "replaceinsecondhand", "secondaryanimmask"),
			primary_hand_replacement: hand_replacement_of(script, "replaceinprimaryhand"),
			secondary_hand_replacement: hand_replacement_of(script, "replaceinsecondhand"),
			stomp_power: number_or(script, "stomppower", DEFAULT_STOMP_POWER),
		}
	}

	/// `getDisplayCategory`: the script's `DisplayCategory` as written.
	pub fn display_category(&self) -> &str {
		&self.display_category
	}

	/// `isCookable`: the script's `IsCookable`, which only a food and a drainable answer to (measured on all 5,092 scripts).
	pub fn is_cookable(&self) -> bool {
		self.cookable
	}

	/// The mod data a new item starts with: each script key of [`DEFAULT_MOD_DATA_KEYS`] the script sets, as the name the table gives it and the
	/// value text as written (the reader turns a text that is a number into a number).
	pub fn default_mod_data(&self) -> &[(&'static str, String)] {
		&self.default_mod_data
	}

	/// The name and the opened state of the item's fluid container, when its script has the component.
	pub fn fluid_container(&self) -> Option<&FluidContainerFacts> {
		self.fluid_container.as_ref()
	}

	/// `VehicleType`: which class of vehicle a vehicle part fits (1 standard, 2 heavy-duty, 3 sports).
	pub fn vehicle_type(&self) -> Option<i32> {
		self.vehicle_type
	}

	/// The name of the clothing file the item is made from (`ClothingItem`).
	pub fn clothing_item(&self) -> Option<&str> {
		self.clothing_item.as_deref()
	}

	/// The parts of the body the item covers and its defenses at them.
	pub fn cover(&self) -> &ClothingCover {
		&self.cover
	}

	/// Whether the script gives the item the tag, in stored form (`base:alreadycooked`).
	pub fn has_tag(
		&self,
		tag: &str,
	) -> bool {
		self.tags.iter().any(|own| own == tag)
	}

	/// The mask text the script gives the hand the item is in (spec held-items HI9): the text after the clothing item of a hand replacement
	/// (`holdingbagright`), or the animation mask text of a torch or an umbrella; none when the item has neither for that hand.
	pub fn hand_mask(
		&self,
		hand: Hand,
	) -> Option<&str> {
		match hand {
			Hand::Primary => self.primary_hand_mask.as_deref(),
			Hand::Secondary => self.secondary_hand_mask.as_deref(),
		}
	}

	/// The clothing item the script puts on the character while the item is in the hand (spec held-items HI9, `Bag_DuffelBag_RHand`): the first word of
	/// the hand's replacement key; none when the item has no replacement for that hand.
	pub fn hand_replacement(
		&self,
		hand: Hand,
	) -> Option<&str> {
		match hand {
			Hand::Primary => self.primary_hand_replacement.as_deref(),
			Hand::Secondary => self.secondary_hand_replacement.as_deref(),
		}
	}

	/// The models the script names and the subjects it lists.
	pub fn models(&self) -> &ScriptModels {
		&self.models
	}

	/// `StompPower`: how hard shoes stamp on a zombie lying on the floor (weapon-melee WM7 e).
	pub fn stomp_power(&self) -> f32 {
		self.stomp_power
	}

	/// The Lua function the script's `OnCreate` names, called with every new item (CR6).
	pub fn on_create(&self) -> Option<&str> {
		self.on_create.as_deref()
	}
}

/// The mask a hand replacement key (`<clothing item> <mask text>`) or else an animation mask key gives.
fn hand_mask_of(
	script: &ItemScript,
	replacement_key: &str,
	animation_mask_key: &str,
) -> Option<String> {
	let from_replacement = script
		.key_text(replacement_key)
		.and_then(|text| text.split_whitespace().nth(1))
		.map(str::to_owned);
	from_replacement.or_else(|| script.key_text(animation_mask_key).map(str::to_owned))
}

/// The clothing item a hand replacement key (`<clothing item> <mask text>`) names.
fn hand_replacement_of(
	script: &ItemScript,
	replacement_key: &str,
) -> Option<String> {
	script.key_text(replacement_key)?.split_whitespace().next().map(str::to_owned)
}

fn default_mod_data_of(script: &ItemScript) -> Vec<(&'static str, String)> {
	DEFAULT_MOD_DATA_KEYS
		.iter()
		.filter_map(|&(key, name)| Some((name, script.key_text(key)?.to_owned())))
		.collect()
}

fn fluid_container_facts(script: &ItemScript) -> Option<FluidContainerFacts> {
	let component = script
		.components()
		.iter()
		.find(|component| component.kind == ComponentKind::FluidContainer)?;
	let settings = component.fluid_container_settings();
	Some(FluidContainerFacts {
		container_name: settings.container_name,
		opened: settings.can_empty,
	})
}

fn script_tags(script: &ItemScript) -> Vec<String> {
	match script.key_value("tags") {
		Some(pz_data_items::items::KeyValue::IdentifierSet(set)) => set.clone(),
		_ => Vec::new(),
	}
}
