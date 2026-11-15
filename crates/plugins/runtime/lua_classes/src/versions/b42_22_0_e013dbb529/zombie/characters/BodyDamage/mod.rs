//! The classes of the package `zombie.characters.BodyDamage`, one file per class.

#[path = "BodyDamage.rs"]
#[allow(
	clippy::module_inception,
	reason = "the module mirrors the Lua package and the class of the same name"
)]
pub mod body_damage;
#[path = "BodyPart.rs"]
pub mod body_part;
#[path = "Fitness.rs"]
pub mod fitness;
#[path = "Nutrition.rs"]
pub mod nutrition;
#[path = "Thermoregulator.rs"]
pub mod thermoregulator;
#[path = "Thermoregulator_ThermalNode.rs"]
pub mod thermal_node;
