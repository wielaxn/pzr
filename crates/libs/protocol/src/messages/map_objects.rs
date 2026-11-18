//! World object packets: an item added to the map (id 129), the object state of a chunk (id 215) and zone changes (id 244)
//! (spec sync-items, sync-world-objects).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Bytes of the trailer after the object in an add-item-to-map packet: x, y, z, index, two flags.
const ADD_ITEM_TRAILER_BYTES: usize = 18;
/// The square code that ends the records of a chunk object state.
const END_OF_RECORDS: i16 = -1;

/// An object added to a square (id 129, server to client): the object as saved, then where it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddItemToMap {
	/// The world object record, kept as bytes.
	pub object: Vec<u8>,
	/// Tile x.
	pub x: i32,
	/// Tile y.
	pub y: i32,
	/// Level.
	pub z: i32,
	/// Index in the square's object list.
	pub index: i32,
	/// Special object.
	pub special: Flag,
	/// A world item.
	pub world_item: Flag,
}

impl AddItemToMap {
	/// Reads the packet: everything before the last 18 bytes is the object.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let object_bytes = r
			.remaining()
			.checked_sub(ADD_ITEM_TRAILER_BYTES)
			.filter(|&count| count > 0)
			.ok_or(ProtocolError::InvalidValue("add item to map too short"))?;
		let object = r.take(object_bytes)?.to_vec();
		Ok(Self {
			object,
			x: r.i32()?,
			y: r.i32()?,
			z: r.i32()?,
			index: r.i32()?,
			special: r.flag()?,
			world_item: r.flag()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.bytes(&self.object);
		w.i32(self.x);
		w.i32(self.y);
		w.i32(self.z);
		w.i32(self.index);
		w.flag(self.special);
		w.flag(self.world_item);
	}
}

/// One object record of a chunk object state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkObjectRecord {
	/// Square code inside the chunk (never -1).
	pub square: i16,
	/// Index in the square's object list.
	pub index: i16,
	/// Hash of the object's name.
	pub name_hash: i32,
	/// The object's data.
	pub data: Vec<u8>,
}

/// The object state of a chunk (id 215, server to client): records until a square code of -1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkObjectState {
	/// Chunk x.
	pub chunk_x: i16,
	/// Chunk y.
	pub chunk_y: i16,
	/// The records.
	pub records: Vec<ChunkObjectRecord>,
}

impl ChunkObjectState {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let chunk_x = r.i16()?;
		let chunk_y = r.i16()?;
		let mut records = Vec::new();
		loop {
			let square = r.i16()?;
			if square == END_OF_RECORDS {
				break;
			}
			let index = r.i16()?;
			let name_hash = r.i32()?;
			let length = r.count_i16()?;
			records.push(ChunkObjectRecord {
				square,
				index,
				name_hash,
				data: r.take(length)?.to_vec(),
			});
		}
		Ok(Self {
			chunk_x,
			chunk_y,
			records,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.chunk_x);
		w.i16(self.chunk_y);
		for record in &self.records {
			w.i16(record.square);
			w.i16(record.index);
			w.i32(record.name_hash);
			w.count_i16(record.data.len(), "chunk object data");
			w.bytes(&record.data);
		}
		w.i16(END_OF_RECORDS);
	}
}

/// A zone added to the world.
#[derive(Debug, Clone, PartialEq)]
pub struct AddedZone {
	/// Zone id.
	pub id: f64,
	/// Corner x.
	pub x: i32,
	/// Corner y.
	pub y: i32,
	/// Level.
	pub z: i32,
	/// Height.
	pub height: i32,
	/// Width.
	pub width: i32,
	/// Zone type.
	pub zone_type: String,
	/// Zone name.
	pub name: String,
	/// Hour the zone was last seen.
	pub hour_last_seen: i32,
}

/// A zone change (id 244).
#[derive(Debug, Clone, PartialEq)]
pub enum ZoneChange {
	/// A designation zone was added.
	DesignationAdded(AddedZone),
	/// A designation zone was removed, by id.
	DesignationRemoved(f64),
	/// A zone that is not a designation zone.
	Zone {
		/// Tile x.
		x: i32,
		/// Tile y.
		y: i32,
		/// Level.
		z: i32,
		/// Zone type.
		zone_type: String,
		/// Last action.
		last_action: i32,
	},
}

/// A zone sync: whether it is a designation zone, then the change.
#[derive(Debug, Clone, PartialEq)]
pub struct SyncZone {
	/// The designation flag as sent.
	pub designation: Flag,
	/// The added flag as sent, for a designation zone.
	pub added: Option<Flag>,
	/// The change.
	pub change: ZoneChange,
}

impl SyncZone {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let designation = r.flag()?;
		if !designation.is_set() {
			let change = ZoneChange::Zone {
				x: r.i32()?,
				y: r.i32()?,
				z: r.i32()?,
				zone_type: r.string()?,
				last_action: r.i32()?,
			};
			return Ok(Self {
				designation,
				added: None,
				change,
			});
		}
		let added = r.flag()?;
		let change = if added.is_set() {
			ZoneChange::DesignationAdded(AddedZone {
				id: r.f64()?,
				x: r.i32()?,
				y: r.i32()?,
				z: r.i32()?,
				height: r.i32()?,
				width: r.i32()?,
				zone_type: r.string()?,
				name: r.string()?,
				hour_last_seen: r.i32()?,
			})
		} else {
			ZoneChange::DesignationRemoved(r.f64()?)
		};
		Ok(Self {
			designation,
			added: Some(added),
			change,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.flag(self.designation);
		if let Some(added) = self.added {
			w.flag(added);
		}
		match &self.change {
			ZoneChange::DesignationAdded(zone) => {
				w.f64(zone.id);
				for value in [zone.x, zone.y, zone.z, zone.height, zone.width] {
					w.i32(value);
				}
				w.string(&zone.zone_type);
				w.string(&zone.name);
				w.i32(zone.hour_last_seen);
			}
			ZoneChange::DesignationRemoved(id) => w.f64(*id),
			ZoneChange::Zone {
				x,
				y,
				z,
				zone_type,
				last_action,
			} => {
				for value in [*x, *y, *z] {
					w.i32(value);
				}
				w.string(zone_type);
				w.i32(*last_action);
			}
		}
	}
}
