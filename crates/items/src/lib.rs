//! Items, containers, inventory, weight, fluids, food and crafting recipes.
//!
//! The rules of `spec/sim/items-containers.md` as plain Rust, one module per rule family:
//!
//! - [`weights`], [`capacity`], [`room`]: item weight when loose, held and worn; container capacity and its traits;
//!   whether an item fits (W, C, R).
//! - [`inventory`]: items and containers that hold each other, a character's hands and worn bag, and the transfer
//!   rules that need them (W2, W6, R4, R6, R7).
//! - [`food`]: freshness, values by state, weight and aging (F1 to F5). [`drainable`]: uses and weight (D).
//!   [`condition`]: condition and its limits (K). [`fluids`]: fluid containers (L).
//! - [`quirks`]: one switch for each kept oddity of the original (docs/parity/fixes.md Q083 to Q087).
//!
//! [`environment`]: the loaded item scripts and fluids that make items by name.
//!
//! [`tunables`]: the numbers a Lua mod can change, copied once from `ZomboidGlobals` at start-up (spec tunable-constants).
//!
//! Also the rules that follow from an item's parsed script ([`loot`], [`use_rules`]) and the amount of fluid a
//! new container holds ([`fluid_spawn`]). The scripts are read by `pz-data-items`, which keeps the raw values; the rules
//! here take a parsed [`pz_data_items::items::ItemScript`] and return the derived value.
//!
//! The weight a moveable item takes from its world sprite (item-derived-properties D22) is [`moveable_weight`].
//!
//! Not here (other specs or source only): the hotbar tag exception to W5, weapon ammunition as contents, world and vehicle container rules, powered fridges,
//! frozen food, cooking and burning over time.

pub mod capacity;
pub mod condition;
pub mod drainable;
pub mod environment;
pub mod fluid_spawn;
pub mod fluids;
pub mod food;
pub mod inventory;
pub mod loot;
pub mod moveable_weight;
pub mod quirks;
pub mod room;
mod script_values;
pub mod tunables;
pub mod use_rules;
pub mod weapon;
pub mod weights;

#[cfg(test)]
mod test_support;
