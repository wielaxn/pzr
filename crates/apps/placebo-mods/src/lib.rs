//! Placebo mods: Rust plugins that sit on the public API of the simulation plugins and change nothing, or one small thing, to show
//! what a Rust mod can do and where it is stopped (ecs.md section 41).
//!
//! Each module is one mod, a plugin that a build adds after the simulation's own:
//!
//! - [`spectator`]: reads positions and minds after the Vision stage and writes nothing the simulation keeps.
//! - [`region_order`]: replaces the zombies' route walking with a version that walks them chunk by chunk and hands on the same.
//! - [`senses`]: replaces the zombies' hearing with a deaf one and with one that hears further.
//! - [`slow_metabolism`]: replaces the body statistics' update with one that runs at half the pace.
//! - [`reaction_tally`]: a system ordered between two systems of the zombies.
//! - [`broken`]: mods that must not make a plan, one for each way a replacement or an ordering can be wrong.
//!
//! The crate depends on the plugins' exported items only; every item it could not reach is listed in ecs.md section 41.

pub mod broken;
pub mod reaction_tally;
pub mod region_order;
pub mod senses;
pub mod slow_metabolism;
pub mod spectator;
