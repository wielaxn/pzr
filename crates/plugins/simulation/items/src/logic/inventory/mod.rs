//! Items and the containers that hold them, a character's hands and worn bag, and the rules that need them to see
//! each other: contents weight (W2), carried weight (W6), the effective capacity of a bag (C2, C3), room for an
//! item (R1 to R7) and adding without a room check (R6). Spec: sim/items-containers.md.
//!
//! Everything lives in an [`ItemStore`]; items and containers are named by [`ItemId`] and [`ContainerId`], so a
//! bag holds its inner container and the container knows its bag without owning pointers.

mod acceptor;
mod add_check;
mod attached;
mod capacity_reads;
mod character;
mod container;
mod creation_fields;
mod dropping;
mod fields;
mod flags;
mod floor;
mod hands;
mod heavy;
mod id_lookup;
mod ids;
mod item;
mod item_class;
mod item_search;
mod placement;
mod remove_by_text;
mod removal;
mod script_facts;
mod script_models;
mod search;
mod store;
mod type_query;
mod type_text;
mod uses;
mod visual;
mod weight_reads;
mod wear_rules;
mod worn;

#[cfg(test)]
mod container_tests;
#[cfg(test)]
mod finder_tests;
#[cfg(test)]
mod slot_tests;
#[cfg(test)]
mod tests;

pub use acceptor::{AcceptAnything, ItemAcceptor};
pub use add_check::AddCheck;
pub use attached::{AttachedEntry, AttachedList};
pub use character::{CharacterTraits, NEW_CHARACTER_MAX_WEIGHT};
pub use container::{BACK_LOCATION, Carrying, Container, Holder, WornItem};
pub use creation_fields::{CreationFields, NO_MODEL_INDEX, UNTINTED};
pub use dropping::HandDrop;
pub use fields::{ItemFields, UNSET_KEY_ID};
pub use floor::{FloorItem, FloorSquare};
pub use hands::{Hand, HandChange};
pub use ids::{ContainerId, ItemId};
pub use item::{Item, ItemKind};
pub use item_class::ItemClass;
pub use item_search::{BrokenItems, ItemSearch, Wanted};
pub use placement::CHAIN_LEVELS;
pub use remove_by_text::TextRemoval;
pub use search::SearchScope;
pub use script_facts::{FluidContainerFacts, ScriptFacts};
pub use script_models::ScriptModels;
pub use store::{ITEM_ID_MAX, ITEM_ID_MIN, ItemStore};
pub use visual::ItemVisual;
pub use wear_rules::{NoWearRules, WearRules};
