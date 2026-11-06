//! What can go wrong when a caller asks the simulation for something.

use std::fmt;

use pz_entities::{EntityError, EntityKind};

/// A request the simulation cannot carry out.
#[derive(Debug, Clone, PartialEq)]
pub enum SimError {
	/// The handle names no live entity of the expected kind, or the entity lacks a character component.
	Entity(EntityError),
	/// A day length must be a positive number of real minutes.
	InvalidDayLength(f64),
	/// Items were asked for but this world was made without item scripts.
	NoItemData,
	/// The item scripts have no item of this full type, or another item rule refused.
	Item(String),
	/// A combat rule was asked about a character that holds no weapon in the primary hand.
	NoWeapon,
	/// The item is not a weapon (it has no weapon numbers in its script).
	NotAWeapon,
	/// A route was asked for by a character of a kind whose routes are not measured (only zombies and players are).
	NoRouteRules(EntityKind),
}

impl fmt::Display for SimError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			SimError::Entity(error) => write!(f, "entity: {error}"),
			SimError::InvalidDayLength(minutes) => {
				write!(f, "a day of {minutes} real minutes is not a day length")
			}
			SimError::NoItemData => write!(f, "this world has no item scripts loaded"),
			SimError::Item(reason) => write!(f, "{reason}"),
			SimError::NoWeapon => write!(f, "the character holds no weapon"),
			SimError::NotAWeapon => write!(f, "the item is not a weapon"),
			SimError::NoRouteRules(kind) => write!(f, "routes of a {kind:?} are not measured"),
		}
	}
}

impl std::error::Error for SimError {}

impl From<EntityError> for SimError {
	fn from(error: EntityError) -> SimError {
		SimError::Entity(error)
	}
}
