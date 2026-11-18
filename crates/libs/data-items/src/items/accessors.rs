//! Typed reads of the keys an item script holds (spec: item-derived-properties.md D10, D18 to D21, M5a and the
//! key part of the researchable recipe list). The rules built on them (loot type, skill levels, discomfort) are in
//! `pz-items`.
//!
//! Display categories compare case-sensitively as written; tags and item types in their stored lowercase
//! `base:` form ("Rules", first paragraph).

use super::components::ComponentKind;
use super::convert::KeyValue;
use super::item::ItemScript;
use super::keys::find_item_key;

impl ItemScript {
	/// The value a key was set to, in its parsed form.
	pub fn key_value(&self, key: &str) -> Option<&KeyValue> {
		find_item_key(key).and_then(|id| self.script_value(id))
	}

	/// The number an attribute key (`Sharpness`, `HeadCondition`, `HeadConditionMax`) was set to; `None` when the item does not give it. The key sets no
	/// property (item-derived-properties C4); the weapons read their starting wear from it.
	pub fn attribute_number(&self, name: &str) -> Option<f32> {
		self.components()
			.iter()
			.find(|component| component.kind == ComponentKind::Attributes)
			.and_then(|component| component.attribute_number(name))
	}

	/// The boolean a key was set to; false when absent.
	pub fn key_is_true(&self, key: &str) -> bool {
		matches!(self.key_value(key), Some(KeyValue::Boolean(true)))
	}

	/// The text a key was set to.
	pub fn key_text(&self, key: &str) -> Option<&str> {
		match self.key_value(key) {
			Some(KeyValue::Text(text)) => Some(text),
			_ => None,
		}
	}

	/// The integer a key was set to.
	pub fn key_integer(&self, key: &str) -> Option<i32> {
		match self.key_value(key) {
			Some(KeyValue::Integer(value)) => Some(*value),
			_ => None,
		}
	}

	/// The item type (`base:food`), when a registered one was given.
	pub fn item_type(&self) -> Option<&str> {
		match self.key_value("itemtype") {
			Some(KeyValue::Identifier(id)) => Some(id),
			_ => None,
		}
	}

	/// Whether the item type is the given one, in stored form.
	pub fn is_type(&self, item_type: &str) -> bool {
		self.item_type() == Some(item_type)
	}

	/// The display category as written.
	pub fn display_category(&self) -> Option<&str> {
		self.key_text("displaycategory")
	}

	/// Whether the display category is one of the given names (compared as written).
	pub fn category_is(&self, categories: &[&str]) -> bool {
		self.display_category()
			.is_some_and(|c| categories.contains(&c))
	}

	/// Whether the item has a tag, given in stored form (`base:ismemento`).
	pub fn has_tag(&self, tag: &str) -> bool {
		matches!(self.key_value("tags"), Some(KeyValue::IdentifierSet(set)) if set.iter().any(|t| t == tag))
	}

	/// D10: the capacity after its weight limit; 0 when the key is absent.
	pub fn capacity(&self) -> i32 {
		self.key_integer("capacity").unwrap_or(0)
	}

	/// D18: the world model when the item has tag `base:useworldstaticmodel`, else the hand model.
	pub fn static_model_exception(&self) -> Option<&str> {
		if self.has_tag("base:useworldstaticmodel") {
			self.registration.world_static_model.as_deref()
		} else {
			self.registration.static_model.as_deref()
		}
	}

	/// D16: the `StaticModel` after resolution against the model blocks (`Base.Magazine`); none when the key is absent or blank.
	pub fn static_model(&self) -> Option<&str> {
		self.registration.static_model.as_deref()
	}

	/// D16: the `WorldStaticModel` after resolution against the model blocks; none when the key is absent or blank.
	pub fn world_static_model(&self) -> Option<&str> {
		self.registration.world_static_model.as_deref()
	}

	/// The elements of a list key as written (`StaticModelsByIndex`, `LearnedRecipes`); none when the script does not set it.
	pub fn list_key(&self, key: &str) -> Option<&[String]> {
		match self.key_value(key) {
			Some(KeyValue::List(list)) => Some(list),
			_ => None,
		}
	}

	/// D20: how many vehicle part models the item lists; `None` when the key never appears.
	pub fn vehicle_part_model_count(&self) -> Option<u32> {
		match self.key_value("vehiclepartmodel") {
			Some(KeyValue::VehiclePartModels(count)) => Some(*count),
			_ => None,
		}
	}

	/// D21: the value of a sound parameter (`getSoundParameter(name)`), names compared case-sensitively.
	pub fn sound_parameter(&self, name: &str) -> Option<&str> {
		match self.key_value("soundparameter") {
			Some(KeyValue::SoundParameters(list)) => list
				.iter()
				.find(|(n, _)| n == name)
				.map(|(_, v)| v.as_str()),
			_ => None,
		}
	}

	/// M5a: the palette names in order (`getPaletteChoices`).
	pub fn palette_choices(&self) -> &[String] {
		self.list_of("palettes")
	}

	/// M5a, Deferred: the researchable recipes the item's own keys give (craft recipes extend this later).
	pub fn researchable_recipes_from_keys(&self) -> &[String] {
		self.list_of("researchablerecipes")
	}

	fn list_of(&self, key: &str) -> &[String] {
		match self.key_value(key) {
			Some(KeyValue::List(list)) => list,
			_ => &[],
		}
	}

	/// The icons the script lists for its texture, in order (`getIconsForTexture`; empty when it lists none).
	pub fn icons_for_texture(&self) -> &[String] {
		self.list_of("iconsfortexture")
	}

	/// The `DisplayName` key, when set and not empty (N1).
	pub fn display_name_key(&self) -> Option<&str> {
		self.key_text("displayname").filter(|name| !name.is_empty())
	}

	/// False for an item set `Obsolete`, `Enabled = false` or `DebugOnly`: it gets a registry id but is not in
	/// the catalog (item-scripts.md "Item blocks").
	pub fn is_registered(&self) -> bool {
		let enabled = !matches!(self.key_value("enabled"), Some(KeyValue::Boolean(false)));
		enabled && !self.key_is_true("obsolete") && !self.key_is_true("debugonly")
	}

	/// The `ClothingItem` key when not blank (D19).
	pub fn clothing_item(&self) -> Option<&str> {
		self.key_text("clothingitem")
			.map(pz_data::script::trim_script)
			.filter(|c| !c.is_empty())
	}
}
