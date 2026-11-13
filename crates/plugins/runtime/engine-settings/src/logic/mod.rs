//! The pure part of the crate.
//!
//! - [`owners`]: the declarations of every plugin, listed once.
//! - [`registry`]: the registry made of them.
//! - [`resolve`]: the settings of a run against that registry.
//! - [`catalog`]: the text of `pzr settings list`, the stock options and the engine settings in two sections.

pub mod catalog;
pub mod owners;
pub mod registry;
pub mod resolve;
