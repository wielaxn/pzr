//! Objects of a chunk that have been promoted to entities (`docs/design/world.md` section 3.2).
//!
//! A promoted object stays in its place in the square's list. Its element keeps the sprite, the kind and the flags; the
//! entity's handle and the run of its attached sprites move to a record in the chunk's promoted table, and the element's
//! state bytes say which record. Readers therefore see the same sprite, kind and attached sprites as before without asking
//! the entity store. A record is freed when its object leaves the list, and the next promotion uses it again.

use pz_entities::hecs::Entity;

use super::chunk::Chunk;
use super::element::{AttachedRun, Element};
use crate::object_state::ObjectState;
use crate::view::{Level, LocalPos};

/// What a promoted object keeps in the chunk instead of in its element.
#[derive(Debug, Clone, Copy)]
struct PromotedRecord {
	handle: Entity,
	attached: Option<AttachedRun>,
	/// What the object is doing. The entity holds a copy for the code that reaches it by handle; readers of the world use this one, so
	/// they need no entity store and a phase can read the world while it changes entities.
	state: ObjectState,
}

/// The promoted objects of one chunk.
#[derive(Debug, Clone, Default)]
pub(super) struct PromotedTable {
	/// A record, or `None` for a place that is free.
	records: Vec<Option<PromotedRecord>>,
	free_places: Vec<u32>,
}

impl PromotedTable {
	fn add(
		&mut self,
		handle: Entity,
		attached: Option<AttachedRun>,
		state: ObjectState,
	) -> u32 {
		let record = Some(PromotedRecord {
			handle,
			attached,
			state,
		});
		match self.free_places.pop() {
			Some(place) => {
				self.records[place as usize] = record;
				place
			}
			None => {
				self.records.push(record);
				u32::try_from(self.records.len() - 1)
					.expect("a chunk has fewer than 2^32 promoted objects")
			}
		}
	}

	fn get(
		&self,
		place: u32,
	) -> Option<&PromotedRecord> {
		self.records.get(place as usize)?.as_ref()
	}

	pub(super) fn set_attached(
		&mut self,
		place: u32,
		attached: Option<AttachedRun>,
	) {
		if let Some(Some(record)) = self.records.get_mut(place as usize) {
			record.attached = attached;
		}
	}

	pub(super) fn attached_of(
		&self,
		place: u32,
	) -> Option<AttachedRun> {
		self.get(place)?.attached
	}

	pub(super) fn handle_of(
		&self,
		place: u32,
	) -> Option<Entity> {
		Some(self.get(place)?.handle)
	}

	pub(super) fn state_of(
		&self,
		place: u32,
	) -> Option<ObjectState> {
		Some(self.get(place)?.state)
	}

	fn set_state(
		&mut self,
		place: u32,
		state: ObjectState,
	) -> bool {
		match self.records.get_mut(place as usize) {
			Some(Some(record)) => {
				record.state = state;
				true
			}
			_ => false,
		}
	}

	/// Frees the record of a promoted element that left the list.
	pub(super) fn release(
		&mut self,
		element: Element,
	) {
		let Some(place) = element.entity_place() else {
			return;
		};
		if let Some(slot @ Some(_)) = self.records.get_mut(place as usize) {
			*slot = None;
			self.free_places.push(place);
		}
	}

	pub(super) fn live_count(&self) -> usize {
		self.records.len() - self.free_places.len()
	}
}

impl Chunk {
	/// Ties the object at `index` of a square to the entity `handle`, starting in `state`. False when there is no such object or it
	/// already has an entity. The object keeps its place in the list and everything a reader sees of it.
	pub fn promote_object(
		&mut self,
		local: LocalPos,
		z: Level,
		index: usize,
		handle: Entity,
		state: ObjectState,
	) -> bool {
		let Some(range) = self.range_of(local, z).filter(|range| index < range.len()) else {
			return false;
		};
		let element = self.arena.list(range)[index];
		if element.entity_place().is_some() {
			return false;
		}
		let place = self.promoted.add(handle, element.attached_run(), state);
		self.arena.list_mut(range)[index] = element.with_entity(place);
		self.mark_edited();
		true
	}

	/// The entity of the object at `index` of a square, `None` for a packed object or no such object.
	pub fn entity_at(
		&self,
		local: LocalPos,
		z: Level,
		index: usize,
	) -> Option<Entity> {
		let range = self.range_of(local, z)?;
		let element = *self.arena.list(range).get(index)?;
		self.entity_of(element)
	}

	pub(crate) fn entity_of(
		&self,
		element: Element,
	) -> Option<Entity> {
		self.promoted.handle_of(element.entity_place()?)
	}

	/// The state kept for the object at `index` of a square, `None` when it has no entity or there is no such object.
	pub fn object_state_at(
		&self,
		local: LocalPos,
		z: Level,
		index: usize,
	) -> Option<ObjectState> {
		let range = self.range_of(local, z)?;
		let element = *self.arena.list(range).get(index)?;
		self.state_of(element)
	}

	pub(crate) fn state_of(
		&self,
		element: Element,
	) -> Option<ObjectState> {
		self.promoted.state_of(element.entity_place()?)
	}

	/// Keeps a new state for the promoted object at `index` of a square and raises the chunk's revision. False when the object has no
	/// entity or there is no such object.
	pub fn set_object_state(
		&mut self,
		local: LocalPos,
		z: Level,
		index: usize,
		state: ObjectState,
	) -> bool {
		let Some(range) = self.range_of(local, z).filter(|range| index < range.len()) else {
			return false;
		};
		let element = self.arena.list(range)[index];
		let Some(place) = element.entity_place() else {
			return false;
		};
		let kept = self.promoted.set_state(place, state);
		if kept {
			self.mark_edited();
		}
		kept
	}

	/// How many objects of the chunk have an entity.
	pub fn promoted_count(&self) -> usize {
		self.promoted.live_count()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::flat_catalog;
	use crate::objects::ObjectKind;
	use crate::terrain::{ChunkOrigin, ObjectData, ObjectFlags};
	use crate::types::Entities;
	use crate::view::SpriteId;

	fn at(
		x: u8,
		y: u8,
	) -> LocalPos {
		LocalPos::new(x, y).expect("inside the chunk")
	}

	fn entity(entities: &mut Entities) -> Entity {
		entities.spawn(())
	}

	#[test]
	fn a_record_freed_by_removing_its_object_is_used_by_the_next_promotion() {
		let tiles = flat_catalog(&[]);
		let object = ObjectData {
			sprite: SpriteId(1),
			kind: ObjectKind::Door,
			flags: ObjectFlags::NONE,
			attached: Box::new([SpriteId(2)]),
		};
		let mut chunk = Chunk::new((0, 0), ChunkOrigin::Created);
		chunk.insert_square(at(1, 1), 0, None, &[object.clone(), object.clone()], &tiles);
		let mut entities = Entities::new();
		let (first, second) = (entity(&mut entities), entity(&mut entities));
		assert!(chunk.promote_object(at(1, 1), 0, 0, first, ObjectState::Plain));
		assert!(
			!chunk.promote_object(at(1, 1), 0, 0, second, ObjectState::Plain),
			"an object has one entity"
		);
		assert!(
			!chunk.promote_object(at(1, 1), 0, 5, second, ObjectState::Plain),
			"no such object"
		);
		assert!(!chunk.can_be_released());
		assert_eq!(chunk.objects_at(at(1, 1), 0).map(|o| o[0].attached.len()), Some(1));
		assert!(chunk.remove_object(at(1, 1), 0, 0, &tiles).is_some());
		assert_eq!(chunk.promoted_count(), 0);
		assert!(chunk.promote_object(at(1, 1), 0, 0, second, ObjectState::Plain));
		assert_eq!(chunk.promoted.records.len(), 1, "the record of the removed object was reused");
		assert_eq!(chunk.entity_at(at(1, 1), 0, 0), Some(second));
	}
}
