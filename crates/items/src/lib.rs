//! Items, containers, inventory, weight, fluids, food and crafting recipes.
//!
//! So far: the rules that follow from an item's parsed script ([`loot`], [`use_rules`]) and the amount of fluid a
//! new container holds ([`fluid_spawn`]). The scripts are read by `pz-data`, which keeps the raw values; the rules
//! here take a parsed [`pz_data::items::ItemScript`] and return the derived value.

pub mod fluid_spawn;
pub mod loot;
pub mod use_rules;

#[cfg(test)]
mod test_support;
