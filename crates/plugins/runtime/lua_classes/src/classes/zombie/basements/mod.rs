//! The classes of the package `zombie.basements`, one file per class.

#[path = "Basements.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod basements;
#[path = "BasementsV1.rs"]
pub mod basements_v1;
