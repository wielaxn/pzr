//! The doors and gates that are swinging now.

use std::sync::{Arc, Mutex, MutexGuard};

use crate::logic::object_swing::{ObjectSwing, SwingClips};
use crate::view::SquarePos;

/// The swings in progress, and the sprites that swing at all. A toggle starts one for each door whose sprite has an animated model; each update moves
/// them on, and a swing that has reached the end of its clip is removed (spec `spec/render/object-animations.md` OA2, OA3).
#[derive(Debug, Default)]
pub struct ObjectSwings {
	clips: SwingClips,
	active: Vec<ObjectSwing>,
	/// Changes whenever a swing starts, moves or ends: a picture that shows a swing is made again.
	revision: u64,
}

impl ObjectSwings {
	/// A world whose sprites swing as `clips` say.
	pub fn with_clips(clips: SwingClips) -> ObjectSwings {
		ObjectSwings {
			clips,
			..ObjectSwings::default()
		}
	}

	/// The door at this place shows `sprite_name` now, open or shut: it starts its clip over (a toggle during a swing restarts it, OA-edge cases).
	/// A sprite with no animated model starts nothing and ends a swing the door had.
	pub fn start(
		&mut self,
		pos: SquarePos,
		index: usize,
		sprite_name: &str,
		opening: bool,
	) {
		self.stop(pos, index);
		if let Some(length) = self.clips.seconds_of(sprite_name) {
			self.active.push(ObjectSwing::new(pos, index, opening, length));
			self.revision += 1;
		}
	}

	/// Moves every swing on by one update of the game whose update multiplier is `raw_multiplier` and removes the ones that reached their end.
	pub fn advance(
		&mut self,
		raw_multiplier: f32,
	) {
		if self.active.is_empty() {
			return;
		}
		for swing in &mut self.active {
			swing.advance(raw_multiplier);
		}
		self.active.retain(|swing| !swing.is_over());
		self.revision += 1;
	}

	/// The object at this place is swinging (`isAnimating`).
	pub fn is_animating(
		&self,
		pos: SquarePos,
		index: usize,
	) -> bool {
		self.active.iter().any(|swing| swing.pos == pos && swing.index == index)
	}

	/// The swings in progress.
	pub fn active(&self) -> &[ObjectSwing] {
		&self.active
	}

	/// Changes with every start, step and end.
	pub fn revision(&self) -> u64 {
		self.revision
	}

	/// Whether any door swings.
	pub fn any(&self) -> bool {
		!self.active.is_empty()
	}

	fn stop(
		&mut self,
		pos: SquarePos,
		index: usize,
	) {
		let before = self.active.len();
		self.active.retain(|swing| !(swing.pos == pos && swing.index == index));
		if self.active.len() != before {
			self.revision += 1;
		}
	}
}

/// The swings as the simulation's resource and the Lua host both hold them: one list, the toggle of a Lua call starts a swing in it and the update's system moves
/// it on (the host keeps its own copy of the world's resources, so the list is shared by handle like the terrain).
#[derive(Debug, Clone, Default)]
pub struct SharedObjectSwings(Arc<Mutex<ObjectSwings>>);

impl SharedObjectSwings {
	/// A shared list over swings that know their clips.
	pub fn new(swings: ObjectSwings) -> SharedObjectSwings {
		SharedObjectSwings(Arc::new(Mutex::new(swings)))
	}

	/// The list, for reading or changing; a swing never panics while it holds it.
	pub fn lock(&self) -> MutexGuard<'_, ObjectSwings> {
		self.0.lock().expect("no code holding the swings panics")
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const RAW_AT_60: f32 = 0.8;

	fn swings() -> ObjectSwings {
		let models = "spriteModel { VERSION = 1, tileset { name = doors,
			tile { xy = 0 0, runtime = standard_door w closed, } } }";
		ObjectSwings::with_clips(SwingClips::from_text(models, |_| Some(0.4583)))
	}

	// spec: OA-M1: the flag is set from the first update and falls in the twelfth.
	#[test]
	fn a_toggled_door_is_animating_for_eleven_updates() {
		let mut swings = swings();
		let here = SquarePos::new(1, 1, 0);
		swings.start(here, 0, "doors_0", true);
		let mut rows = Vec::new();
		for _ in 0..13 {
			swings.advance(RAW_AT_60);
			rows.push(swings.is_animating(here, 0));
		}
		assert_eq!(rows.iter().filter(|set| **set).count(), 11);
		assert!(rows[..11].iter().all(|set| *set) && !rows[11]);
	}

	#[test]
	fn a_second_toggle_starts_the_clip_over_and_a_sprite_without_a_clip_swings_not_at_all() {
		let mut swings = swings();
		let here = SquarePos::new(1, 1, 0);
		swings.start(here, 0, "doors_0", true);
		swings.advance(RAW_AT_60);
		swings.start(here, 0, "doors_0", false);
		assert_eq!(swings.active().len(), 1);
		assert_eq!(swings.active()[0].seconds, 0.0);
		swings.start(here, 0, "plain_0", true);
		assert!(!swings.any());
	}
}
