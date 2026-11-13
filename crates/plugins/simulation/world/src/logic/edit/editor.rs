//! The editor: changes to the world made at once, by code that may hold the world exclusively (a Lua call, a loader, a test, the
//! phase boundary that applies recorded [`WorldCommands`]).
//!
//! Every edit that succeeds does five things: it changes the square's object list in the chunk, works the square's flags and its
//! column's sky-open fact out again, makes the chunk dirty and raises its revision, raises the world revision, and adds the square
//! to the change log. An edit that is refused changes nothing. Edits never make chunks: a chunk that is not loaded is an error.

use pz_entities::hecs::Entity;

use super::changes::{ChangeKind, EditTrail};
use super::commands::{
	AppliedEdits, ListPlace, RefusedEdit, RemovedObject, WorldCommands, WorldEdit,
};
use super::error::WorldEditError;
use crate::ecs::components::{CurrentState, PlacedAt, WorldObject};
use crate::object_state::{StateChange, barricade_is_allowed};
use crate::terrain::{Chunk, ChunkStore, ObjectData};
use crate::tiles::TileCatalog;
use crate::types::Entities;
use crate::view::{ObjectState, SpriteId, SquarePos, WorldRevision};
use pz_data_maps::grid::{HIGHEST_LEVEL, LOWEST_LEVEL};

/// Changes a world at once. Made by the world (`WorldMap::editor`).
pub struct WorldEditor<'a> {
	chunks: &'a mut ChunkStore,
	tiles: &'a TileCatalog,
	trail: &'a mut EditTrail,
	entities: &'a mut Entities,
}

type EditResult<T> = Result<T, WorldEditError>;

impl<'a> WorldEditor<'a> {
	pub(crate) fn new(
		chunks: &'a mut ChunkStore,
		tiles: &'a TileCatalog,
		trail: &'a mut EditTrail,
		entities: &'a mut Entities,
	) -> WorldEditor<'a> {
		WorldEditor {
			chunks,
			tiles,
			trail,
			entities,
		}
	}

	/// The world revision after the edits so far.
	pub fn revision(&self) -> WorldRevision {
		self.trail.revision()
	}

	/// Makes an empty square exist.
	pub fn create_square(
		&mut self,
		pos: SquarePos,
	) -> EditResult<()> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		if !chunk.add_square(pos.local(), pos.z, self.tiles) {
			return Err(WorldEditError::SquareExists(pos));
		}
		self.trail.record(pos, ChangeKind::SquareMade);
		Ok(())
	}

	/// Puts an object into a square's list and returns the index it now has.
	pub fn place_object(
		&mut self,
		pos: SquarePos,
		at: ListPlace,
		object: &ObjectData,
	) -> EditResult<usize> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		let count =
			chunk.object_count(pos.local(), pos.z).ok_or(WorldEditError::NoSuchSquare(pos))?;
		let index = match at {
			ListPlace::End => count,
			ListPlace::Index(index) => index,
		};
		if !chunk.insert_object(pos.local(), pos.z, index, object, self.tiles) {
			return Err(WorldEditError::NoSuchObject {
				pos,
				index,
			});
		}
		self.trail.record(pos, ChangeKind::ObjectsChanged);
		Ok(index)
	}

	/// Takes an object out of a square's list. Its entity, if it has one, is despawned.
	pub fn remove_object(
		&mut self,
		pos: SquarePos,
		index: usize,
	) -> EditResult<RemovedObject> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		let entity = chunk.entity_at(pos.local(), pos.z, index);
		let Some(object) = chunk.remove_object(pos.local(), pos.z, index, self.tiles) else {
			return Err(missing_object(chunk, pos, index));
		};
		if let Some(entity) = entity {
			// An entity that is already gone leaves nothing to despawn.
			let _ = self.entities.despawn(entity);
		}
		self.trail.record(pos, ChangeKind::ObjectsChanged);
		Ok(RemovedObject {
			object,
			entity,
		})
	}

	/// Makes an object show another sprite.
	pub fn replace_sprite(
		&mut self,
		pos: SquarePos,
		index: usize,
		sprite: SpriteId,
	) -> EditResult<()> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		if !chunk.set_object_sprite(pos.local(), pos.z, index, sprite, self.tiles) {
			return Err(missing_object(chunk, pos, index));
		}
		self.trail.record(pos, ChangeKind::ObjectsChanged);
		Ok(())
	}

	/// Adds a sprite to the end of an object's attached sprites.
	pub fn attach_sprite(
		&mut self,
		pos: SquarePos,
		index: usize,
		sprite: SpriteId,
	) -> EditResult<()> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		if !chunk.attach_sprite(pos.local(), pos.z, index, sprite, self.tiles) {
			return Err(match chunk.element_at(pos.local(), pos.z, index) {
				Some(_) => WorldEditError::TooManyAttached {
					pos,
					index,
				},
				None => missing_object(chunk, pos, index),
			});
		}
		self.trail.record(pos, ChangeKind::ObjectsChanged);
		Ok(())
	}

	/// Gives an object an entity, which starts in the state an untouched object of its kind has. The object keeps its place in the
	/// list. An object that has an entity already gives that one back.
	pub fn promote(
		&mut self,
		pos: SquarePos,
		index: usize,
	) -> EditResult<Entity> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		if let Some(entity) = chunk.entity_at(pos.local(), pos.z, index) {
			return Ok(entity);
		}
		let Some(element) = chunk.element_at(pos.local(), pos.z, index) else {
			return Err(missing_object(chunk, pos, index));
		};
		let state = ObjectState::initial_of(self.tiles, element.kind(), element.sprite());
		let entity = self.entities.spawn((WorldObject, PlacedAt(pos), CurrentState(state)));
		chunk.promote_object(pos.local(), pos.z, index, entity, state);
		self.trail.record(pos, ChangeKind::ObjectPromoted);
		Ok(entity)
	}

	/// Sets the state of an object, giving it an entity first if it has none. The chunk keeps the state readers see and the entity a
	/// copy for the code that reaches it by handle; this is the only place either is written.
	pub fn set_object_state(
		&mut self,
		pos: SquarePos,
		index: usize,
		state: ObjectState,
	) -> EditResult<()> {
		let entity = self.promote(pos, index)?;
		let mut current = self
			.entities
			.get::<&mut CurrentState>(entity)
			.map_err(|_| WorldEditError::EntityLost(entity))?;
		*current = CurrentState(state);
		drop(current);
		let kept =
			loaded_chunk(self.chunks, pos)?.set_object_state(pos.local(), pos.z, index, state);
		debug_assert!(kept, "a promoted object keeps a state");
		self.trail.record(pos, ChangeKind::StateChanged);
		Ok(())
	}

	/// Makes a change to an object's state under the rules of `ObjectState::after`: a door opens for the right key, a plank goes on
	/// unless the sprite takes none. A refused change leaves the object as it was, entity and all. A change that would leave the state
	/// as it is (a fifth plank) succeeds and does not touch the world.
	pub fn change_object(
		&mut self,
		pos: SquarePos,
		index: usize,
		change: &StateChange,
	) -> EditResult<()> {
		let chunk = loaded_chunk(self.chunks, pos)?;
		let Some(element) = chunk.element_at(pos.local(), pos.z, index) else {
			return Err(missing_object(chunk, pos, index));
		};
		let current = chunk.state_of(element).unwrap_or_else(|| {
			ObjectState::initial_of(self.tiles, element.kind(), element.sprite())
		});
		let allowed = barricade_is_allowed(self.tiles, element.sprite());
		let next =
			current.after(change, allowed).map_err(|reason| WorldEditError::StateRefused {
				pos,
				index,
				reason,
			})?;
		if next == current {
			return Ok(());
		}
		self.set_object_state(pos, index, next)
	}

	/// Applies one recorded edit.
	pub fn apply(
		&mut self,
		edit: &WorldEdit,
	) -> EditResult<()> {
		match edit {
			WorldEdit::CreateSquare {
				pos,
			} => self.create_square(*pos),
			WorldEdit::PlaceObject {
				pos,
				at,
				object,
			} => self.place_object(*pos, *at, object).map(drop),
			WorldEdit::RemoveObject {
				pos,
				index,
			} => self.remove_object(*pos, *index).map(drop),
			WorldEdit::ReplaceSprite {
				pos,
				index,
				sprite,
			} => self.replace_sprite(*pos, *index, *sprite),
			WorldEdit::AttachSprite {
				pos,
				index,
				sprite,
			} => self.attach_sprite(*pos, *index, *sprite),
			WorldEdit::Promote {
				pos,
				index,
			} => self.promote(*pos, *index).map(drop),
			WorldEdit::SetObjectState {
				pos,
				index,
				state,
			} => self.set_object_state(*pos, *index, *state),
			WorldEdit::ChangeObject {
				pos,
				index,
				change,
			} => self.change_object(*pos, *index, change),
			WorldEdit::FixRoofRoom {
				room,
			} => {
				self.trail.mark_roof_fixed(*room);
				Ok(())
			}
		}
	}

	/// Applies every recorded edit in order and empties the list. A refused edit is reported and the rest carry on.
	pub fn apply_all(
		&mut self,
		commands: &mut WorldCommands,
	) -> AppliedEdits {
		let mut result = AppliedEdits::default();
		for (number, edit) in commands.take().into_iter().enumerate() {
			match self.apply(&edit) {
				Ok(()) => result.applied += 1,
				Err(error) => result.refused.push(RefusedEdit {
					number,
					edit,
					error,
				}),
			}
		}
		result
	}
}

/// The chunk that holds `pos`, when the level is one a chunk can hold and the chunk is loaded.
fn loaded_chunk(
	chunks: &mut ChunkStore,
	pos: SquarePos,
) -> EditResult<&mut Chunk> {
	if !(LOWEST_LEVEL..=HIGHEST_LEVEL).contains(&pos.z) {
		return Err(WorldEditError::LevelOutOfRange(pos));
	}
	chunks.get_mut(pos.chunk()).ok_or(WorldEditError::NotLoaded(pos.chunk()))
}

/// Why a square has no object `index`: the square is missing, or the list is shorter.
fn missing_object(
	chunk: &Chunk,
	pos: SquarePos,
	index: usize,
) -> WorldEditError {
	if chunk.square_exists(pos.local(), pos.z) {
		WorldEditError::NoSuchObject {
			pos,
			index,
		}
	} else {
		WorldEditError::NoSuchSquare(pos)
	}
}
