//! The zombies waiting to be placed, and the ones placed.

use pz_entities::hecs::Entity;

use crate::types::placement_request::PlacementRequest;

/// The queue a script, a command or a test puts placement requests in. The zombies are made in the next Zombies stage, in the order asked,
/// and each is listed in `placed` once it exists.
#[derive(Debug, Default)]
pub struct ZombiePlacements {
	waiting: Vec<PlacementRequest>,
	placed: Vec<Entity>,
	removal_asked: bool,
	made: u64,
}

impl ZombiePlacements {
	/// Asks for a zombie.
	pub fn request(
		&mut self,
		request: PlacementRequest,
	) {
		self.waiting.push(request);
	}

	/// Asks for every placed zombie to be taken away in the next Zombies stage, before the zombies that wait are made.
	pub fn request_removal_of_all(&mut self) {
		self.removal_asked = true;
	}

	/// Whether a removal was asked for since the last call; the ask is cleared.
	pub fn take_removal_ask(&mut self) -> bool {
		std::mem::take(&mut self.removal_asked)
	}

	/// Takes the placed zombies off the list, for the system that takes them out of the world.
	pub fn take_placed(&mut self) -> Vec<Entity> {
		std::mem::take(&mut self.placed)
	}

	/// Takes every waiting request.
	pub fn take_waiting(&mut self) -> Vec<PlacementRequest> {
		std::mem::take(&mut self.waiting)
	}

	/// Notes a zombie that was made.
	pub fn note_placed(
		&mut self,
		zombie: Entity,
	) {
		self.placed.push(zombie);
		self.made += 1;
	}

	/// How many zombies were made in all, the ones taken away again included: the number a new zombie's own stream is keyed by.
	pub fn made(&self) -> u64 {
		self.made
	}

	/// The zombies placed so far, in the order they were asked for.
	pub fn placed(&self) -> &[Entity] {
		&self.placed
	}
}
