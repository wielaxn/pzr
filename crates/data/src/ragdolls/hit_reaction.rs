//! Physics hit reaction scripts: the push a body part gets when a bullet or a blast hits (spec ragdolls.md P1 to
//! P5).

use crate::items::ItemCatalog;
use crate::script::ScriptSwitches;

use super::definitions::read_entries;
use super::values::float;

/// F2: the number of body parts, so the number of forward and of upward values a block may give.
pub const BODY_PART_COUNT: usize = 11;

/// P1: a key that contains this text (lower case) gives the next forward value.
const FORWARD_KEY_TEXT: &str = "impulse_";
/// P1: a key that contains this text (exact case) gives the next upward value.
const UPWARD_KEY_TEXT: &str = "upwardImpulse_";
/// P4: the forward value when no record matches.
pub const DEFAULT_FORWARD_IMPULSE: f32 = 80.0;
/// P4: the upward value when no record matches.
pub const DEFAULT_UPWARD_IMPULSE: f32 = 40.0;
/// P2: the namespace of the registered ammo types.
const AMMO_NAMESPACE: &str = "base";
/// P2: the registered ammo type names (stock).
const AMMO_TYPES: [&str; 10] = [
    "bullets_3030",
    "bullets_308",
    "bullets_357",
    "bullets_38",
    "bullets_44",
    "bullets_45",
    "bullets_556",
    "bullets_9mm",
    "cap_gun_cap",
    "shotgun_shells",
];
/// P2: the full type given to a name that is no item.
const UNKNOWN_MODULE: &str = "???";

/// What one hit reaction block is about (P2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HitSource {
    /// A registered ammo type, written `base:<name>`.
    AmmoType(String),
    /// An item, by full type (what a weapon's physics object names).
    Item(String),
}

/// The values one definition gave: eleven forward and eleven upward impulses, in body part order (F2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitReactionValues {
    pub forward: [f32; BODY_PART_COUNT],
    pub upward: [f32; BODY_PART_COUNT],
}

/// One record of the global list (P3).
#[derive(Debug, Clone, PartialEq)]
pub struct HitReactionRecord {
    pub source: HitSource,
    pub values: HitReactionValues,
}

/// P1: reads the entries of one definition. A twelfth forward or twelfth upward value fails it.
pub fn read_values(text: &str, switches: &mut ScriptSwitches) -> Result<HitReactionValues, String> {
    let mut values = HitReactionValues {
        forward: [0.0; BODY_PART_COUNT],
        upward: [0.0; BODY_PART_COUNT],
    };
    let (mut forward_count, mut upward_count) = (0, 0);
    read_entries(text, switches, |key, value| {
        let (slots, count) = if key.contains(FORWARD_KEY_TEXT) {
            (&mut values.forward, &mut forward_count)
        } else if key.contains(UPWARD_KEY_TEXT) {
            (&mut values.upward, &mut upward_count)
        } else {
            return Ok(());
        };
        let slot = slots
            .get_mut(*count)
            .ok_or_else(|| format!("{key}: more than {BODY_PART_COUNT} values"))?;
        *slot = float(key, value)?;
        *count += 1;
        Ok(())
    })?;
    Ok(values)
}

/// P2: what a block name stands for: an ammo type when the name is one, else an item resolved by the item rules
/// (a name with a dot is kept; otherwise the module's item, then any module's item, else `???.<name>`).
pub fn source_of(module: &str, name: &str, items: &ItemCatalog) -> HitSource {
    if AMMO_TYPES.contains(&name) {
        return HitSource::AmmoType(format!("{AMMO_NAMESPACE}:{name}"));
    }
    HitSource::Item(item_full_type(module, name, items))
}

fn item_full_type(module: &str, name: &str, items: &ItemCatalog) -> String {
    if name.contains('.') {
        return name.to_owned();
    }
    let in_module = format!("{module}.{name}");
    if items.get(&in_module).is_some() {
        return in_module;
    }
    items
        .all()
        .iter()
        .find(|item| item.name() == name)
        .map_or_else(
            || format!("{UNKNOWN_MODULE}.{name}"),
            |item| item.full_type(),
        )
}

/// What hit the body: an ammo type, or a weapon's physics object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitBy<'a> {
    AmmoType(&'a str),
    PhysicsObject(&'a str),
}

/// P4: the first record for the ammo type or the physics object gives the forward and upward impulse of a body
/// part; with no record they are 80 and 40.
pub fn impulses_for(
    records: &[HitReactionRecord],
    hit_by: HitBy<'_>,
    body_part: usize,
) -> (f32, f32) {
    let found = records
        .iter()
        .find(|record| match (hit_by, &record.source) {
            (HitBy::AmmoType(id), HitSource::AmmoType(own)) => own == id,
            (HitBy::PhysicsObject(full_type), HitSource::Item(own)) => own == full_type,
            _ => false,
        });
    match (found, body_part < BODY_PART_COUNT) {
        (Some(record), true) => (
            record.values.forward[body_part],
            record.values.upward[body_part],
        ),
        _ => (DEFAULT_FORWARD_IMPULSE, DEFAULT_UPWARD_IMPULSE),
    }
}
