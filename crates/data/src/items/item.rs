//! A loaded item and the values it shows to Lua (spec: data.items.properties.001).

use std::borrow::Cow;

use super::components::Component;
use super::convert::KeyValue;
use super::keys::{ITEM_KEY_COUNT, ItemKeyId, PropertyDefault, Scale, find_item_key, item_key};

/// Keys whose value names a model, shown as resolved when all scripts are read (D16).
const MODEL_KEYS: [&str; 2] = ["staticmodel", "worldstaticmodel"];

/// Separator between a module and a name in a full type.
pub const MODULE_SEPARATOR: char = '.';

/// The six values craft recipes fill in at world start (craft-recipes.md U1 to U7).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecipeValues {
    /// U1: recipe names, one per accepting input line entry, in linking order.
    pub used_in: Vec<String>,
    /// U3: an entity recipe uses the item.
    pub used_in_build: bool,
    /// U4: some recipe outside the packing and ammunition categories makes the item.
    pub product: bool,
    /// U5: the researchable recipe names, without repeats.
    pub researchable: Vec<String>,
    /// U6: whether the first read of each linked value has happened.
    pub researchable_read: bool,
    pub product_read: bool,
}

/// Registration data of an item, fixed when all scripts are read (R1, R3, D16).
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Registration {
    pub registry_id: u32,
    pub script_version: i64,
    pub static_model: Option<String>,
    pub world_static_model: Option<String>,
}

/// An item as loaded from all its definitions.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemScript {
    pub(super) module: String,
    pub(super) name: String,
    pub(super) file_name: String,
    pub(super) source_id: String,
    pub(super) definition_count: u32,
    pub(super) values: Vec<Option<KeyValue>>,
    pub(super) components: Vec<Component>,
    /// Source id and body text of each definition, in load order (R4).
    pub(super) bodies: Vec<(String, String)>,
    pub(super) registration: Registration,
    pub(crate) recipe_values: RecipeValues,
}

/// A property value as Lua sees it.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue<'a> {
    Boolean(bool),
    Integer(i32),
    /// Rule P1: a 32-bit script number widened to 64 bits.
    Number(f64),
    Text(Cow<'a, str>),
    List(&'a [String]),
    /// The item type, a namespaced identifier.
    Identifier(&'a str),
    /// A set of namespaced identifiers (tags, weapon categories).
    IdentifierSet(&'a [String]),
}

impl ItemScript {
    pub(super) fn new(module: &str, name: &str) -> ItemScript {
        ItemScript {
            module: module.to_owned(),
            name: name.to_owned(),
            file_name: String::new(),
            source_id: String::new(),
            definition_count: 0,
            values: vec![None; ITEM_KEY_COUNT],
            components: Vec::new(),
            bodies: Vec::new(),
            registration: Registration::default(),
            recipe_values: RecipeValues::default(),
        }
    }

    /// The module the item is in (`Base`).
    pub fn module(&self) -> &str {
        &self.module
    }

    /// The item's name within its module (`Axe`).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Module and name (`Base.Axe`).
    pub fn full_type(&self) -> String {
        format!("{}{MODULE_SEPARATOR}{}", self.module, self.name)
    }

    /// File of the last definition, as `media/scripts/<relative path>` (rule M7).
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    /// Source of the last definition: `pz-vanilla` or a mod id (rule M7).
    pub fn source_id(&self) -> &str {
        &self.source_id
    }

    /// How many definitions were merged into this item.
    pub fn definition_count(&self) -> u32 {
        self.definition_count
    }

    /// The components, in the order first met (C1).
    pub fn components(&self) -> &[Component] {
        &self.components
    }

    /// Source id and body text of each definition, in load order (R4).
    pub fn bodies(&self) -> &[(String, String)] {
        &self.bodies
    }

    /// The registry id on a new world (R1).
    pub fn registry_id(&self) -> u32 {
        self.registration.registry_id
    }

    /// The values craft recipes filled in (U1 to U7); before linking only the key part of the researchable list.
    pub fn recipe_values(&self) -> &RecipeValues {
        &self.recipe_values
    }

    /// The script version (R3).
    pub fn script_version(&self) -> i64 {
        self.registration.script_version
    }

    /// The text the scripts gave a text key, as written.
    pub(super) fn raw_text_of_key(&self, key: &str) -> Option<&str> {
        match find_item_key(key).and_then(|id| self.script_value(id)) {
            Some(KeyValue::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// The value the scripts gave a key, if any definition set it.
    pub fn script_value(&self, key: ItemKeyId) -> Option<&KeyValue> {
        self.values[key.slot()].as_ref()
    }

    /// The Lua-visible value of the property a key sets: the script value scaled and shown by rule, or the
    /// property's default. `None` when the key sets no known property or the property has no value.
    pub fn property(&self, key: ItemKeyId) -> Option<PropertyValue<'_>> {
        let info = item_key(key);
        let property = info.property?;
        match self.script_value(key) {
            Some(value) => self.shown_value(info.name, value, property.scale),
            None => default_value(property.default),
        }
    }

    /// The Lua-visible value of the property set by the key named `key` (any case).
    pub fn property_of_key(&self, key: &str) -> Option<PropertyValue<'_>> {
        find_item_key(key).and_then(|id| self.property(id))
    }

    fn shown_value<'a>(
        &'a self,
        key: &str,
        value: &'a KeyValue,
        scale: Scale,
    ) -> Option<PropertyValue<'a>> {
        Some(match value {
            KeyValue::Text(text) => return self.shown_text(key, text),
            KeyValue::Boolean(b) => PropertyValue::Boolean(*b),
            KeyValue::Integer(i) => scaled_integer(*i, scale),
            KeyValue::Number(n) => PropertyValue::Number(f64::from(scaled(*n, scale))),
            KeyValue::List(list) => PropertyValue::List(list),
            KeyValue::Identifier(id) => PropertyValue::Identifier(id),
            KeyValue::IdentifierSet(set) => PropertyValue::IdentifierSet(set),
            KeyValue::SoundParameters(_) | KeyValue::VehiclePartModels(_) | KeyValue::NoValue => {
                return None;
            }
        })
    }

    fn shown_text<'a>(&'a self, key: &str, text: &'a str) -> Option<PropertyValue<'a>> {
        if !MODEL_KEYS.contains(&key) {
            return Some(PropertyValue::Text(Cow::Borrowed(text)));
        }
        let resolved = if key == MODEL_KEYS[0] {
            &self.registration.static_model
        } else {
            &self.registration.world_static_model
        };
        resolved
            .as_deref()
            .map(|model| PropertyValue::Text(Cow::Borrowed(model)))
    }
}

fn scaled(number: f32, scale: Scale) -> f32 {
    match scale {
        Scale::Unchanged => number,
        Scale::DividedBy(divisor) => number / divisor,
    }
}

/// An integer key with a scale is shown as a number (for example a colour component as 0 to 1).
fn scaled_integer(value: i32, scale: Scale) -> PropertyValue<'static> {
    match scale {
        Scale::Unchanged => PropertyValue::Integer(value),
        Scale::DividedBy(_) => PropertyValue::Number(f64::from(scaled(value as f32, scale))),
    }
}

fn default_value(default: PropertyDefault) -> Option<PropertyValue<'static>> {
    Some(match default {
        PropertyDefault::Absent => return None,
        PropertyDefault::Boolean(b) => PropertyValue::Boolean(b),
        PropertyDefault::Integer(i) => PropertyValue::Integer(i),
        PropertyDefault::Number(n) => PropertyValue::Number(n),
        PropertyDefault::Text(t) => PropertyValue::Text(Cow::Borrowed(t)),
        PropertyDefault::EmptyList => PropertyValue::List(&[]),
        PropertyDefault::EmptySet => PropertyValue::IdentifierSet(&[]),
    })
}
