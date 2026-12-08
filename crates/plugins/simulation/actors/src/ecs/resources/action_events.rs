//! The animation events of this update that the running timed action of a character may want (spec timed-actions TA13).

use pz_entities::hecs::Entity;

/// One animation event of a character, as its action's `animEvent` receives it.
#[derive(Debug, Clone, PartialEq)]
pub struct ActionEvent {
	pub character: Entity,
	pub name: String,
	pub parameter: String,
}

/// The events the animation nodes fired in the last Animation stage, in the order they fired. The animation plugin replaces the list in every
/// update; the Lua host hands each event to the head action of its character and leaves the list as it is.
#[derive(Debug, Default)]
pub struct ActionEvents(pub Vec<ActionEvent>);
