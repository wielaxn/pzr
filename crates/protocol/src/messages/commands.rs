//! Lua commands, global objects and object changes (spec P4.1 to P4.5). These carry `sendClientCommand`,
//! `sendServerCommand`, global object systems and `getModData()` to Lua.

use crate::error::{ProtocolError, Result};
use crate::fields::{LuaTable, ObjectRef, TableForm};
use crate::reader::Reader;
use crate::writer::Writer;

const GLOBAL_SUB_SERVER_COMMAND: u8 = 1;
const GLOBAL_SUB_CLIENT_COMMAND: u8 = 2;
const GLOBAL_SUB_OBJECT_ADDED: u8 = 3;
const GLOBAL_SUB_OBJECT_REMOVED: u8 = 4;
const GLOBAL_SUB_OBJECT_UPDATED: u8 = 5;

const TARGET_FLOOR_OBJECT: u8 = 0;
const TARGET_PLAYER: u8 = 1;
const TARGET_VEHICLE: u8 = 2;
const TARGET_WORLD_ITEM: u8 = 3;
const TARGET_DEAD_BODY: u8 = 4;

/// Change kind 5: the object's name.
pub const CHANGE_NAME: u8 = 5;
/// Change kind 9: the object's sprite.
pub const CHANGE_SPRITE: u8 = 9;

fn read_optional_args(r: &mut Reader) -> Result<Option<LuaTable>> {
    if !r.strict_flag("has-arguments flag")? {
        return Ok(None);
    }
    Ok(Some(LuaTable::read(r, TableForm::Network)?))
}

fn write_optional_args(w: &mut Writer, args: &Option<LuaTable>) {
    w.strict_flag(args.is_some());
    if let Some(table) = args {
        table.write(w);
    }
}

/// A Lua command: module (or global object system), command name and optional arguments.
#[derive(Debug, Clone, PartialEq)]
pub struct LuaCommand {
    /// Module name.
    pub module: String,
    /// Command name.
    pub command: String,
    /// Arguments, in the network table form.
    pub args: Option<LuaTable>,
}

impl LuaCommand {
    fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            module: r.string()?,
            command: r.string()?,
            args: read_optional_args(r)?,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.string(&self.module);
        w.string(&self.command);
        write_optional_args(w, &self.args);
    }
}

/// Client to server (id 198): `sendClientCommand` (spec P4.3).
#[derive(Debug, Clone, PartialEq)]
pub struct ClientCommand {
    /// Local player slot, -1 allowed.
    pub slot: i8,
    /// The command.
    pub command: LuaCommand,
}

impl ClientCommand {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            slot: r.i8()?,
            command: LuaCommand::read(r)?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i8(self.slot);
        self.command.write(w);
    }
}

/// Server to client (id 198): `sendServerCommand` (spec P4.3).
#[derive(Debug, Clone, PartialEq)]
pub struct ServerCommand {
    /// The command.
    pub command: LuaCommand,
}

impl ServerCommand {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            command: LuaCommand::read(r)?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        self.command.write(w);
    }
}

/// Client to server (id 144): a command to a global object system (spec P4.2). Only sub-kind 2 is decoded.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalObjectCommand {
    /// Local player slot, -1 allowed.
    pub slot: i8,
    /// The command; `module` is the global object system name.
    pub command: LuaCommand,
}

impl GlobalObjectCommand {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let slot = r.i8()?;
        match r.u8()? {
            GLOBAL_SUB_CLIENT_COMMAND => Ok(Self {
                slot,
                command: LuaCommand::read(r)?,
            }),
            other => Err(ProtocolError::UnsupportedVariant {
                what: "global object command sub-kind",
                value: u32::from(other),
            }),
        }
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i8(self.slot);
        w.u8(GLOBAL_SUB_CLIENT_COMMAND);
        self.command.write(w);
    }
}

/// A tile address in a global object message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalObjectPlace {
    /// Tile x.
    pub x: i32,
    /// Tile y.
    pub y: i32,
    /// Floor level.
    pub z: i8,
}

impl GlobalObjectPlace {
    fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            x: r.i32()?,
            y: r.i32()?,
            z: r.i8()?,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.i32(self.x);
        w.i32(self.y);
        w.i8(self.z);
    }
}

/// Server to client (id 144): global object system messages (spec P4.1).
#[derive(Debug, Clone, PartialEq)]
pub enum GlobalObjectEvent {
    /// Sub-kind 1: a server command to the system.
    Command(LuaCommand),
    /// Sub-kind 3: an object was added.
    Added(GlobalObjectChange),
    /// Sub-kind 5: an object was updated.
    Updated(GlobalObjectChange),
    /// Sub-kind 4: an object was removed.
    Removed {
        /// Global object system name.
        system: String,
        /// Where the object was.
        place: GlobalObjectPlace,
    },
}

/// An added or updated global object.
#[derive(Debug, Clone, PartialEq)]
pub struct GlobalObjectChange {
    /// Global object system name.
    pub system: String,
    /// Where the object is.
    pub place: GlobalObjectPlace,
    /// The object's fields, in the network table form.
    pub object: LuaTable,
}

impl GlobalObjectEvent {
    /// Reads the message.
    pub fn read(r: &mut Reader) -> Result<Self> {
        match r.u8()? {
            GLOBAL_SUB_SERVER_COMMAND => Ok(Self::Command(LuaCommand::read(r)?)),
            GLOBAL_SUB_OBJECT_ADDED => Ok(Self::Added(GlobalObjectChange::read(r)?)),
            GLOBAL_SUB_OBJECT_UPDATED => Ok(Self::Updated(GlobalObjectChange::read(r)?)),
            GLOBAL_SUB_OBJECT_REMOVED => Ok(Self::Removed {
                system: r.string()?,
                place: GlobalObjectPlace::read(r)?,
            }),
            other => Err(ProtocolError::UnsupportedVariant {
                what: "global object sub-kind",
                value: u32::from(other),
            }),
        }
    }

    /// Writes the message.
    pub fn write(&self, w: &mut Writer) {
        match self {
            Self::Command(command) => {
                w.u8(GLOBAL_SUB_SERVER_COMMAND);
                command.write(w);
            }
            Self::Added(change) => {
                w.u8(GLOBAL_SUB_OBJECT_ADDED);
                change.write(w);
            }
            Self::Updated(change) => {
                w.u8(GLOBAL_SUB_OBJECT_UPDATED);
                change.write(w);
            }
            Self::Removed { system, place } => {
                w.u8(GLOBAL_SUB_OBJECT_REMOVED);
                w.string(system);
                place.write(w);
            }
        }
    }
}

impl GlobalObjectChange {
    fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            system: r.string()?,
            place: GlobalObjectPlace::read(r)?,
            object: LuaTable::read(r, TableForm::Network)?,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.string(&self.system);
        self.place.write(w);
        self.object.write(w);
    }
}

/// Server to client (id 199): an object's mod data (spec P4.4).
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectModData {
    /// The object.
    pub object: ObjectRef,
    /// Its mod data (world-save table form), when it has any.
    pub mod_data: Option<LuaTable>,
}

impl ObjectModData {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let object = ObjectRef::read(r)?;
        let mod_data = if r.strict_flag("has-data flag")? {
            Some(LuaTable::read(r, TableForm::WorldSave)?)
        } else {
            None
        };
        Ok(Self { object, mod_data })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        self.object.write(w);
        w.strict_flag(self.mod_data.is_some());
        if let Some(table) = &self.mod_data {
            table.write(w);
        }
    }
}

/// What an object change is about (spec P4.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChangeTarget {
    /// Target 0: a floor or wall object, by tile and index.
    FloorObject(ChangeTile),
    /// Target 3: a world item, by tile and item id.
    WorldItem(ChangeTile),
    /// Target 4: a dead body, by tile and body index.
    DeadBody(ChangeTile),
    /// Target 1: a player by online id.
    Player(i16),
    /// Target 2: a vehicle by online id.
    Vehicle(i16),
}

/// Tile (as floats) and index of a changed object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChangeTile {
    /// Tile x.
    pub x: f32,
    /// Tile y.
    pub y: f32,
    /// Floor level.
    pub z: f32,
    /// Object, item or body index.
    pub index: i32,
}

/// Server to client (id 200): one property of an object changed. Only changes 5 (name) and 9 (sprite) are decoded;
/// the data of other changes stays in the tail (spec P4.5).
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectChange {
    /// The changed object.
    pub target: ChangeTarget,
    /// Change kind.
    pub change: u8,
    /// The data of change 5 or 9.
    pub detail: ChangeDetail,
}

/// The decoded data of an object change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeDetail {
    /// Change 5: the new name.
    Name(String),
    /// Change 9: sprite id and sprite name.
    Sprite {
        /// Sprite id.
        sprite_id: i32,
        /// Sprite name.
        sprite: String,
    },
    /// Any other change: the data is left in the tail.
    Undecoded,
}

impl ChangeTile {
    fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            x: r.f32()?,
            y: r.f32()?,
            z: r.f32()?,
            index: r.i32()?,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.f32(self.x);
        w.f32(self.y);
        w.f32(self.z);
        w.i32(self.index);
    }
}

impl ChangeTarget {
    fn read(r: &mut Reader) -> Result<Self> {
        match r.u8()? {
            TARGET_FLOOR_OBJECT => Ok(Self::FloorObject(ChangeTile::read(r)?)),
            TARGET_WORLD_ITEM => Ok(Self::WorldItem(ChangeTile::read(r)?)),
            TARGET_DEAD_BODY => Ok(Self::DeadBody(ChangeTile::read(r)?)),
            TARGET_PLAYER => Ok(Self::Player(r.i16()?)),
            TARGET_VEHICLE => Ok(Self::Vehicle(r.i16()?)),
            other => Err(ProtocolError::UnsupportedVariant {
                what: "object change target",
                value: u32::from(other),
            }),
        }
    }

    fn write(&self, w: &mut Writer) {
        match self {
            Self::FloorObject(tile) => {
                w.u8(TARGET_FLOOR_OBJECT);
                tile.write(w);
            }
            Self::WorldItem(tile) => {
                w.u8(TARGET_WORLD_ITEM);
                tile.write(w);
            }
            Self::DeadBody(tile) => {
                w.u8(TARGET_DEAD_BODY);
                tile.write(w);
            }
            Self::Player(id) => {
                w.u8(TARGET_PLAYER);
                w.i16(*id);
            }
            Self::Vehicle(id) => {
                w.u8(TARGET_VEHICLE);
                w.i16(*id);
            }
        }
    }
}

impl ObjectChange {
    /// Reads the packet head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let target = ChangeTarget::read(r)?;
        let change = r.u8()?;
        let detail = match change {
            CHANGE_NAME => ChangeDetail::Name(r.string()?),
            CHANGE_SPRITE => ChangeDetail::Sprite {
                sprite_id: r.i32()?,
                sprite: r.string()?,
            },
            _ => ChangeDetail::Undecoded,
        };
        Ok(Self {
            target,
            change,
            detail,
        })
    }

    /// Writes the packet head.
    pub fn write(&self, w: &mut Writer) {
        self.target.write(w);
        w.u8(self.change);
        match (&self.detail, self.change) {
            (ChangeDetail::Name(name), CHANGE_NAME) => w.string(name),
            (ChangeDetail::Sprite { sprite_id, sprite }, CHANGE_SPRITE) => {
                w.i32(*sprite_id);
                w.string(sprite);
            }
            (ChangeDetail::Undecoded, change)
                if change != CHANGE_NAME && change != CHANGE_SPRITE => {}
            _ => w.reject(ProtocolError::InvalidValue(
                "change detail does not match the change kind",
            )),
        }
    }
}
