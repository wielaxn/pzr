//! Items, containers, inventory, weight, fluids, food and loot rules.
//!
//! - [`logic`]: the rules of `spec/sim/items-containers.md` as plain Rust, one module per rule family; the modules keep their paths below (`pz_items::inventory::ItemStore`), so every reader of the rules reads
//!   the same way.
//! - [`ecs`]: [`ItemsPlugin`] and the resources it gives an app: the [`ItemStore`] (every item and container, characters'
//!   inventories included), the [`FluidTanks`], the [`ItemData`] (the loaded item scripts and fluids) and the [`AcceptRule`].
//!
//! The Items stage has no rule of its own: the original's items change when something calls them (a character picks one up, a
//! script makes one), not once per tick, so no system is registered; the characters' systems read and write the store.

pub mod ecs;
pub mod logic;

pub use ecs::plugin::ItemsPlugin;
pub use ecs::resources::accept_rule::AcceptRule;
pub use ecs::resources::item_data::ItemData;
pub use logic::fluid_tanks::{FluidTankId, FluidTanks};
pub use logic::inventory::ItemStore;
pub use logic::{
	capacity, clothing_cover, clothing_looks, condition, drainable, environment, fluid_spawn,
	fluid_tanks, fluids, food, inventory, loot, loot_fill, moveable_weight, quirks, reading, room,
	switches, tunables, use_rules, weapon, weights,
};
