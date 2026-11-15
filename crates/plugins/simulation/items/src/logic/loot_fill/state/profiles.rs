//! What the state rules ask about an item: read from its script and from the item as it was made.

use pz_data_items::items::{ComponentKind, ItemScript};

use super::{ClothingProfile, DrainableProfile, FoodProfile, GunProfile, ToolProfile};
use crate::logic::drainable::max_uses_for;
use crate::logic::food::Food;
use crate::logic::inventory::{Item, ItemClass};

/// LT11: the tag of an item that shows its condition.
const SHOWS_CONDITION_TAG: &str = "base:showcondition";
/// LT11: the tag of an item whose edge can be sharpened.
const SHARPENABLE_TAG: &str = "base:sharpenable";
/// LT11: the attribute of an item whose head wears separately.
const HEAD_CONDITION_ATTRIBUTE: &str = "HeadCondition";
/// LT16: the tag of a food no trash or worn list cooks.
const VERMIN_TAG: &str = "base:vermin";
/// LT16: the tag of a food that spawns cooked.
const SPAWNS_COOKED_TAG: &str = "base:spawncooked";
/// LT12: the tag of an item that is usually partly used.
const LESS_FULL_TAG: &str = "base:lessfull";
/// LT12: the tag of an item that spawns full unless it is in a laundry.
const SPAWNS_FULL_TAG: &str = "base:spawnfullunlesslaundry";

/// LT11: whether the item shows its condition: the tag, a head that wears, or a sharpenable item that is no weapon (a blade or a head to be fitted).
fn shows_condition(
	script: &ItemScript,
	class: ItemClass,
) -> bool {
	script.has_tag(SHOWS_CONDITION_TAG)
		|| has_head_condition(script)
		|| (class != ItemClass::Weapon && script.has_tag(SHARPENABLE_TAG))
}

fn has_head_condition(script: &ItemScript) -> bool {
	script.components().iter().filter(|component| component.kind == ComponentKind::Attributes).any(
		|component| component.attributes.iter().any(|(_, name)| *name == HEAD_CONDITION_ATTRIBUTE),
	)
}

pub(super) fn tool_of(
	script: &ItemScript,
	item: &Item,
) -> ToolProfile {
	ToolProfile {
		condition_max: item.condition().max(),
		hand_weapon: item.class() == ItemClass::Weapon,
		shows_condition: shows_condition(script, item.class()),
	}
}

// pzr:dev D521 an item that spawns full unless in a laundry is treated as an ordinary drainable, because the laundry rule is not measured
pub(super) fn drainable_of(
	script: &ItemScript,
	item: &Item,
) -> Option<DrainableProfile> {
	let drainable = item.drainable()?;
	Some(DrainableProfile {
		full_uses: max_uses_for(drainable.use_delta()),
		less_than_full: script.has_tag(LESS_FULL_TAG),
		spawns_full: script.has_tag(SPAWNS_FULL_TAG),
	})
}

pub(super) fn food_of(
	food: &Food,
	script: &ItemScript,
) -> FoodProfile {
	FoodProfile {
		can_rot: food.can_rot(),
		stale_age_days: food.stale_age_days(),
		rotten_age_days: food.rotten_age_days(),
		cookable: script.key_is_true("iscookable") && script.key_text("replaceoncooked").is_none(),
		vermin: script.has_tag(VERMIN_TAG),
		spawns_cooked: script.has_tag(SPAWNS_COOKED_TAG),
		already_cooked: food.is_cooked(),
	}
}

pub(super) fn clothing_of(
	script: &ItemScript,
	item: &Item,
) -> Option<ClothingProfile> {
	(item.class() == ItemClass::Clothing).then(|| ClothingProfile {
		condition_max: item.condition().max(),
		can_be_torn: script.list_key("bloodlocation").is_some_and(|words| !words.is_empty()),
	})
}

pub(super) fn gun_of(
	script: &ItemScript,
	item: &Item,
) -> Option<GunProfile> {
	(item.class() == ItemClass::Weapon && script.key_text("ammotype").is_some()).then(|| {
		GunProfile {
			max_ammo: item.fields().max_ammo(),
			takes_magazine: script.key_text("magazinetype").is_some(),
		}
	})
}
