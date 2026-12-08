//! Wearing an outfit: choosing among the alternatives, the chance of each garment, default clothing, the look of
//! each garment and where it goes. spec: data.clothing.outfits.001 O3 to O11, D4.
//!
//! The draws come from the caller's [`WorldRng`]; parity with the original is statistical, so the order of draws
//! is ours.

pub mod colour;
pub mod defaults;
pub mod location_groups;
pub mod locations;
pub mod make_up;
pub mod pinned;
pub mod scripts;
pub mod worn;

mod choose;
mod dresser;

pub use dresser::{DressSettings, Dresser};
