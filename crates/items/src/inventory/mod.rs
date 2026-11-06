//! Items and the containers that hold them, a character's hands and worn bag, and the rules that need them to see
//! each other: contents weight (W2), carried weight (W6), the effective capacity of a bag (C2, C3), room for an
//! item (R1 to R7) and adding without a room check (R6). Spec: sim/items-containers.md.
//!
//! Everything lives in an [`ItemStore`]; items and containers are named by [`ItemId`] and [`ContainerId`], so a
//! bag holds its inner container and the container knows its bag without owning pointers.

mod acceptor;
mod capacity_reads;
mod character;
mod container;
mod ids;
mod item;
mod store;
mod weight_reads;

#[cfg(test)]
mod tests;

pub use acceptor::{AcceptAnything, ItemAcceptor};
pub use character::{CharacterTraits, NEW_CHARACTER_MAX_WEIGHT};
pub use container::{BACK_LOCATION, Carrying, Container, Holder, WornItem};
pub use ids::{ContainerId, ItemId};
pub use item::{Item, ItemCategory, ItemKind};
pub use store::ItemStore;
