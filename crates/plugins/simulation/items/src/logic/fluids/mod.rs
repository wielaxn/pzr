//! Fluid containers (spec: sim/items-containers.md "Fluid containers", rules L1 to L8; ledger sim.items.fluid.001 to
//! .004). Fluid definitions are the data of `spec/data/fluids.md`, read by `pz-data-items` and gathered into a
//! [`FluidBook`] here; amounts and capacities are 32-bit floats in litres.

mod blend;
mod book;
mod container;
mod drink;
mod initial_fill;
mod transfer;

pub use book::{FluidBook, FluidId, FluidInfo, PROPERTY_COUNT};
pub use container::{FluidContainer, FluidEntry, MAX_FLUID_KINDS};
pub use drink::Drink;
pub use initial_fill::fill_new_item;
pub use transfer::{can_transfer, transfer};

#[cfg(test)]
mod tests;
