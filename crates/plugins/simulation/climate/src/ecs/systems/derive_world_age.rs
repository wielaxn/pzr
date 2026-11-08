//! The system that publishes the world age for the rules that depend on how long an area was away.

use pz_entities::{Res, ResMut};
use pz_stages::WorldAgeHours;

use crate::logic::clock::WorldClock;

/// Writes the world age in hours (O9) from the clock as it stands after this update.
pub fn derive_world_age(
	clock: Res<WorldClock>,
	mut age: ResMut<WorldAgeHours>,
) {
	age.0 = clock.age_hours();
}
