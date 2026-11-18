//! The item rules, pure: weights, container capacity, room for an item, the item store, food, drainables, condition, fluids, loot.

pub mod capacity;
pub mod clothing_cover;
pub mod clothing_looks;
pub mod condition;
pub mod drainable;
pub mod environment;
pub mod firearm_state;
pub mod fluid_spawn;
pub mod fluid_tanks;
pub mod fluids;
pub mod food;
pub mod inventory;
pub mod loot;
pub mod loot_fill;
pub mod moveable_weight;
pub mod quirks;
pub mod reading;
pub mod room;
mod script_values;
pub mod switches;
pub mod tunables;
pub mod use_rules;
pub mod weapon;
pub mod weapon_wear;
pub mod weights;

#[cfg(test)]
mod creation_tests;
#[cfg(test)]
mod test_support;
