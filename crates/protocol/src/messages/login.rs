//! Login, refusal and the login queue (spec L2, L9, L12).

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// Queue reply kind that carries a place in the queue (spec L9). Kind 1 means "enter now" and has no more bytes.
pub const QUEUE_KIND_PLACE: u8 = 2;

/// Client to server (id 1): who is logging in (spec L2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Login {
    /// User name.
    pub username: String,
    /// The 60-character bcrypt field, or empty (spec L3). Hashing is the network layer's job.
    pub password_hash: String,
    /// Client version string, "42.22.0" for the pinned build.
    pub client_version: String,
    /// Authentication type, 1 in every observed login.
    pub auth_type: i32,
}

impl Login {
    /// Reads a login.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            username: r.string()?,
            password_hash: r.string()?,
            client_version: r.string()?,
            auth_type: r.i32()?,
        })
    }

    /// Writes a login.
    pub fn write(&self, w: &mut Writer) {
        w.string(&self.username);
        w.string(&self.password_hash);
        w.string(&self.client_version);
        w.i32(self.auth_type);
    }
}

/// Server to client (id 102): why a login was refused, `Code` or `Code##arg1##arg2` (spec L12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessDenied {
    /// The reason string.
    pub reason: String,
}

impl AccessDenied {
    /// Reads a refusal.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            reason: r.string()?,
        })
    }

    /// Writes a refusal.
    pub fn write(&self, w: &mut Writer) {
        w.string(&self.reason);
    }
}

/// Server to client (id 2): the answer to a login queue request (spec L9).
#[derive(Debug, Clone, PartialEq)]
pub struct LoginQueueReply {
    /// 1 enter now, 2 place in queue.
    pub kind: u8,
    /// The server state, present exactly when the kind is [`QUEUE_KIND_PLACE`].
    pub status: Option<QueueStatus>,
}

/// Queue place and server state sent to a queued client (spec L9, source only).
#[derive(Debug, Clone, PartialEq)]
pub struct QueueStatus {
    /// Place in the queue.
    pub place: u8,
    /// Server player limit.
    pub max_players: i16,
    /// Players connected.
    pub players: i16,
    /// Zombies in the world.
    pub zombies: i32,
    /// Zombies killed by fire today.
    pub zombies_killed_by_fire_today: i32,
    /// Zombies killed today.
    pub zombies_killed_today: i32,
    /// Players turned into zombies today.
    pub zombified_players_today: i32,
    /// Players killed by fire today.
    pub players_killed_by_fire_today: i32,
    /// Players killed by a zombie today.
    pub players_killed_by_zombie_today: i32,
    /// Players killed by a player today.
    pub players_killed_by_player_today: i32,
    /// Corpses burned today.
    pub burned_corpses_today: i32,
    /// Server time, minutes.
    pub minutes: u8,
    /// Server time, hour.
    pub hour: u8,
    /// Server date, day.
    pub day: u8,
    /// Server date, month.
    pub month: u8,
    /// Server date, year.
    pub year: i16,
    /// Temperature.
    pub temperature: f32,
    /// Humidity.
    pub humidity: f32,
    /// Rain.
    pub rain: f32,
    /// Wind speed in km/h.
    pub wind_kph: f32,
    /// Wind angle in degrees.
    pub wind_angle: f32,
    /// Fog.
    pub fog: f32,
    /// Season.
    pub season: u8,
    /// Moon phase.
    pub moon: u8,
}

impl LoginQueueReply {
    /// Reads a queue reply.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let kind = r.u8()?;
        let status = if kind == QUEUE_KIND_PLACE {
            Some(QueueStatus::read(r)?)
        } else {
            None
        };
        Ok(Self { kind, status })
    }

    /// Writes a queue reply.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.kind);
        if let Some(status) = &self.status {
            status.write(w);
        }
    }
}

impl QueueStatus {
    fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            place: r.u8()?,
            max_players: r.i16()?,
            players: r.i16()?,
            zombies: r.i32()?,
            zombies_killed_by_fire_today: r.i32()?,
            zombies_killed_today: r.i32()?,
            zombified_players_today: r.i32()?,
            players_killed_by_fire_today: r.i32()?,
            players_killed_by_zombie_today: r.i32()?,
            players_killed_by_player_today: r.i32()?,
            burned_corpses_today: r.i32()?,
            minutes: r.u8()?,
            hour: r.u8()?,
            day: r.u8()?,
            month: r.u8()?,
            year: r.i16()?,
            temperature: r.f32()?,
            humidity: r.f32()?,
            rain: r.f32()?,
            wind_kph: r.f32()?,
            wind_angle: r.f32()?,
            fog: r.f32()?,
            season: r.u8()?,
            moon: r.u8()?,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.u8(self.place);
        w.i16(self.max_players);
        w.i16(self.players);
        w.i32(self.zombies);
        w.i32(self.zombies_killed_by_fire_today);
        w.i32(self.zombies_killed_today);
        w.i32(self.zombified_players_today);
        w.i32(self.players_killed_by_fire_today);
        w.i32(self.players_killed_by_zombie_today);
        w.i32(self.players_killed_by_player_today);
        w.i32(self.burned_corpses_today);
        w.u8(self.minutes);
        w.u8(self.hour);
        w.u8(self.day);
        w.u8(self.month);
        w.i16(self.year);
        w.f32(self.temperature);
        w.f32(self.humidity);
        w.f32(self.rain);
        w.f32(self.wind_kph);
        w.f32(self.wind_angle);
        w.f32(self.fog);
        w.u8(self.season);
        w.u8(self.moon);
    }
}

/// Id 3, both directions: the client reports how long loading took, the server answers 0 (spec L9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoginQueueDone {
    /// Loading time in milliseconds (client to server).
    pub loading_ms: i64,
}

impl LoginQueueDone {
    /// Reads the packet.
    pub fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            loading_ms: r.i64()?,
        })
    }

    /// Writes the packet.
    pub fn write(&self, w: &mut Writer) {
        w.i64(self.loading_ms);
    }
}
