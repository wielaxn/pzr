//! Containers, item transactions and equipment (spec packets-second-set I1 to I6).

use crate::error::{ProtocolError, Result};
use crate::fields::TileRef;
use crate::reader::Reader;
use crate::writer::Writer;

const CONTAINER_UNDEFINED: u8 = 0;
const CONTAINER_DEAD_BODY: u8 = 1;
const CONTAINER_WORLD_ITEM: u8 = 2;
const CONTAINER_OBJECT: u8 = 3;
const CONTAINER_OBJECT_CONTAINER: u8 = 4;
const CONTAINER_VEHICLE_PART_CONTAINER: u8 = 5;
const CONTAINER_VEHICLE_PART: u8 = 6;
const CONTAINER_PLAYER_INVENTORY: u8 = 7;
const CONTAINER_BAG: u8 = 8;
const CONTAINER_FLOOR: u8 = 9;

/// A container named on the wire (spec I1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContainerRef {
	/// Nothing (0).
	Undefined,
	/// A dead body on a tile (1).
	DeadBody {
		/// The tile.
		tile: TileRef,
		/// Index in the tile's corpse list.
		corpse_index: i16,
	},
	/// An item lying in the world (2).
	WorldItem {
		/// The tile.
		tile: TileRef,
		/// Item id.
		item: i32,
	},
	/// An object with no container index (3).
	Object {
		/// The tile.
		tile: TileRef,
		/// Index in the tile's object list.
		object_index: i16,
	},
	/// A container of an object (4).
	ObjectContainer {
		/// The tile.
		tile: TileRef,
		/// Index in the tile's object list.
		object_index: i16,
		/// Which container of the object.
		container_index: i16,
	},
	/// A container inside a vehicle part (5).
	VehiclePartContainer {
		/// The tile.
		tile: TileRef,
		/// Vehicle online id.
		vehicle: i16,
		/// Index of the part.
		part_index: i16,
		/// Item id.
		item: i32,
	},
	/// A vehicle part (6).
	VehiclePart {
		/// The tile.
		tile: TileRef,
		/// Vehicle online id.
		vehicle: i16,
		/// Index of the part.
		part_index: i16,
	},
	/// A player's inventory (7).
	PlayerInventory {
		/// Local slot from a client, online id from the server.
		player: i16,
	},
	/// A bag in a player's inventory (8).
	Bag {
		/// Local slot from a client, online id from the server.
		player: i16,
		/// Bag item id.
		item: i32,
	},
	/// The floor around a tile (9).
	Floor {
		/// The tile.
		tile: TileRef,
		/// Extra squares (x, y) on the same floor.
		extra_squares: Vec<(i32, i32)>,
	},
}

impl ContainerRef {
	/// Reads a container reference. An unknown type is refused.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let kind = r.u8()?;
		Ok(match kind {
			CONTAINER_UNDEFINED => Self::Undefined,
			CONTAINER_PLAYER_INVENTORY => Self::PlayerInventory { player: r.i16()? },
			CONTAINER_BAG => Self::Bag {
				player: r.i16()?,
				item: r.i32()?,
			},
			CONTAINER_DEAD_BODY..=CONTAINER_VEHICLE_PART | CONTAINER_FLOOR => {
				Self::read_on_tile(kind, r)?
			}
			other => {
				return Err(ProtocolError::UnsupportedVariant {
					what: "container type",
					value: u32::from(other),
				});
			}
		})
	}

	fn read_on_tile(kind: u8, r: &mut Reader) -> Result<Self> {
		let tile = TileRef::read(r)?;
		Ok(match kind {
			CONTAINER_DEAD_BODY => Self::DeadBody {
				tile,
				corpse_index: r.i16()?,
			},
			CONTAINER_WORLD_ITEM => Self::WorldItem {
				tile,
				item: r.i32()?,
			},
			CONTAINER_OBJECT => Self::Object {
				tile,
				object_index: r.i16()?,
			},
			CONTAINER_OBJECT_CONTAINER => Self::ObjectContainer {
				tile,
				object_index: r.i16()?,
				container_index: r.i16()?,
			},
			CONTAINER_VEHICLE_PART_CONTAINER => Self::VehiclePartContainer {
				tile,
				vehicle: r.i16()?,
				part_index: r.i16()?,
				item: r.i32()?,
			},
			CONTAINER_VEHICLE_PART => Self::VehiclePart {
				tile,
				vehicle: r.i16()?,
				part_index: r.i16()?,
			},
			_ => {
				let count = usize::from(r.u8()?);
				Self::Floor {
					tile,
					extra_squares: r.list(count, |r| Ok((r.i32()?, r.i32()?)))?,
				}
			}
		})
	}

	/// Writes a container reference.
	pub fn write(&self, w: &mut Writer) {
		match self {
			Self::Undefined => w.u8(CONTAINER_UNDEFINED),
			Self::PlayerInventory { player } => {
				w.u8(CONTAINER_PLAYER_INVENTORY);
				w.i16(*player);
			}
			Self::Bag { player, item } => {
				w.u8(CONTAINER_BAG);
				w.i16(*player);
				w.i32(*item);
			}
			Self::DeadBody { tile, corpse_index } => {
				write_tile_head(w, CONTAINER_DEAD_BODY, tile);
				w.i16(*corpse_index);
			}
			Self::WorldItem { tile, item } => {
				write_tile_head(w, CONTAINER_WORLD_ITEM, tile);
				w.i32(*item);
			}
			Self::Object { tile, object_index } => {
				write_tile_head(w, CONTAINER_OBJECT, tile);
				w.i16(*object_index);
			}
			Self::ObjectContainer {
				tile,
				object_index,
				container_index,
			} => {
				write_tile_head(w, CONTAINER_OBJECT_CONTAINER, tile);
				w.i16(*object_index);
				w.i16(*container_index);
			}
			Self::VehiclePartContainer {
				tile,
				vehicle,
				part_index,
				item,
			} => {
				write_tile_head(w, CONTAINER_VEHICLE_PART_CONTAINER, tile);
				w.i16(*vehicle);
				w.i16(*part_index);
				w.i32(*item);
			}
			Self::VehiclePart {
				tile,
				vehicle,
				part_index,
			} => {
				write_tile_head(w, CONTAINER_VEHICLE_PART, tile);
				w.i16(*vehicle);
				w.i16(*part_index);
			}
			Self::Floor {
				tile,
				extra_squares,
			} => {
				write_tile_head(w, CONTAINER_FLOOR, tile);
				w.count_u8(extra_squares.len(), "floor squares");
				for &(x, y) in extra_squares {
					w.i32(x);
					w.i32(y);
				}
			}
		}
	}
}

fn write_tile_head(w: &mut Writer, kind: u8, tile: &TileRef) {
	w.u8(kind);
	tile.write(w);
}

/// Transaction state: the request was refused.
pub const TRANSACTION_REJECTED: u8 = 0;

/// Transaction flag: an extra string follows.
const FLAG_EXTRA: u8 = 1;
/// Transaction flag: a direction follows.
const FLAG_DIRECTION: u8 = 2;
/// Transaction flag: a duration follows.
const FLAG_DURATION: u8 = 4;
/// Transaction flag: an offset follows.
const FLAG_OFFSET: u8 = 8;
const KNOWN_FLAGS: u8 = FLAG_EXTRA | FLAG_DIRECTION | FLAG_DURATION | FLAG_OFFSET;

/// One item moved between two containers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransactionEntry {
	/// Item id, -1 when the item is named by its floor object.
	pub item: i32,
	/// Where it comes from.
	pub source: ContainerRef,
	/// Where it goes.
	pub destination: ContainerRef,
}

/// The parts of a transaction that are not a refusal.
#[derive(Debug, Clone, PartialEq)]
pub struct TransactionDetails {
	/// Local slot from a client, online id from the server.
	pub player: i16,
	/// The items moved.
	pub entries: Vec<TransactionEntry>,
	/// Extra string (flag 1).
	pub extra: Option<String>,
	/// Direction (flag 2).
	pub direction: Option<u8>,
	/// Duration in milliseconds (flag 4).
	pub duration_ms: Option<i64>,
	/// Offset x, y, z (flag 8).
	pub offset: Option<[f32; 3]>,
}

/// Item transaction (id 120, both ways), spec I2.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemTransaction {
	/// Transaction id.
	pub id: u8,
	/// 0 reject, 1 request, 2 accept, 3 done.
	pub state: u8,
	/// Present unless the state is [`TRANSACTION_REJECTED`].
	pub details: Option<TransactionDetails>,
}

impl ItemTransaction {
	/// Reads the transaction. Flag bits other than the four known ones are refused.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let id = r.u8()?;
		let state = r.u8()?;
		let details = if state == TRANSACTION_REJECTED {
			None
		} else {
			Some(TransactionDetails::read(r)?)
		};
		Ok(Self { id, state, details })
	}

	/// Writes the transaction.
	pub fn write(&self, w: &mut Writer) {
		w.u8(self.id);
		w.u8(self.state);
		match (&self.details, self.state == TRANSACTION_REJECTED) {
			(None, true) => {}
			(Some(details), false) => details.write(w),
			_ => w.reject(ProtocolError::InvalidValue(
				"a rejected transaction has no details, any other has them",
			)),
		}
	}
}

impl TransactionDetails {
	fn read(r: &mut Reader) -> Result<Self> {
		let player = r.i16()?;
		let count = r.count_i32()?;
		let entries = r.list(count, |r| {
			Ok(TransactionEntry {
				item: r.i32()?,
				source: ContainerRef::read(r)?,
				destination: ContainerRef::read(r)?,
			})
		})?;
		let flags = r.u8()?;
		if flags & !KNOWN_FLAGS != 0 {
			return Err(ProtocolError::UnsupportedVariant {
				what: "transaction flags",
				value: u32::from(flags),
			});
		}
		Ok(Self {
			player,
			entries,
			extra: read_flagged(flags, FLAG_EXTRA, r, |r| r.string())?,
			direction: read_flagged(flags, FLAG_DIRECTION, r, |r| r.u8())?,
			duration_ms: read_flagged(flags, FLAG_DURATION, r, |r| r.i64())?,
			offset: read_flagged(flags, FLAG_OFFSET, r, |r| {
				Ok([r.f32()?, r.f32()?, r.f32()?])
			})?,
		})
	}

	fn flags(&self) -> u8 {
		[
			(FLAG_EXTRA, self.extra.is_some()),
			(FLAG_DIRECTION, self.direction.is_some()),
			(FLAG_DURATION, self.duration_ms.is_some()),
			(FLAG_OFFSET, self.offset.is_some()),
		]
		.into_iter()
		.filter(|&(_, present)| present)
		.fold(0, |flags, (flag, _)| flags | flag)
	}

	fn write(&self, w: &mut Writer) {
		w.i16(self.player);
		w.count_i32(self.entries.len(), "transaction entries");
		for entry in &self.entries {
			w.i32(entry.item);
			entry.source.write(w);
			entry.destination.write(w);
		}
		w.u8(self.flags());
		if let Some(extra) = &self.extra {
			w.string(extra);
		}
		if let Some(direction) = self.direction {
			w.u8(direction);
		}
		if let Some(duration) = self.duration_ms {
			w.i64(duration);
		}
		for value in self.offset.into_iter().flatten() {
			w.f32(value);
		}
	}
}

fn read_flagged<T>(
	flags: u8,
	flag: u8,
	r: &mut Reader,
	read: impl FnOnce(&mut Reader) -> Result<T>,
) -> Result<Option<T>> {
	if flags & flag == 0 {
		return Ok(None);
	}
	read(r).map(Some)
}

/// Items added to a container (id 125, server to client), spec I3. The item list after the reference is a save
/// format and stays in the packet's tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddItemsToContainer {
	/// The container.
	pub container: ContainerRef,
}

impl AddItemsToContainer {
	/// Reads the container reference.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			container: ContainerRef::read(r)?,
		})
	}

	/// Writes the container reference.
	pub fn write(&self, w: &mut Writer) {
		self.container.write(w);
	}
}

/// Items removed from a container (id 126, both ways), spec I4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveItemsFromContainer {
	/// The container.
	pub container: ContainerRef,
	/// Ids of the removed items.
	pub items: Vec<i32>,
}

impl RemoveItemsFromContainer {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let container = ContainerRef::read(r)?;
		let count = r.count_i16()?;
		Ok(Self {
			container,
			items: r.list(count, |r| r.i32())?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		self.container.write(w);
		w.count_i16(self.items.len(), "removed items");
		for &item in &self.items {
			w.i32(item);
		}
	}
}

/// A client asks the server to fill and send a container nobody opened yet (id 134, client to server), spec I5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestItemsForContainer {
	/// Local player slot.
	pub player: i16,
	/// The container.
	pub container: ContainerRef,
}

impl RequestItemsForContainer {
	/// Reads the request.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			player: r.i16()?,
			container: ContainerRef::read(r)?,
		})
	}

	/// Writes the request.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
		self.container.write(w);
	}
}

/// What a player holds in both hands (id 19, client to server), spec I6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquipRequest {
	/// Local player slot.
	pub player: i16,
	/// Item id in the primary hand, -1 for empty.
	pub primary: i32,
	/// Item id in the secondary hand, -1 for empty; equal to the primary for a two-handed item.
	pub secondary: i32,
}

impl EquipRequest {
	/// Reads the request.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			player: r.i16()?,
			primary: r.i32()?,
			secondary: r.i32()?,
		})
	}

	/// Writes the request.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
		w.i32(self.primary);
		w.i32(self.secondary);
	}
}

/// Hand status: nothing held.
const HAND_EMPTY: u8 = 0;
/// Hand status: an item follows as a saved item (not decoded).
const HAND_ITEM: u8 = 1;

/// Another player's hands when nothing is held in the primary hand and the secondary hand is empty or shares the
/// primary item (id 19, server to client), spec I6. A hand with a saved item is refused, so the packet stays raw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EquipAnnouncement {
	/// Online id of the player.
	pub player: i16,
	/// Status byte of the secondary hand (0 empty, 2 same as primary).
	pub secondary_status: u8,
}

impl EquipAnnouncement {
	/// Reads the announcement.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let player = r.i16()?;
		refuse_unless_empty(r.u8()?)?;
		let secondary_status = r.u8()?;
		if secondary_status == HAND_ITEM {
			return Err(saved_item_error(secondary_status));
		}
		Ok(Self {
			player,
			secondary_status,
		})
	}

	/// Writes the announcement.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
		w.u8(HAND_EMPTY);
		w.u8(self.secondary_status);
	}
}

fn refuse_unless_empty(primary_status: u8) -> Result<()> {
	if primary_status == HAND_EMPTY {
		Ok(())
	} else {
		Err(saved_item_error(primary_status))
	}
}

fn saved_item_error(status: u8) -> ProtocolError {
	ProtocolError::UnsupportedVariant {
		what: "hand with a saved item",
		value: u32::from(status),
	}
}
