//! The calls the Lua classes make on the world that the headless character host does not offer by name: the clock and the pacing
//! as the Lua-visible `GameTime` changes them, the options the rules read, one character's injuries, and the update of one
//! character. Each is a short function over the resources and components the other plugins own.

use std::sync::RwLockWriteGuard;

use pz_actors::SimOptions;
use pz_actors::headless::{CharacterHost, HostError};
use pz_actors::logic::body_parts::Injuries;
use pz_climate::WorldClock;
use pz_entities::hecs::{ComponentError, Entity, RefMut};
use pz_time::UpdatePacing;

use crate::support::one_character_update::update_one_character;

/// What the sim API asks of a world besides the host's own calls.
pub trait WorldCalls {
	/// The clock, to move or retune it (`GameTime` setters).
	fn clock_mut(&mut self) -> RwLockWriteGuard<'_, WorldClock>;
	/// The options the rules read, to replace them between ticks.
	fn options_mut(&mut self) -> RwLockWriteGuard<'_, SimOptions>;
	/// The raw multiplier of the update that runs next (`getMultiplier`).
	fn raw_multiplier(&self) -> f64;
	/// Changes the length of a game day in real minutes.
	fn set_day_length_minutes(
		&mut self,
		minutes: f64,
	) -> Result<(), HostError>;
	/// Moves the clock by one update with the raw multiplier now in force, outside a tick (`GameTime.update`): the time of day,
	/// the night count and the date follow, and nothing else does.
	fn update_clock(&mut self);
	/// The injuries of the character's body parts, to change them.
	fn injuries_mut(
		&self,
		character: Entity,
	) -> Result<RefMut<'_, Injuries>, ComponentError>;
	/// One update of one character (`player:update()`).
	fn update_one(
		&mut self,
		character: Entity,
	) -> Result<(), HostError>;
}

impl WorldCalls for CharacterHost {
	fn clock_mut(&mut self) -> RwLockWriteGuard<'_, WorldClock> {
		self.runner.resources.write::<WorldClock>().expect("the clock")
	}

	fn options_mut(&mut self) -> RwLockWriteGuard<'_, SimOptions> {
		self.runner.resources.write::<SimOptions>().expect("the options")
	}

	fn raw_multiplier(&self) -> f64 {
		self.runner.resources.read::<UpdatePacing>().expect("the pacing").raw()
	}

	fn set_day_length_minutes(
		&mut self,
		minutes: f64,
	) -> Result<(), HostError> {
		self.clock_mut()
			.set_minutes_per_day(minutes)
			.map_err(|why| HostError::NoSuchPart(why.to_string()))
	}

	fn update_clock(&mut self) {
		let raw = self.raw_multiplier();
		self.clock_mut().advance(raw);
	}

	fn injuries_mut(
		&self,
		character: Entity,
	) -> Result<RefMut<'_, Injuries>, ComponentError> {
		self.runner.world.get::<&mut Injuries>(character)
	}

	fn update_one(
		&mut self,
		character: Entity,
	) -> Result<(), HostError> {
		update_one_character(self, character)
	}
}
