//! Saved characters, character creation and entering the world (spec L8, L10, L11).

use crate::error::{ProtocolError, Result};
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// Player id in a connected-player packet that marks the form sent to the player itself (spec L11).
pub const OWN_PLAYER_MARKER: i16 = -1;

/// Client to server (id 4): ask for the saved character in a slot, 0 to 3 (spec L8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadProfileRequest {
    /// Character slot.
    pub slot: u8,
}

impl LoadProfileRequest {
    /// Reads the request.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self { slot: r.u8()? })
    }

    /// Writes the request.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
    }
}

/// Server to client (id 4): the saved character of a slot, or none (spec L8).
#[derive(Debug, Clone, PartialEq)]
pub struct LoadProfileReply {
    /// The slot asked for, echoed.
    pub slot: u8,
    /// The saved character, when the slot has one.
    pub saved: Option<SavedProfile>,
}

/// A saved character as listed to the client (spec L8).
#[derive(Debug, Clone, PartialEq)]
pub struct SavedProfile {
    /// Saved x.
    pub x: f32,
    /// Saved y.
    pub y: f32,
    /// Saved z.
    pub z: f32,
    /// World version of the save.
    pub world_version: i32,
    /// Whether the character is dead.
    pub dead: Flag,
    /// User name.
    pub username: String,
    /// The saved character bytes (a save format the spec does not define).
    pub character: Vec<u8>,
}

impl LoadProfileReply {
    /// Reads the reply.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let exists = r.strict_flag("saved character flag")?;
        let slot = r.u8()?;
        let saved = if exists {
            Some(SavedProfile::read(r)?)
        } else {
            None
        };
        Ok(Self { slot, saved })
    }

    /// Writes the reply.
    pub fn write(&self, w: &mut Writer) {
        w.strict_flag(self.saved.is_some());
        w.u8(self.slot);
        if let Some(saved) = &self.saved {
            saved.write(w);
        }
    }
}

impl SavedProfile {
    fn read(r: &mut Reader) -> Result<Self> {
        let (x, y, z) = (r.f32()?, r.f32()?, r.f32()?);
        let world_version = r.i32()?;
        let dead = r.flag()?;
        let username = r.string()?;
        let length = r.count_i32()?;
        let character = r.take(length)?.to_vec();
        Ok(Self {
            x,
            y,
            z,
            world_version,
            dead,
            username,
            character,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.f32(self.x);
        w.f32(self.y);
        w.f32(self.z);
        w.i32(self.world_version);
        w.flag(self.dead);
        w.string(&self.username);
        w.count_i32(self.character.len(), "saved character");
        w.bytes(&self.character);
    }
}

/// Client to server (id 5): create a character. Only the first two fields are decoded; the three saved structures
/// and the trait list that follow stay in the packet tail (spec L10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatePlayerRequest {
    /// Character slot.
    pub slot: u8,
    /// Spawn region name, or `WithPlayer1` to `WithPlayer4`.
    pub spawn_region: String,
}

impl CreatePlayerRequest {
    /// Reads the head of the request.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            slot: r.u8()?,
            spawn_region: r.string()?,
        })
    }

    /// Writes the head of the request.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
        w.string(&self.spawn_region);
    }
}

/// Server to client (id 5): the slot; the saved player follows in the tail (spec L10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CreatePlayerReply {
    /// Character slot.
    pub slot: u8,
}

impl CreatePlayerReply {
    /// Reads the head of the reply.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self { slot: r.u8()? })
    }

    /// Writes the head of the reply.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
    }
}

/// Client to server (id 6): the player enters the world (spec L11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerConnect {
    /// Character slot.
    pub slot: u8,
    /// The client's chunk grid width, 13 in the capture.
    pub view_range: u8,
    /// Flags, 0 in the capture.
    pub extra_flags: u8,
}

impl PlayerConnect {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            slot: r.u8()?,
            view_range: r.u8()?,
            extra_flags: r.u8()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
        w.u8(self.view_range);
        w.u8(self.extra_flags);
    }
}

/// Server to client (id 7): a player connected. The player's own form is decoded up to the online id; the game time
/// and player fields that follow stay in the tail (spec L11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerConnected {
    /// The form sent to the new player: marker -1, then slot and online id.
    Own {
        /// Character slot.
        slot: u8,
        /// Server-assigned online id.
        online_id: i16,
    },
    /// The form sent to other players: the new player's online id.
    Other {
        /// Server-assigned online id.
        online_id: i16,
    },
}

impl PlayerConnected {
    /// Reads the packet head.
    pub fn read(r: &mut Reader) -> Result<Self> {
        match r.i16()? {
            OWN_PLAYER_MARKER => Ok(Self::Own {
                slot: r.u8()?,
                online_id: r.i16()?,
            }),
            online_id => Ok(Self::Other { online_id }),
        }
    }

    /// Writes the packet head. A marker id in the other form is refused, since it would read back as the own form.
    pub fn write(&self, w: &mut Writer) {
        match *self {
            Self::Own { slot, online_id } => {
                w.i16(OWN_PLAYER_MARKER);
                w.u8(slot);
                w.i16(online_id);
            }
            Self::Other { online_id } if online_id == OWN_PLAYER_MARKER => w.reject(
                ProtocolError::InvalidValue("online id -1 marks the own-player form"),
            ),
            Self::Other { online_id } => w.i16(online_id),
        }
    }
}
