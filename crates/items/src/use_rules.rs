//! What happens when an item is used (spec: item-derived-properties.md D12 to D15): spices, using an item up, the
//! skill an item trains and the discomfort of wearing it.

use pz_data::items::{ItemScript, KeyValue, PropertyValue};

const FOOD_TYPE: &str = "base:food";
const DRAINABLE_TYPE: &str = "base:drainable";

/// `getLevelSkillTrained` meaning "trains no skill" (D14).
const NO_SKILL_LEVEL: i32 = -1;

/// D12: every food item is a spice; a drainable item is when `Spice` is true.
pub fn is_spice(item: &ItemScript) -> bool {
    item.is_type(FOOD_TYPE) || (item.is_type(DRAINABLE_TYPE) && item.key_is_true("spice"))
}

/// D13: the item disappears when used up (default true); `isKeepOnDeplete` is the opposite.
pub fn disappears_on_use(item: &ItemScript) -> bool {
    !matches!(
        item.key_value("disappearonuse"),
        Some(KeyValue::Boolean(false))
    )
}

/// D14: `getLevelSkillTrained`.
pub fn skill_level_trained(item: &ItemScript) -> i32 {
    item.key_integer("lvlskilltrained")
        .unwrap_or(NO_SKILL_LEVEL)
}

/// D14: `getMaxLevelTrained`.
pub fn max_skill_level_trained(item: &ItemScript) -> i32 {
    let level = skill_level_trained(item);
    if level == NO_SKILL_LEVEL {
        return NO_SKILL_LEVEL;
    }
    let levels = match item.property_of_key("numlevelstrained") {
        Some(PropertyValue::Integer(levels)) => levels,
        _ => 1,
    };
    level.saturating_add(levels)
}

/// D15: `DiscomfortModifier` times the sandbox discomfort factor, rounded to a 32-bit float.
pub fn discomfort_modifier(item: &ItemScript, discomfort_factor: f64) -> f32 {
    if discomfort_factor <= 0.0 {
        return 0.0;
    }
    let modifier = match item.key_value("discomfortmodifier") {
        Some(KeyValue::Number(value)) => *value,
        _ => 0.0,
    };
    (f64::from(modifier) * discomfort_factor) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::one;

    #[test]
    fn keep_on_deplete_and_disappear_on_use_are_one_setting_last_entry_wins() {
        let l = one("module T { item A { } item B { KeepOnDeplete = true, } \
             item C { DisappearOnUse = false, KeepOnDeplete = false, } }");
        let disappears = |t: &str| disappears_on_use(l.catalog.get(t).unwrap());
        assert!(disappears("T.A") && !disappears("T.B") && disappears("T.C"));
    }

    #[test]
    fn every_food_item_is_a_spice_and_drainables_only_when_set() {
        let l = one(
            "module T { item F { ItemType = food, Spice = false, } item D { ItemType = drainable, Spice = true, } \
             item N { ItemType = normal, Spice = true, } }",
        );
        let spice = |t: &str| is_spice(l.catalog.get(t).unwrap());
        assert!(spice("T.F") && spice("T.D") && !spice("T.N"));
    }

    #[test]
    fn skill_levels_and_discomfort() {
        let l = one(
            "module T { item A { LvlSkillTrained = 2, NumLevelsTrained = 3, DiscomfortModifier = 0.1, } item B { } }",
        );
        let a = l.catalog.get("T.A").unwrap();
        assert_eq!((skill_level_trained(a), max_skill_level_trained(a)), (2, 5));
        assert_eq!(f64::from(discomfort_modifier(a, 0.8)), 0.07999999821186066);
        assert_eq!(discomfort_modifier(a, 0.0), 0.0);
        let b = l.catalog.get("T.B").unwrap();
        assert_eq!(
            (skill_level_trained(b), max_skill_level_trained(b)),
            (-1, -1)
        );
    }
}
