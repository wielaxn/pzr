//! The zombie-free start (spec/sim/live-start.md LS11): for a short time after a new character appears, the places registered with the population get no
//! new zombie.

use pz_world::ZombieFreePlace;
use pz_world::view::SquarePos;

use super::{Changes, PopulationState, StepContext};

/// A place that is kept free, and for how many more updates.
#[derive(Debug)]
pub(in crate::logic::population) struct ActiveFreePlace {
	place: ZombieFreePlace,
	updates_left: u32,
}

impl PopulationState {
	/// Keeps `place` free of new zombies for the next `updates` steps.
	pub fn register_zombie_free(
		&mut self,
		place: ZombieFreePlace,
		updates: u32,
	) {
		self.free_places.push(ActiveFreePlace {
			place,
			updates_left: updates,
		});
	}

	/// Takes the zombies this step made out of the places that are kept free, then lets each place's time run down by one step. The zombies are made first
	/// and dropped after, so that the random draws of the chunks do not change.
	pub(super) fn keep_free_places_empty(
		&mut self,
		ctx: &StepContext<'_>,
		changes: &mut Changes,
	) {
		if self.free_places.is_empty() {
			return;
		}
		let before = changes.spawn.len();
		let places = &self.free_places;
		changes.spawn.retain(|zombie| {
			let (x, y, level) = zombie.position().square();
			let square = SquarePos::new(x, y, level);
			!places.iter().any(|kept| kept.place.holds(ctx.env.world, square))
		});
		changes.report.kept_out += before - changes.spawn.len();
		for kept in &mut self.free_places {
			kept.updates_left -= 1;
		}
		self.free_places.retain(|kept| kept.updates_left > 0);
	}
}
