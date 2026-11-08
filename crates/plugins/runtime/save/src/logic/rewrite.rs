//! Putting the world's chunk into a saved chunk record.
//!
//! The world holds part of what a chunk file holds: the pictures of the objects, their kind and attached sprites, and the state of
//! doors, windows, curtains and switches. The rest (items, names, mod data, bodies, erosion state, chunk-wide tails) lives only in the
//! file. A chunk is therefore saved by starting from its file and changing the parts the world holds, so the rest survives byte for
//! byte. A chunk whose object lists no longer line up with its file (an object came or went) is refused, because the saved class of a
//! new object is not known to the world.

use pz_save::chunk::{ChunkFile, LevelSquare};
use pz_save::object::{ObjectBody, SquareObject};
use pz_world::build::column_place;
use pz_world::tiles::TileCatalog;
use pz_world::view::{ChunkRef, ObjectRef, SpriteId, SquareRef};

use super::state_fields::put_state;
use crate::types::SkipReason;

/// The new bytes of a chunk file: the old file with the world's state put in.
pub fn rewrite_chunk_bytes(
	old: &[u8],
	decode: impl FnOnce(&[u8]) -> Result<ChunkFile, String>,
	chunk: ChunkRef<'_>,
	tiles: &TileCatalog,
) -> Result<Vec<u8>, SkipReason> {
	let mut record = decode(old).map_err(SkipReason::Unreadable)?;
	rewrite_chunk(&mut record, chunk, tiles)?;
	record.encode().map_err(|error| SkipReason::NotWritten(error.to_string()))
}

/// Puts the world's state into the record, square by square. The record is unchanged where the world agrees with it.
pub fn rewrite_chunk(
	record: &mut ChunkFile,
	chunk: ChunkRef<'_>,
	tiles: &TileCatalog,
) -> Result<(), SkipReason> {
	if saved_square_count(record) != world_square_count(chunk) {
		return Err(SkipReason::SquaresDiffer);
	}
	for (index, column) in record.columns.iter_mut().enumerate() {
		let place = column_place(index);
		for LevelSquare {
			level,
			square,
		} in &mut column.squares
		{
			let world_square = chunk.square(place, *level).ok_or(SkipReason::SquaresDiffer)?;
			rewrite_square(&mut square.objects, world_square, tiles)?;
		}
	}
	Ok(())
}

fn saved_square_count(record: &ChunkFile) -> usize {
	record.columns.iter().map(|column| column.squares.len()).sum()
}

fn world_square_count(chunk: ChunkRef<'_>) -> usize {
	chunk.levels().map(|level| chunk.squares(level).count()).sum()
}

/// The objects that serialise are the ones the world holds, in the same order.
fn rewrite_square(
	saved: &mut [SquareObject],
	world: SquareRef<'_>,
	tiles: &TileCatalog,
) -> Result<(), SkipReason> {
	let mut saved_objects: Vec<&mut SquareObject> =
		saved.iter_mut().filter(|object| !matches!(object.body, ObjectBody::NotSaved)).collect();
	if saved_objects.len() != world.object_count() {
		return Err(SkipReason::ObjectsDiffer {
			square: world.pos(),
			saved: saved_objects.len(),
			world: world.object_count(),
		});
	}
	for (object, world_object) in saved_objects.iter_mut().zip(world.objects()) {
		rewrite_object(object, world_object, tiles, world)?;
	}
	Ok(())
}

fn rewrite_object(
	saved: &mut SquareObject,
	world: ObjectRef<'_>,
	tiles: &TileCatalog,
	square: SquareRef<'_>,
) -> Result<(), SkipReason> {
	let ObjectBody::Tile(tile) = &mut saved.body else {
		return Ok(());
	};
	put_sprite(&mut tile.common.sprite, world.sprite(), tiles);
	let attached = tile.common.attached_sprites.as_deref_mut().unwrap_or_default();
	if attached.len() != world.attached().len() {
		return Err(SkipReason::AttachedSpritesDiffer {
			square: square.pos(),
		});
	}
	for (saved_sprite, &world_sprite) in attached.iter_mut().zip(world.attached()) {
		put_sprite(&mut saved_sprite.sprite, world_sprite, tiles);
	}
	if let Some(state) = world.kept_state() {
		put_state(&mut tile.kind, state);
	}
	Ok(())
}

/// Changes a saved sprite id when the world shows another picture. A picture the tile definitions do not name stays as saved.
fn put_sprite(
	saved: &mut i32,
	world: SpriteId,
	tiles: &TileCatalog,
) {
	let saved_picture = tiles.table().with_id(*saved).map(SpriteId);
	if saved_picture == Some(world) {
		return;
	}
	if let Some(definition) = tiles.sprite(world) {
		*saved = definition.id;
	}
}
