//! The Lua-visible classes, one file per class, and the generator of the placeholders for every other name.
//!
//! The Lua-visible API is the set of classes, class tables, global functions and events the shipped Lua and mods call (about 1,044
//! classes in the pinned build). This crate is where they live; the host that boots the Lua and fires the events is `pz-lua-api`,
//! which depends on this crate.
//!
//! - [`classes`]: the hand-written classes, **one file per class**, in folders after the package of the class (`zombie`, `java`,
//!   `fmod`; `globals` holds the files of global functions). Only the classes and methods that are implemented are written down here.
//! - [`registry`]: the list of those files, in registration order.
//! - [`logic`]: the generator. [`logic::surface`] reads the list of the install (`.local/lua-api/surface.txt`, game interface data, never
//!   committed); [`logic::install`] registers every class, class table, global function and event of it with the VM as a placeholder
//!   ([`logic::stubs`]: logs "not implemented yet" and returns nothing) and puts the hand-written classes over them. Without the list
//!   the crate builds and works with the hand-written classes alone.
//! - [`sim_api`]: [`sim_api::SimApi`], the hand-written classes over one world, ready to install.
//! - [`support`]: what the class files share: the host (the world, the object table), the class builder, the targets, the option
//!   and enum books, the sound state.
//!
//! How to add a class: README.md of this crate. Design: docs/design/lua.md, "Where the API list lives" and "The class crate".

pub mod classes;
pub mod logic;
pub mod registry;
pub mod sim_api;
pub mod support;

pub use logic::install::{
	Installed, InstalledClass, install_surface, install_surface_in, install_surface_with,
};
pub use logic::stubs::{NotYetLog, PlaceholderStyle};
pub use logic::surface::{
	ClassEntry, ClassTableEntry, ConstantEntry, FiredEvent, FunctionOrigin, GlobalFunctionEntry,
	Member, MemberKind, ShapeEntry, SignatureEntry, SurfaceError, SurfaceList,
};
pub use support::handles::{CHARACTER_KIND, character_bits, character_of, handle_status};
