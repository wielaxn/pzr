//! Dead bodies lying on squares: each has one container, the pocket of its clothes, that the loot window lists (spec: sim/world-containers.md WC3, WC5,
//! WC24). A body is a static object of its square, not an item; it has no drawn picture and no clothes yet, so its container starts empty.

use super::container::SpriteContainerFacts;
use super::floor::FloorSquare;
use super::ids::ContainerId;
use super::object_container::ObjectContainerMake;
use super::store::ItemStore;

/// WC3: the container type of the body of a woman and of a man.
const FEMALE_BODY_CONTAINER: &str = "inventoryfemale";
const MALE_BODY_CONTAINER: &str = "inventorymale";
/// The capacity of the container of a body: the default of a container, no other figure has been measured.
const BODY_CONTAINER_CAPACITY: i32 = 50;

/// The number of a dead body, kept while the body lies there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BodyId(pub u32);

/// How a dead body is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyMake {
	pub female: bool,
	/// The body of an animal: no human clothes, no human container type.
	pub animal: bool,
	/// Whether a character has looked through its container (a body made from a zombie starts unexplored, WC24).
	pub explored: bool,
}

/// A dead body on a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadBody {
	pub id: BodyId,
	/// The container of its clothes.
	pub container: ContainerId,
	pub female: bool,
	pub animal: bool,
}

impl ItemStore {
	/// Puts a dead body on the square, last in the square's list of bodies, with an empty container of the type its sex gives.
	pub fn add_dead_body(
		&mut self,
		square: FloorSquare,
		make: BodyMake,
	) -> DeadBody {
		let container_type = if make.female {
			FEMALE_BODY_CONTAINER
		} else {
			MALE_BODY_CONTAINER
		};
		let container = self.add_object_container(ObjectContainerMake {
			kind: container_type.to_owned(),
			capacity: BODY_CONTAINER_CAPACITY,
			fridge: false,
			freezer: false,
			facts: SpriteContainerFacts::default(),
		});
		self.set_explored(container, make.explored);
		let id = BodyId(self.floors.next_body);
		self.floors.next_body += 1;
		let body = DeadBody {
			id,
			container,
			female: make.female,
			animal: make.animal,
		};
		self.floors.bodies.entry(square).or_default().push(body);
		body
	}

	/// The dead bodies lying on the square, in the order they were made.
	pub fn dead_bodies(
		&self,
		square: FloorSquare,
	) -> Vec<DeadBody> {
		self.floors.bodies.get(&square).cloned().unwrap_or_default()
	}

	/// The body with this number and the square it lies on.
	pub fn dead_body(
		&self,
		id: BodyId,
	) -> Option<(FloorSquare, DeadBody)> {
		self.floors.bodies.iter().find_map(|(&square, bodies)| {
			bodies.iter().find(|body| body.id == id).map(|&body| (square, body))
		})
	}

	/// Takes the body off its square (its container stays in the store, unreachable). Whether it lay on one.
	pub fn remove_dead_body(
		&mut self,
		id: BodyId,
	) -> bool {
		let Some((square, _)) = self.dead_body(id) else {
			return false;
		};
		let Some(bodies) = self.floors.bodies.get_mut(&square) else {
			return false;
		};
		bodies.retain(|body| body.id != id);
		if bodies.is_empty() {
			self.floors.bodies.remove(&square);
		}
		true
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const SQUARE: FloorSquare = FloorSquare {
		x: 10,
		y: 20,
		z: 0,
	};

	fn body(female: bool) -> BodyMake {
		BodyMake {
			female,
			animal: false,
			explored: true,
		}
	}

	#[test]
	fn a_body_has_an_empty_container_of_the_type_its_sex_gives() {
		let mut store = ItemStore::default();
		let woman = store.add_dead_body(SQUARE, body(true));
		let man = store.add_dead_body(SQUARE, body(false));
		assert_eq!(store.container(woman.container).container_type(), "inventoryfemale");
		assert_eq!(store.container(man.container).container_type(), "inventorymale");
		assert!(store.container(woman.container).items().is_empty());
		assert!(store.container(woman.container).is_explored());
	}

	#[test]
	fn bodies_list_in_the_order_they_were_made_and_leave_with_their_number() {
		let mut store = ItemStore::default();
		let first = store.add_dead_body(SQUARE, body(true));
		let second = store.add_dead_body(SQUARE, body(false));
		assert_eq!(store.dead_bodies(SQUARE), vec![first, second]);
		assert_eq!(store.dead_body(second.id).map(|(square, _)| square), Some(SQUARE));
		assert!(store.remove_dead_body(first.id));
		assert!(!store.remove_dead_body(first.id));
		assert_eq!(store.dead_bodies(SQUARE), vec![second]);
		assert!(
			store
				.dead_bodies(FloorSquare {
					x: 0,
					..SQUARE
				})
				.is_empty()
		);
	}
}
