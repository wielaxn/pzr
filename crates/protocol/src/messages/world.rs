//! Server state and world updates sent to the client (spec P2.6 to P2.13, P4.6 to P4.10, L7).

use crate::error::{ProtocolError, Result};
use crate::fields::{Flag, LuaTable, Role, TableForm};
use crate::reader::Reader;
use crate::writer::Writer;

/// Overlay sprite object kind 1: a world object found by tile (spec P4.9).
pub const OVERLAY_KIND_TILE_OBJECT: u8 = 1;

/// Loaded map cells (id 39, server to client), spec P2.8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerMapCells {
    /// Character slot.
    pub slot: u8,
    /// Player tile x.
    pub center_x: i32,
    /// Player tile y.
    pub center_y: i32,
    /// The client's chunk grid width.
    pub grid_width: u8,
    /// One flag per server map cell around the centre, row by row.
    pub loaded: Vec<Flag>,
}

impl ServerMapCells {
    /// Reads the packet; every byte after the grid width is a flag.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let slot = r.u8()?;
        let center_x = r.i32()?;
        let center_y = r.i32()?;
        let grid_width = r.u8()?;
        let flag_count = r.remaining();
        Ok(Self {
            slot,
            center_x,
            center_y,
            grid_width,
            loaded: r.list(flag_count, |r| r.flag())?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
        w.i32(self.center_x);
        w.i32(self.center_y);
        w.u8(self.grid_width);
        for &flag in &self.loaded {
            w.flag(flag);
        }
    }
}

/// Clock sync (id 106, server to client), spec P2.6.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockSync {
    /// Whether the server is fast-forwarding time.
    pub fast_forward: Flag,
    /// Time of day in hours.
    pub time_of_day: f32,
    /// Nights survived.
    pub nights_survived: i32,
}

impl ClockSync {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            fast_forward: r.flag()?,
            time_of_day: r.f32()?,
            nights_survived: r.i32()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.flag(self.fast_forward);
        w.f32(self.time_of_day);
        w.i32(self.nights_survived);
    }
}

/// Time sync (id 100, both directions), spec P2.7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSync {
    /// The client's nanosecond clock.
    pub client_time: i64,
    /// The server's nanosecond clock, 0 from the client.
    pub server_time: i64,
}

impl TimeSync {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            client_time: r.i64()?,
            server_time: r.i64()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i64(self.client_time);
        w.i64(self.server_time);
    }
}

/// A spawn region (id 117, server to client), spec L7.
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnRegion {
    /// 1-based region index.
    pub index: i32,
    /// `name`, `file` and `points` of the region.
    pub table: LuaTable,
}

impl SpawnRegion {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            index: r.i32()?,
            table: LuaTable::read(r, TableForm::WorldSave)?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i32(self.index);
        self.table.write(w);
    }
}

/// One player in the scoreboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoreboardEntry {
    /// Account name.
    pub username: String,
    /// Character display name.
    pub display_name: String,
    /// Ping in milliseconds.
    pub ping: i16,
}

/// Scoreboard answer (id 187, server to client), spec P2.9.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scoreboard {
    /// The players.
    pub players: Vec<ScoreboardEntry>,
}

impl Scoreboard {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let count = r.count_i32()?;
        let players = r.list(count, |r| {
            Ok(ScoreboardEntry {
                username: r.string()?,
                display_name: r.string()?,
                ping: r.i16()?,
            })
        })?;
        Ok(Self { players })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.count_i32(self.players.len(), "scoreboard");
        for player in &self.players {
            w.string(&player.username);
            w.string(&player.display_name);
            w.i16(player.ping);
        }
    }
}

/// Head of the climate update (id 191, server to client): the kind; the climate state follows in the tail
/// (spec P2.13).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClimateUpdate {
    /// 0 is the full state.
    pub kind: u8,
}

impl ClimateUpdate {
    /// Reads the head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self { kind: r.u8()? })
    }

    /// Writes the head.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.kind);
    }
}

/// Puddles (id 192, server to client), spec P2.12.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Puddles {
    /// Wet ground.
    pub wet_ground: f32,
    /// Puddle size.
    pub puddle_size: f32,
    /// Muddy puddles.
    pub muddy_puddles: f32,
}

impl Puddles {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            wet_ground: r.f32()?,
            puddle_size: r.f32()?,
            muddy_puddles: r.f32()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.f32(self.wet_ground);
        w.f32(self.puddle_size);
        w.f32(self.muddy_puddles);
    }
}

/// Extra info about a player: role and cheat flags (id 222, server to client), spec P2.10.
#[derive(Debug, Clone, PartialEq)]
pub struct ExtraInfo {
    /// Player online id.
    pub player: i16,
    /// The player's role.
    pub role: Role,
    /// The 27 booleans that follow (forced, admin tag, god mode and so on); every byte after the role.
    pub flags: Vec<Flag>,
}

impl ExtraInfo {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let player = r.i16()?;
        let role = Role::read(r)?;
        let flag_count = r.remaining();
        Ok(Self {
            player,
            role,
            flags: r.list(flag_count, |r| r.flag())?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
        self.role.write(w);
        for &flag in &self.flags {
            w.flag(flag);
        }
    }
}

/// Vehicle towing state (id 75, server to client), spec P2.11.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleTowingState {
    /// (towed vehicle id, towing vehicle id) pairs.
    pub pairs: Vec<(i16, i16)>,
}

impl VehicleTowingState {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let count = r.count_i32()?;
        Ok(Self {
            pairs: r.list(count, |r| Ok((r.i16()?, r.i16()?)))?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.count_i32(self.pairs.len(), "towing pairs");
        for &(towed, towing) in &self.pairs {
            w.i16(towed);
            w.i16(towing);
        }
    }
}

/// Head of a tile object sync (id 197, server to client); an object-specific body follows in the tail (spec P4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileObjectSync {
    /// Tile x.
    pub x: i32,
    /// Tile y.
    pub y: i32,
    /// Floor level.
    pub z: i32,
    /// Index in the tile's object list.
    pub index: u8,
    /// Whether the object exists.
    pub exists: u8,
    /// State byte.
    pub state: u8,
}

impl TileObjectSync {
    /// Reads the head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            x: r.i32()?,
            y: r.i32()?,
            z: r.i32()?,
            index: r.u8()?,
            exists: r.u8()?,
            state: r.u8()?,
        })
    }

    /// Writes the head.
    pub fn write(&self, w: &mut Writer) {
        w.i32(self.x);
        w.i32(self.y);
        w.i32(self.z);
        w.u8(self.index);
        w.u8(self.exists);
        w.u8(self.state);
    }
}

/// Blood on the floor (id 94, server to client), spec P4.7.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AddBlood {
    /// Splatter position (x, y, z).
    pub position: [f32; 3],
    /// Splatter type.
    pub splatter_type: i32,
    /// The tile (x, y, z).
    pub tile: [f32; 3],
}

impl AddBlood {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            position: [r.f32()?, r.f32()?, r.f32()?],
            splatter_type: r.i32()?,
            tile: [r.f32()?, r.f32()?, r.f32()?],
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        for value in self.position {
            w.f32(value);
        }
        w.i32(self.splatter_type);
        for value in self.tile {
            w.f32(value);
        }
    }
}

/// Remove a world item (id 132, server to client), spec P4.8.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RemoveItemFromSquare {
    /// Tile x.
    pub x: i32,
    /// Tile y.
    pub y: i32,
    /// Floor level.
    pub z: i8,
    /// Index in the tile's item list.
    pub index: i16,
}

impl RemoveItemFromSquare {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            x: r.i32()?,
            y: r.i32()?,
            z: r.i8()?,
            index: r.i16()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i32(self.x);
        w.i32(self.y);
        w.i8(self.z);
        w.i16(self.index);
    }
}

/// The world object an overlay sprite is drawn on (object kind 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverlayObject {
    /// Index in the tile's object list.
    pub id: i16,
    /// Tile x.
    pub x: i32,
    /// Tile y.
    pub y: i32,
    /// Floor level.
    pub z: i8,
}

/// Overlay sprite (id 211, server to client), spec P4.9.
#[derive(Debug, Clone, PartialEq)]
pub struct OverlaySprite {
    /// Object kind byte; 1 means the object follows.
    pub object_kind: u8,
    /// The object, present exactly for [`OVERLAY_KIND_TILE_OBJECT`].
    pub object: Option<OverlayObject>,
    /// Sprite name.
    pub sprite: String,
    /// Tint as red, green, blue, alpha; -1 each means no tint.
    pub color: [f32; 4],
}

impl OverlaySprite {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let object_kind = r.u8()?;
        let object = if object_kind == OVERLAY_KIND_TILE_OBJECT {
            Some(OverlayObject {
                id: r.i16()?,
                x: r.i32()?,
                y: r.i32()?,
                z: r.i8()?,
            })
        } else {
            None
        };
        Ok(Self {
            object_kind,
            object,
            sprite: r.string()?,
            color: [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.object_kind);
        match (self.object, self.object_kind == OVERLAY_KIND_TILE_OBJECT) {
            (Some(object), true) => {
                w.i16(object.id);
                w.i32(object.x);
                w.i32(object.y);
                w.i8(object.z);
            }
            (None, false) => {}
            _ => w.reject(ProtocolError::InvalidValue(
                "overlay object only with object kind 1",
            )),
        }
        w.string(&self.sprite);
        for channel in self.color {
            w.f32(channel);
        }
    }
}

/// Head of a game-entity message (id 301, both directions); the kind-specific body follows in the tail
/// (spec P4.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameEntityHead {
    /// Entity network id.
    pub entity: i64,
    /// Owner player online id, -1 for none.
    pub player: i16,
    /// Component id, -1 for the entity itself.
    pub component: i16,
    /// Message kind.
    pub kind: u16,
}

impl GameEntityHead {
    /// Reads the head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            entity: r.i64()?,
            player: r.i16()?,
            component: r.i16()?,
            kind: r.u16()?,
        })
    }

    /// Writes the head.
    pub fn write(&self, w: &mut Writer) {
        w.i64(self.entity);
        w.i16(self.player);
        w.i16(self.component);
        w.u16(self.kind);
    }
}
