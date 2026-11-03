//! Fixed names craft recipes check against: input and output flags, recipe groups (spec craft-recipes.md P2, P6,
//! P7) and the perk list (`spec/data/perks.tsv`, R7).

use std::sync::OnceLock;

/// P6: the registered input flag names (compared case-sensitively).
const INPUT_FLAGS: [&str; 69] = [
    "HandcraftOnly",
    "AutomationOnly",
    "IsFull",
    "NotFull",
    "ItemIsUses",
    "ItemIsFluid",
    "ItemIsEnergy",
    "IsEmpty",
    "NotEmpty",
    "Prop1",
    "Prop2",
    "ToolLeft",
    "ToolRight",
    "IsDamaged",
    "IsUndamaged",
    "IsWholeFoodItem",
    "IsEmptyContainer",
    "IsUncookedFoodItem",
    "IsCookedFoodItem",
    "IsNotDull",
    "IsHeadPart",
    "IsSharpenable",
    "DontPutBack",
    "InheritColor",
    "InheritCondition",
    "InheritEquipped",
    "InheritSharpness",
    "InheritHeadCondition",
    "MayDegrade",
    "MayDegradeLight",
    "MayDegradeVeryLight",
    "MayDegradeHeavy",
    "SharpnessCheck",
    "InheritUses",
    "InheritUsesAndEmpty",
    "InheritFood",
    "InheritFoodAge",
    "InheritCooked",
    "InheritModelVariation",
    "InheritWeight",
    "InheritName",
    "InheritFreezingTime",
    "DontInheritCondition",
    "AllowFrozenItem",
    "AllowRottenItem",
    "NoBrokenItems",
    "AllowDestroyedItem",
    "IsWorn",
    "IsNotWorn",
    "InheritAmmunition",
    "CopyClothing",
    "AllowFavorite",
    "InheritFavorite",
    "FakeOutput",
    "DontReplace",
    "CanBeDoneFromFloor",
    "ItemCount",
    "IsExclusive",
    "RecordInput",
    "DontRecordInput",
    "ResearchInput",
    "IsBlunt",
    "HasOneUse",
    "HasNoUses",
    "IsSealed",
    "IsNotSealed",
    "Unseal",
    "EquipSecondary",
    "SetActivated",
];

/// P7: the registered output flag names.
const OUTPUT_FLAGS: [&str; 12] = [
    "HandcraftOnly",
    "AutomationOnly",
    "IsEmpty",
    "ForceEmpty",
    "AlwaysFill",
    "RespectCapacity",
    "IsBlunt",
    "HasOneUse",
    "HasNoUses",
    "DontInheritCondition",
    "EquipSecondary",
    "SetActivated",
];

/// P2: the registered recipe group names (stock uses this one).
const RECIPE_GROUPS: [&str; 1] = ["OpenBox"];

const PERK_TABLE: &str = include_str!("../../../../spec/data/perks.tsv");

pub fn is_input_flag(name: &str) -> bool {
    INPUT_FLAGS.contains(&name)
}

pub fn is_output_flag(name: &str) -> bool {
    OUTPUT_FLAGS.contains(&name)
}

/// The registered recipe group a text names, if any.
pub fn recipe_group(name: &str) -> Option<&'static str> {
    RECIPE_GROUPS.iter().copied().find(|g| *g == name)
}

/// One perk of the perk list (R7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perk {
    pub id: String,
    /// Translation key of the perk's name in `IG_UI.json`.
    pub name_key: String,
}

/// The perk list in its order.
pub fn perks() -> &'static [Perk] {
    static PERKS: OnceLock<Vec<Perk>> = OnceLock::new();
    PERKS.get_or_init(|| {
        table_rows(PERK_TABLE)
            .filter_map(|cols| match cols[..] {
                [_, id, key] => Some(Perk {
                    id: id.to_owned(),
                    name_key: key.to_owned(),
                }),
                _ => None,
            })
            .collect()
    })
}

/// The position of a perk id in the perk list (ids compare exactly, P3).
pub fn perk_index(id: &str) -> Option<usize> {
    perks().iter().position(|p| p.id == id)
}

/// T2: the hash value of a registered item tag (`base:hammer`); `None` for a name that is not a registered tag.
pub fn tag_hash(tag: &str) -> Option<u32> {
    crate::items::registered_tag_hash(tag)
}

/// Data rows of a spec TSV: comment lines and the header row left out.
pub(crate) fn table_rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    table
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .skip(1)
        .map(|line| line.split('\t').collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_read_their_rows() {
        assert_eq!(perks().len(), 42);
        assert_eq!(perk_index("Woodwork").map(|_| ()), Some(()));
        assert_eq!(perk_index("Carpentry"), None);
        assert!(tag_hash("base:no-such-tag").is_none());
        assert_eq!(INPUT_FLAGS.len(), 69);
    }

    #[test]
    fn flags_compare_case_sensitively() {
        assert!(is_input_flag("Prop1") && !is_input_flag("prop1"));
        assert!(is_output_flag("IsEmpty") && !is_output_flag("Prop1"));
    }
}
