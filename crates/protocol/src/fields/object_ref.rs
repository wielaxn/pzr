//! Reference to a world object (spec E4.5).

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;
use crate::writer::Writer;

/// Kind 1: a floor or wall object, the id is its index in the tile's object list.
pub const KIND_TILE_OBJECT: u8 = 1;
/// Kind 6: a dead body, the id is its index in the tile's corpse list.
pub const KIND_DEAD_BODY: u8 = 6;
/// Kind 7: another moving object, the id is its index in the tile's moving list.
pub const KIND_MOVING_OBJECT: u8 = 7;

/// A reference to one object. Kinds 0 (none), 2 (player), 3 (zombie), 4 (animal) and 5 (vehicle) carry the id only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectRef {
    /// What the id refers to.
    pub kind: u8,
    /// Index or online id, depending on the kind.
    pub id: i16,
    /// The tile, for kinds 1, 6 and 7.
    pub tile: Option<TileRef>,
}

/// A tile address inside an object reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileRef {
    /// Tile x.
    pub x: i32,
    /// Tile y.
    pub y: i32,
    /// Floor level.
    pub z: i8,
}

fn kind_carries_tile(kind: u8) -> bool {
    matches!(kind, KIND_TILE_OBJECT | KIND_DEAD_BODY | KIND_MOVING_OBJECT)
}

impl ObjectRef {
    /// Reads an object reference.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let kind = r.u8()?;
        let id = r.i16()?;
        let tile = if kind_carries_tile(kind) {
            Some(TileRef {
                x: r.i32()?,
                y: r.i32()?,
                z: r.i8()?,
            })
        } else {
            None
        };
        Ok(Self { kind, id, tile })
    }

    /// Writes an object reference. The tile is written only for the kinds that carry one, and those need it.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.kind);
        w.i16(self.id);
        if !kind_carries_tile(self.kind) {
            return;
        }
        let Some(tile) = self.tile else {
            w.reject(ProtocolError::InvalidValue("object kind needs a tile"));
            return;
        };
        w.i32(tile.x);
        w.i32(tile.y);
        w.i8(tile.z);
    }
}
