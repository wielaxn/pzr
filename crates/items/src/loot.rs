//! Where an item turns up as loot (spec: item-derived-properties.md D1 to D9 and D11): the loot flags, the loot
//! type and whether the item ignores the zombie density.
//!
//! Display categories compare case-sensitively as written; tags and item types in their stored lowercase
//! `base:` form.

use pz_data::items::ItemScript;
use pz_data::items::PropertyValue;

const FOOD_TYPE: &str = "base:food";
const NORMAL_TYPE: &str = "base:normal";
const WEAPON_TYPE: &str = "base:weapon";
const WEAPON_PART_TYPE: &str = "base:weaponpart";
const KEY_TYPE: &str = "base:key";
const KEYRING_TYPE: &str = "base:keyring";
const CONTAINER_TYPE: &str = "base:container";
const LITERATURE_TYPE: &str = "base:literature";
const CLOTHING_TYPE: &str = "base:clothing";

/// `getDaysFresh` when the key is absent: such food is canned food (D9.3).
const NEVER_ROTS_DAYS: i32 = 1_000_000_000;

/// The loot flags of an item (D1 to D8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LootFlags {
    pub memento: bool,
    pub cookware: bool,
    pub material: bool,
    pub farming: bool,
    pub tool: bool,
    pub survival_gear: bool,
    pub medical: bool,
    pub mechanics: bool,
}

/// D1 to D8.
pub fn loot_flags(item: &ItemScript) -> LootFlags {
    LootFlags {
        memento: item.has_tag("base:ismemento") || item.category_is(&["Memento"]),
        cookware: item.category_is(&["CookingWeapon", "Cooking"]),
        material: item.category_is(&["MaterialWeapon", "Material"]),
        farming: item.category_is(&["GardeningWeapon", "Gardening"])
            || item.has_tag("base:farmingloot"),
        tool: item.category_is(&["ToolWeapon", "Tool"]),
        survival_gear: item.key_is_true("survivalgear")
            || item.category_is(&[
                "FishingWeapon",
                "Fishing",
                "Trapping",
                "Camping",
                "FireSource",
            ]),
        medical: item.key_is_true("medical") || item.category_is(&["FirstAid", "FirstAidWeapon"]),
        mechanics: item.key_is_true("mechanicsitem")
            || item.category_is(&["VehicleMaintenance", "VehicleMaintenanceWeapon"]),
    }
}

/// D9: the loot type, the first rule that applies.
pub fn loot_type(item: &ItemScript) -> &'static str {
    let flags = loot_flags(item);
    if item.name() == "Generator" || item.has_tag("base:generator") {
        return "Generator";
    }
    let by_flag = [
        (flags.memento, "Memento"),
        (flags.medical, "Medical"),
        (flags.mechanics, "Mechanics"),
        (flags.material, "Material"),
        (flags.farming, "Farming"),
        (flags.tool, "Tool"),
        (flags.cookware, "Cookware"),
        (flags.survival_gear, "SurvivalGears"),
    ];
    if let Some((_, loot)) = by_flag.iter().find(|(flag, _)| *flag) {
        return loot;
    }
    loot_type_by_kind(item)
}

/// D9 steps 3 to 11.
fn loot_type_by_kind(item: &ItemScript) -> &'static str {
    if item.is_type(FOOD_TYPE) || item.category_is(&["Food"]) {
        return food_loot_type(item);
    }
    if item.category_is(&["Ammo"])
        || item.has_tag("base:ammocase")
        || (item.is_type(NORMAL_TYPE) && has_ammo_type(item))
    {
        return "Ammo";
    }
    let ranged = item.key_is_true("ranged");
    if item.is_type(WEAPON_TYPE) && !ranged {
        return "Weapon";
    }
    if item.is_type(WEAPON_PART_TYPE)
        || (item.is_type(WEAPON_TYPE) && ranged)
        || item.has_tag("base:firearmloot")
    {
        return "RangedWeapon";
    }
    if item.is_type(KEY_TYPE) || item.is_type(KEYRING_TYPE) || item.has_tag("base:keyring") {
        return "Key";
    }
    if item.capacity() > 0 || item.is_type(CONTAINER_TYPE) || item.category_is(&["Bag"]) {
        return "Container";
    }
    loot_type_by_reading_or_wearing(item)
}

fn loot_type_by_reading_or_wearing(item: &ItemScript) -> &'static str {
    if item.category_is(&["SkillBook"]) {
        "SkillBook"
    } else if item.category_is(&["RecipeResource"]) {
        "RecipeResource"
    } else if item.is_type(LITERATURE_TYPE) {
        "Literature"
    } else if item.is_type(CLOTHING_TYPE) {
        "Clothing"
    } else if item.key_text("mediacategory").is_some() {
        "Media"
    } else {
        "Other"
    }
}

/// D9.3: fresh food is `Food`; canned or never-rotting food, and food-category items of other types, are
/// `CannedFood`.
fn food_loot_type(item: &ItemScript) -> &'static str {
    let days_fresh = match item.property_of_key("daysfresh") {
        Some(PropertyValue::Integer(days)) => days,
        _ => NEVER_ROTS_DAYS,
    };
    let fresh =
        item.is_type(FOOD_TYPE) && !item.key_is_true("cannedfood") && days_fresh != NEVER_ROTS_DAYS;
    if fresh { "Food" } else { "CannedFood" }
}

fn has_ammo_type(item: &ItemScript) -> bool {
    item.key_text("ammotype").is_some()
}

/// D11.
pub fn ignores_zombie_density(item: &ItemScript) -> bool {
    item.is_type(FOOD_TYPE) || item.has_tag("base:ignorezombiedensity") || loot_flags(item).memento
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one;

    #[test]
    fn loot_type_takes_the_first_rule_that_applies() {
        let l = one(
            "module T { item Generator { } item M { DisplayCategory = Memento, Medical = true, } \
             item Md { Medical = true, DisplayCategory = Tool, } item F { ItemType = food, DaysFresh = 3, } \
             item Cf { ItemType = food, } item W { ItemType = weapon, } item R { ItemType = weapon, Ranged = true, } \
             item Bag { Capacity = 5, ItemType = clothing, } item Cl { ItemType = clothing, } item O { } \
             item Low { DisplayCategory = tool, } }",
        );
        let loot = |t: &str| loot_type(l.catalog.get(t).unwrap());
        let expected = [
            ("T.Generator", "Generator"),
            ("T.M", "Memento"),
            ("T.Md", "Medical"),
            ("T.F", "Food"),
            ("T.Cf", "CannedFood"),
            ("T.W", "Weapon"),
            ("T.R", "RangedWeapon"),
            ("T.Bag", "Container"),
            ("T.Cl", "Clothing"),
            ("T.O", "Other"),
            ("T.Low", "Other"),
        ];
        for (full_type, loot_type) in expected {
            assert_eq!(loot(full_type), loot_type, "{full_type}");
        }
    }
}
