//! One item: its kind-specific state (food, drainable), weight, condition, optional fluid container, and where it is.

use pz_data_items::items::{ComponentKind, ItemCatalog, ItemScript};

use super::creation_fields::CreationFields;
use super::fields::ItemFields;
use super::ids::ContainerId;
use super::item_class::ItemClass;
use super::script_facts::ScriptFacts;
use super::visual::ItemVisual;
use crate::logic::condition::Condition;
use crate::logic::drainable::Drainable;
use crate::logic::fluids::FluidContainer;
use crate::logic::food::{Food, FoodScript};
use crate::logic::quirks::Quirks;
use crate::logic::script_values::{number_or, script_weight};
use crate::logic::weapon::{Weapon, WeaponScript};
use crate::logic::weights;

const FOOD_TYPE: &str = "base:food";
const DRAINABLE_TYPE: &str = "base:drainable";
const CONTAINER_TYPE: &str = "base:container";
/// The script key listing the recipes a piece of literature teaches.
const LEARNED_RECIPES_KEY: &str = "learnedrecipes";

/// What kind of state an item carries besides the common part.
#[derive(Debug, Clone, PartialEq)]
pub enum ItemKind {
	Plain,
	Food(Food),
	Drainable(Drainable),
}

/// An item instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
	full_type: String,
	/// `getID`: the random whole number the item is known by (CR3).
	game_id: i32,
	class: ItemClass,
	facts: ScriptFacts,
	fields: ItemFields,
	creation: CreationFields,
	script_weight: f32,
	stored_weight: f32,
	max_item_size: f32,
	accept_function: Option<String>,
	pub(crate) condition: Condition,
	pub(crate) kind: ItemKind,
	pub(crate) fluid: Option<FluidContainer>,
	/// Where the item is worn: script `BodyLocation` in stored form.
	body_location: Option<String>,
	/// Where a bag is worn: script `CanBeEquipped` in stored form.
	equip_location: Option<String>,
	/// Script `RunSpeedModifier` (movement V4); 1 when the script has none.
	run_speed_modifier: f32,
	/// The weapon numbers and jam state, for a weapon.
	pub(crate) weapon: Option<Weapon>,
	/// The look of a piece of clothing: textures and tint.
	pub(crate) visual: Option<ItemVisual>,
	/// The container the item sits in.
	pub(crate) container: Option<ContainerId>,
	/// The item's own container, for bags.
	pub(crate) inner: Option<ContainerId>,
}

/// What a bag's script sets for its inner container.
#[derive(Debug, Clone, Copy)]
pub(super) struct BagSettings {
	pub capacity: i32,
	pub weight_reduction: i32,
}

impl Item {
	/// A new item from its script. Returns the bag settings when the item has a container.
	pub(super) fn from_script(
		script: &ItemScript,
		catalog: &ItemCatalog,
		quirks: Quirks,
		game_id: i32,
	) -> (Item, Option<BagSettings>) {
		let weight = script_weight(script);
		let item = Item {
			full_type: script.full_type(),
			game_id,
			class: ItemClass::of(script),
			facts: ScriptFacts::from_script(script),
			fields: ItemFields::from_script(script),
			creation: CreationFields::new(
				script.list_key(LEARNED_RECIPES_KEY).map(<[String]>::to_vec),
			),
			script_weight: weight,
			stored_weight: weight,
			max_item_size: number_or(script, "maxitemsize", 0.0),
			accept_function: script.key_text("acceptitemfunction").map(str::to_owned),
			condition: Condition::from_script(script),
			kind: kind_of(script, catalog),
			fluid: fluid_container_of(script, quirks),
			body_location: location_text(script, "bodylocation"),
			equip_location: location_text(script, "canbeequipped"),
			run_speed_modifier: number_or(script, "runspeedmodifier", NO_RUN_SPEED_CHANGE),
			weapon: WeaponScript::from_script(script).map(Weapon::new),
			visual: None,
			container: None,
			inner: None,
		};
		(item, bag_settings(script))
	}

	/// The full type (`Base.Axe`).
	pub fn full_type(&self) -> &str {
		&self.full_type
	}

	/// The module of the full type (`Base`).
	pub fn module(&self) -> &str {
		split_full_type(&self.full_type).0
	}

	/// `getType`: the full type without its module (`Axe`).
	pub fn type_name(&self) -> &str {
		split_full_type(&self.full_type).1
	}

	/// `getID`: the random id the item was given when it was made (CR3).
	pub fn game_id(&self) -> i32 {
		self.game_id
	}

	/// The kind of the item, by its script's `ItemType` (SU4).
	pub fn class(&self) -> ItemClass {
		self.class
	}

	/// `getCategory`.
	pub fn category_name(&self) -> &'static str {
		self.class.category_name()
	}

	/// What the script says that never changes: display category, tooltip, cookable, creation hook.
	pub fn facts(&self) -> &ScriptFacts {
		&self.facts
	}

	/// The plain fields scripts read and write.
	pub fn fields(&self) -> &ItemFields {
		&self.fields
	}

	/// The plain fields, to change them.
	pub fn fields_mut(&mut self) -> &mut ItemFields {
		&mut self.fields
	}

	/// The fields the creation functions write: colour, model index, learned recipes and the like.
	pub fn creation(&self) -> &CreationFields {
		&self.creation
	}

	/// The fields the creation functions write, to change them.
	pub fn creation_mut(&mut self) -> &mut CreationFields {
		&mut self.creation
	}

	/// W1 `getActualWeight`: food and drainables follow their own rules (F5, D3), other items the stored weight.
	pub fn actual_weight(&self) -> f32 {
		match &self.kind {
			ItemKind::Food(food) => food.actual_weight(),
			ItemKind::Drainable(drainable) => drainable.actual_weight(),
			ItemKind::Plain => self.stored_weight,
		}
	}

	/// W1, CR5 `setActualWeight`: stores `max(w, 0)` where the weight is a stored value: a plain item, a bag, a drainable (until its uses
	/// change) and a piece of clothing, whose weight on the script reads the same. A weapon keeps the weight it computes and a food stores the weight without reporting it until the custom-weight flag is on (W9).
	pub fn set_actual_weight(
		&mut self,
		weight: f32,
	) {
		let weight = weights::non_negative(weight);
		match (&mut self.kind, self.class) {
			(ItemKind::Drainable(drainable), _) => drainable.set_actual_weight(weight),
			(ItemKind::Food(food), _) => food.set_stored_weight(weight),
			(_, ItemClass::Weapon) => {}
			(_, ItemClass::Clothing) => {
				self.stored_weight = weight;
				self.script_weight = weight;
			}
			_ => self.stored_weight = weight,
		}
	}

	/// D22: gives a new moveable item the weight of its world sprite, as both its script weight and its stored weight.
	pub fn set_script_weight(
		&mut self,
		weight: f32,
	) {
		self.script_weight = weight;
		self.stored_weight = weight;
	}

	/// W1 `getWeight`: the script weight, not below 0 (food that leaves an empty container behind: F5).
	pub fn weight(&self) -> f32 {
		match &self.kind {
			ItemKind::Food(food) => food.weight(),
			_ => weights::non_negative(self.script_weight),
		}
	}

	/// `getMaxItemSize`: 0 when the item is no size-limited bag.
	pub fn max_item_size(&self) -> f32 {
		self.max_item_size
	}

	/// The name of the accept function the item's script gives its container (R7).
	pub fn accept_function(&self) -> Option<&str> {
		self.accept_function.as_deref()
	}

	/// `getBodyLocation`: where the item is worn, when its script names a location.
	pub fn body_location(&self) -> Option<&str> {
		self.body_location.as_deref()
	}

	/// `canBeEquipped`: the location a bag is worn at, when its script names one.
	pub fn equip_location(&self) -> Option<&str> {
		self.equip_location.as_deref()
	}

	/// The script's `RunSpeedModifier`: below 1 when carrying or wearing the item slows the wearer.
	pub fn run_speed_modifier(&self) -> f32 {
		self.run_speed_modifier
	}

	/// The look of a piece of clothing (textures and tint).
	pub fn visual(&self) -> Option<&ItemVisual> {
		self.visual.as_ref()
	}

	/// The look of a piece of clothing, to change it.
	pub fn visual_mut(&mut self) -> Option<&mut ItemVisual> {
		self.visual.as_mut()
	}

	/// The weapon state, for a weapon.
	pub fn weapon(&self) -> Option<&Weapon> {
		self.weapon.as_ref()
	}

	/// The weapon state, to change it.
	pub fn weapon_mut(&mut self) -> Option<&mut Weapon> {
		self.weapon.as_mut()
	}

	/// The condition (K).
	pub fn condition(&self) -> &Condition {
		&self.condition
	}

	/// The condition, to change it.
	pub fn condition_mut(&mut self) -> &mut Condition {
		&mut self.condition
	}

	/// The food state, for a food.
	pub fn food(&self) -> Option<&Food> {
		match &self.kind {
			ItemKind::Food(food) => Some(food),
			_ => None,
		}
	}

	/// The food state, to change it.
	pub fn food_mut(&mut self) -> Option<&mut Food> {
		match &mut self.kind {
			ItemKind::Food(food) => Some(food),
			_ => None,
		}
	}

	/// The drainable state, for a drainable.
	pub fn drainable(&self) -> Option<&Drainable> {
		match &self.kind {
			ItemKind::Drainable(drainable) => Some(drainable),
			_ => None,
		}
	}

	/// The drainable state, to change it.
	pub fn drainable_mut(&mut self) -> Option<&mut Drainable> {
		match &mut self.kind {
			ItemKind::Drainable(drainable) => Some(drainable),
			_ => None,
		}
	}

	/// The item's own fluid container, when its script has the component.
	pub fn fluid_container(&self) -> Option<&FluidContainer> {
		self.fluid.as_ref()
	}

	/// The item's own fluid container, to change it.
	pub fn fluid_container_mut(&mut self) -> Option<&mut FluidContainer> {
		self.fluid.as_mut()
	}

	/// The container the item sits in.
	pub fn container(&self) -> Option<ContainerId> {
		self.container
	}

	/// The item's own container, for a bag.
	pub fn inner_container(&self) -> Option<ContainerId> {
		self.inner
	}
}

/// A full type as its module and its type name; a full type with no module has the module `Base`.
fn split_full_type(full_type: &str) -> (&str, &str) {
	full_type.split_once('.').unwrap_or(("Base", full_type))
}

/// A script without `RunSpeedModifier` does not change the wearer's speed.
const NO_RUN_SPEED_CHANGE: f32 = 1.0;

/// A body location key in stored form (lower case, namespaced), however the script parsed it.
fn location_text(
	script: &ItemScript,
	key: &str,
) -> Option<String> {
	match script.key_value(key)? {
		pz_data_items::items::KeyValue::Identifier(id)
		| pz_data_items::items::KeyValue::Text(id) => Some(id.to_ascii_lowercase()),
		pz_data_items::items::KeyValue::IdentifierSet(set) => {
			set.first().map(|id| id.to_ascii_lowercase())
		}
		_ => None,
	}
}

fn kind_of(
	script: &ItemScript,
	catalog: &ItemCatalog,
) -> ItemKind {
	if script.is_type(FOOD_TYPE) {
		ItemKind::Food(Food::new(FoodScript::from_item(script, catalog)))
	} else if script.is_type(DRAINABLE_TYPE) {
		ItemKind::Drainable(Drainable::from_script(script))
	} else {
		ItemKind::Plain
	}
}

fn fluid_container_of(
	script: &ItemScript,
	quirks: Quirks,
) -> Option<FluidContainer> {
	let component = script
		.components()
		.iter()
		.find(|component| component.kind == ComponentKind::FluidContainer)?;
	let settings = component.fluid_container_settings();
	Some(FluidContainer::for_item(settings.capacity, settings.input_locked, quirks))
}

/// An item has a container when it is a container item or its script sets a `Capacity`.
fn bag_settings(script: &ItemScript) -> Option<BagSettings> {
	if !script.is_type(CONTAINER_TYPE) && script.key_integer("capacity").is_none() {
		return None;
	}
	Some(BagSettings {
		capacity: script.capacity(),
		weight_reduction: script.key_integer("weightreduction").unwrap_or(0),
	})
}
