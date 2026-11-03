//! Messages about the player and the characters around it: movement, state changes, skills, zombie and animal
//! interest (spec P1).

use crate::error::{ProtocolError, Result};
use crate::fields::{Flag, StateTable, StringMap};
use crate::reader::Reader;
use crate::writer::Writer;

/// Player update prediction kind 2: the player follows a path, and the target comes after the distance (spec P1.1).
pub const PREDICTION_PATH_FOLLOWING: u8 = 2;

/// Player update (ids 13 reliable, 14 unreliable sequenced; client to server, rebroadcast to other clients), spec P1.1.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerUpdate {
    /// Slot from the client, online id on the rebroadcast.
    pub player: i16,
    /// Prediction kind: 0 and 1 seen, 2 is path following.
    pub prediction_kind: u8,
    /// Position x in tiles.
    pub x: f32,
    /// Position y in tiles.
    pub y: f32,
    /// Floor level.
    pub z: f32,
    /// Facing angle in radians.
    pub direction: f32,
    /// Movement angle in radians.
    pub move_direction: f32,
    /// Movement speed.
    pub speed: f32,
    /// Predicted travel in 1/8 tile.
    pub distance: u8,
    /// Path target (x, y), present exactly for [`PREDICTION_PATH_FOLLOWING`].
    pub path_target: Option<(f32, f32)>,
    /// Animation booleans as bit flags.
    pub flags: u16,
    /// (variable id, value) pairs: idle speed, walk injury, walk speed and so on.
    pub variables: Vec<(u8, f32)>,
    /// Whether the player is disconnecting.
    pub disconnected: Flag,
    /// Online id of a vehicle that hit the player, -1 for none.
    pub hit_vehicle: i16,
}

impl PlayerUpdate {
    /// Reads the update.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let player = r.i16()?;
        let prediction_kind = r.u8()?;
        let (x, y, z) = (r.f32()?, r.f32()?, r.f32()?);
        let (direction, move_direction, speed) = (r.f32()?, r.f32()?, r.f32()?);
        let distance = r.u8()?;
        let path_target = if prediction_kind == PREDICTION_PATH_FOLLOWING {
            Some((r.f32()?, r.f32()?))
        } else {
            None
        };
        let flags = r.u16()?;
        let variable_count = usize::from(r.u8()?);
        let variables = r.list(variable_count, |r| Ok((r.u8()?, r.f32()?)))?;
        Ok(Self {
            player,
            prediction_kind,
            x,
            y,
            z,
            direction,
            move_direction,
            speed,
            distance,
            path_target,
            flags,
            variables,
            disconnected: r.flag()?,
            hit_vehicle: r.i16()?,
        })
    }

    /// Writes the update.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.player);
        w.u8(self.prediction_kind);
        for value in [
            self.x,
            self.y,
            self.z,
            self.direction,
            self.move_direction,
            self.speed,
        ] {
            w.f32(value);
        }
        w.u8(self.distance);
        self.write_path_target(w);
        w.u16(self.flags);
        w.count_u8(self.variables.len(), "player update variables");
        for &(id, value) in &self.variables {
            w.u8(id);
            w.f32(value);
        }
        w.flag(self.disconnected);
        w.i16(self.hit_vehicle);
    }

    fn write_path_target(&self, w: &mut Writer) {
        let following_path = self.prediction_kind == PREDICTION_PATH_FOLLOWING;
        match self.path_target {
            Some((x, y)) if following_path => {
                w.f32(x);
                w.f32(y);
            }
            None if !following_path => {}
            _ => w.reject(ProtocolError::InvalidValue(
                "path target only with the path-following prediction kind",
            )),
        }
    }
}

/// Character state change (id 87, both directions), spec P1.2.
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterState {
    /// Position x.
    pub x: f32,
    /// Position y.
    pub y: f32,
    /// Floor level.
    pub z: f32,
    /// Online id or slot of the character.
    pub character: i16,
    /// 1 player, 2 zombie, 3 animal.
    pub character_kind: u8,
    /// Identifier of the state (part of the wire format).
    pub state: String,
    /// Sub-state flag.
    pub sub_state: Flag,
    /// State parameters.
    pub params: StateTable,
    /// Animation events.
    pub events: StringMap,
    /// 0 enter, 1 execute, 2 exit.
    pub stage: i32,
}

impl CharacterState {
    /// Reads the state change.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            x: r.f32()?,
            y: r.f32()?,
            z: r.f32()?,
            character: r.i16()?,
            character_kind: r.u8()?,
            state: r.string()?,
            sub_state: r.flag()?,
            params: StateTable::read(r)?,
            events: StringMap::read(r)?,
            stage: r.i32()?,
        })
    }

    /// Writes the state change.
    pub fn write(&self, w: &mut Writer) {
        w.f32(self.x);
        w.f32(self.y);
        w.f32(self.z);
        w.i16(self.character);
        w.u8(self.character_kind);
        w.string(&self.state);
        w.flag(self.sub_state);
        self.params.write(w);
        self.events.write(w);
        w.i32(self.stage);
    }
}

/// Skill levels the server needs for movement checks (id 209, client to server), spec P1.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillLevels {
    /// Character slot.
    pub slot: u8,
    /// Sneak level.
    pub sneak: i32,
    /// Strength level.
    pub strength: i32,
    /// Fitness level.
    pub fitness: i32,
}

impl SkillLevels {
    /// Reads the levels.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            slot: r.u8()?,
            sneak: r.i32()?,
            strength: r.i32()?,
            fitness: r.i32()?,
        })
    }

    /// Writes the levels.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
        w.i32(self.sneak);
        w.i32(self.strength);
        w.i32(self.fitness);
    }
}

/// Radio frequencies the player has equipped (id 210, client to server), spec P1.4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioFrequencies {
    /// Character slot.
    pub slot: u8,
    /// The frequencies.
    pub frequencies: Vec<i32>,
}

impl RadioFrequencies {
    /// Reads the list.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let slot = r.u8()?;
        let count = r.count_i32()?;
        Ok(Self {
            slot,
            frequencies: r.list(count, |r| r.i32())?,
        })
    }

    /// Writes the list.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.slot);
        w.count_i32(self.frequencies.len(), "radio frequencies");
        for &frequency in &self.frequencies {
            w.i32(frequency);
        }
    }
}

/// Online ids of zombies the client sees but does not know (id 51, client to server), spec P1.5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZombieRequest {
    /// Zombie online ids.
    pub zombies: Vec<i16>,
}

impl ZombieRequest {
    /// Reads the request.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let count = r.count_i16()?;
        Ok(Self {
            zombies: r.list(count, |r| r.i16())?,
        })
    }

    /// Writes the request.
    pub fn write(&self, w: &mut Writer) {
        w.count_i16(self.zombies.len(), "zombie request");
        for &zombie in &self.zombies {
            w.i16(zombie);
        }
    }
}

/// Animals the client dropped and animals it wants (id 61, client to server), spec P1.6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimalRequest {
    /// Online ids of animals the client deleted.
    pub deleted: Vec<i16>,
    /// Online ids of animals the client asks about.
    pub requested: Vec<i16>,
}

impl AnimalRequest {
    /// Reads the request.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let deleted_count = r.count_i32()?;
        let deleted = r.list(deleted_count, |r| r.i16())?;
        let requested_count = r.count_i32()?;
        let requested = r.list(requested_count, |r| r.i16())?;
        Ok(Self { deleted, requested })
    }

    /// Writes the request.
    pub fn write(&self, w: &mut Writer) {
        for list in [&self.deleted, &self.requested] {
            w.count_i32(list.len(), "animal request");
            for &animal in list {
                w.i16(animal);
            }
        }
    }
}

/// Which player now simulates a zombie (id 55, server to client), spec P1.7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZombieControl {
    /// Zombie online id.
    pub zombie: i16,
    /// Player online id.
    pub player: i16,
}

impl ZombieControl {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            zombie: r.i16()?,
            player: r.i16()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i16(self.zombie);
        w.i16(self.player);
    }
}
