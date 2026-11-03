//! Applying one definition of an item onto the item built from its earlier definitions
//! (spec: data.items.override.001, data.items.parse.001; item-derived-properties.md C1, D10, D13).

use crate::script::{Block, DefinitionOrigin, Entry, Part, split_entry};

use super::components::{COMPONENT_BLOCK_KIND, add_attribute, merge_component_block};
use super::convert::{Conversion, KeyValue, convert_entry};
use super::item::ItemScript;
use super::keys::{ItemKeyId, KeyKind, find_item_key, item_key};

/// D13: one setting seen from two sides; `KeepOnDeplete = v` stores "disappears" as not v.
const DISAPPEARS_KEY: &str = "disappearonuse";
const KEEP_ON_DEPLETE_KEY: &str = "keepondeplete";
/// D10: the capacity is limited by the weight applied so far.
const CAPACITY_KEY: &str = "capacity";
const WEIGHT_KEY: &str = "weight";
const DEFAULT_WEIGHT: f32 = 1.0;
const CAPACITY_WEIGHT_LIMIT: f32 = 50.0;

/// Why a definition removes its item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rejection {
    /// The key as written.
    pub key: String,
    /// The value as written (trimmed); `None` when the entry had no value (rule I10).
    pub value: Option<String>,
}

/// Applies one `item` block onto `item`, part by part in order (rule M1, C1). Stops at the first value of the
/// wrong shape, which removes the item (rules I10, I11, M6).
pub fn apply_definition(
    item: &mut ItemScript,
    block: &Block<'_>,
    origin: DefinitionOrigin<'_>,
) -> Result<(), Rejection> {
    item.definition_count += 1;
    item.file_name = origin.file_name.to_owned();
    item.source_id = origin.source_id.to_owned();
    item.bodies
        .push((origin.source_id.to_owned(), block.text.to_owned()));
    for part in &block.parts {
        match part {
            Part::Entry(piece) => apply_entry(item, piece)?,
            Part::Block(nested) if nested.kind() == COMPONENT_BLOCK_KIND => {
                merge_component_block(&mut item.components, nested).map_err(|bad| Rejection {
                    key: bad.key,
                    value: Some(bad.value),
                })?;
            }
            Part::Block(_) => {}
        }
    }
    Ok(())
}

fn apply_entry(item: &mut ItemScript, piece: &str) -> Result<(), Rejection> {
    let (key, value) = match split_entry(piece) {
        // Rule I10: no value removes the item, whatever the key.
        Entry::NoValue(key) => {
            return Err(Rejection {
                key: key.to_owned(),
                value: None,
            });
        }
        Entry::KeyValue { key, value } => (key, value),
    };
    let Some(id) = find_item_key(key) else {
        return Ok(());
    };
    match convert_entry(item_key(id), value) {
        Conversion::Value(new) => merge_value(item, id, new),
        Conversion::Ignored => {}
        Conversion::Attribute => add_attribute(&mut item.components, key),
        Conversion::Rejected => {
            return Err(Rejection {
                key: key.to_owned(),
                value: Some(value.to_owned()),
            });
        }
    }
    Ok(())
}

/// Rules M2 to M5a (and rule 11 inside one block), with D10 and D13.
fn merge_value(item: &mut ItemScript, key: ItemKeyId, new: KeyValue) {
    let name = item_key(key).name;
    if name == KEEP_ON_DEPLETE_KEY {
        return store_disappears(item, new, true);
    }
    if name == DISAPPEARS_KEY {
        return store_disappears(item, new, false);
    }
    let new = if name == CAPACITY_KEY {
        limited_capacity(item, new)
    } else {
        new
    };
    let slot = &mut item.values[key.slot()];
    match (item_key(key).kind, slot.as_mut(), new) {
        (KeyKind::IdentifierSet | KeyKind::UniqueAppendedList, Some(old), new) => {
            append_unique(old, new)
        }
        (
            KeyKind::AppendedList | KeyKind::Palettes,
            Some(KeyValue::List(old)),
            KeyValue::List(more),
        ) => {
            old.extend(more);
        }
        (
            KeyKind::SoundParameter,
            Some(KeyValue::SoundParameters(old)),
            KeyValue::SoundParameters(more),
        ) => {
            set_sound_parameters(old, more);
        }
        (
            KeyKind::VehiclePartModel,
            Some(KeyValue::VehiclePartModels(old)),
            KeyValue::VehiclePartModels(more),
        ) => {
            *old += more;
        }
        (_, _, new) => *slot = Some(new),
    }
}

fn append_unique(old: &mut KeyValue, new: KeyValue) {
    match (old, new) {
        (KeyValue::IdentifierSet(old), KeyValue::IdentifierSet(more))
        | (KeyValue::List(old), KeyValue::List(more)) => {
            for element in more {
                if !old.contains(&element) {
                    old.push(element);
                }
            }
        }
        (old, new) => *old = new,
    }
}

fn set_sound_parameters(old: &mut Vec<(String, String)>, more: Vec<(String, String)>) {
    for (name, value) in more {
        match old.iter_mut().find(|(n, _)| *n == name) {
            Some(entry) => entry.1 = value,
            None => old.push((name, value)),
        }
    }
}

/// D13: both keys write the one "disappears on use" setting; the entry applied last wins.
fn store_disappears(item: &mut ItemScript, new: KeyValue, from_keep_on_deplete: bool) {
    let KeyValue::Boolean(value) = new else {
        return;
    };
    if let Some(id) = find_item_key(DISAPPEARS_KEY) {
        item.values[id.slot()] = Some(KeyValue::Boolean(value != from_keep_on_deplete));
    }
}

/// D10: at most the integer part of (50 minus the weight applied so far).
fn limited_capacity(item: &ItemScript, new: KeyValue) -> KeyValue {
    let KeyValue::Integer(capacity) = new else {
        return new;
    };
    let weight = match find_item_key(WEIGHT_KEY).and_then(|id| item.script_value(id)) {
        Some(KeyValue::Number(weight)) => *weight,
        _ => DEFAULT_WEIGHT,
    };
    let limit = (CAPACITY_WEIGHT_LIMIT - weight).trunc();
    KeyValue::Integer(capacity.min(limit as i32))
}
