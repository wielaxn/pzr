//! Filling a container from the loot distribution tables (spec: sim/loot-decay.md L1 to L13; loot-spawning LT1 to LT8): which lists a container is
//! rolled for, the chance of each entry under the sandbox options, the pick of a named list by the room's counters, the capacity stop, and the plan
//! of items a fill gives. Pure rules: the tables, the items and the container's surroundings come in through types and traits, and the caller makes
//! the items.

mod book;
mod chance;
mod counters;
mod items;
mod java_order;
mod options;
mod place;
mod plan;
mod procedural;
mod resolve;
mod roll;
mod state;
mod tables;

pub use book::LootBook;
pub use counters::{RoomCounters, RoomKey};
pub use items::{CatalogItems, GunLoot, LootItem, LootItems};
pub use options::{GENERATOR_KIND, KIND_OPTIONS, KindMultipliers, LootOptions};
pub use place::{FillPlace, RoomRef};
pub use plan::{BagRequest, FillRequest, plan_bag_fill, plan_fill};
pub use roll::PlannedItem;
pub use state::{SpawnedItem, give_state_at_spawn, load_magazine};
pub use tables::{
	ALL_CONTAINERS, ContainerList, GENERIC_ROOM, ItemEntry, ListFlags, LootTables, NamedChoice,
	OTHER_CONTAINERS, PlainList, RoomTable,
};
