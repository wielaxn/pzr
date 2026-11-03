//! The leading sections of the connection-details download, data set 0 (spec L4.7 to L4.11). Later sections
//! (sandbox options, game time, world dictionary) are not specified and stay undecoded.

use crate::error::Result;
use crate::fields::{Flag, Role, StringMap};
use crate::reader::Reader;
use crate::writer::Writer;

/// Steam relay details, present only with Steam (spec L4.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteamRelay {
    /// The host's Steam id.
    pub host_steam_id: i64,
    /// Server name.
    pub server_name: String,
}

/// One entry of the mod list (spec L4.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModEntry {
    /// Mod id.
    pub mod_id: String,
    /// Workshop id.
    pub workshop_id: String,
    /// Display name.
    pub display_name: String,
}

/// What the server tells a joining client first.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionDetails {
    /// Host flag.
    pub is_host: Flag,
    /// Player limit.
    pub max_players: i32,
    /// Steam relay, when used.
    pub steam_relay: Option<SteamRelay>,
    /// The player's slot.
    pub player_slot: u8,
    /// The player's role.
    pub role: Role,
    /// Map folder list as typed in the server settings.
    pub map: String,
    /// Mods the server runs.
    pub mods: Vec<ModEntry>,
    /// Start position (x, y, z).
    pub start: [i32; 3],
    /// The server options a client may see.
    pub options: StringMap,
}

impl ConnectionDetails {
    /// Reads the leading sections from the start of the reassembled data set and returns them with the number of
    /// bytes they cover.
    pub fn read_prefix(data: &[u8]) -> Result<(Self, usize)> {
        let mut r = Reader::new(data);
        let details = Self::read(&mut r)?;
        Ok((details, r.position()))
    }

    fn read(r: &mut Reader) -> Result<Self> {
        let is_host = r.flag()?;
        let max_players = r.i32()?;
        let steam_relay = if r.strict_flag("steam relay flag")? {
            Some(SteamRelay {
                host_steam_id: r.i64()?,
                server_name: r.string()?,
            })
        } else {
            None
        };
        let player_slot = r.u8()?;
        let role = Role::read(r)?;
        let map = r.string()?;
        let mod_count = r.count_i32()?;
        let mods = r.list(mod_count, |r| {
            Ok(ModEntry {
                mod_id: r.string()?,
                workshop_id: r.string()?,
                display_name: r.string()?,
            })
        })?;
        let start = [r.i32()?, r.i32()?, r.i32()?];
        let options = StringMap::read(r)?;
        Ok(Self {
            is_host,
            max_players,
            steam_relay,
            player_slot,
            role,
            map,
            mods,
            start,
            options,
        })
    }

    /// Writes the leading sections.
    pub fn write(&self, w: &mut Writer) {
        w.flag(self.is_host);
        w.i32(self.max_players);
        w.strict_flag(self.steam_relay.is_some());
        if let Some(relay) = &self.steam_relay {
            w.i64(relay.host_steam_id);
            w.string(&relay.server_name);
        }
        w.u8(self.player_slot);
        self.role.write(w);
        w.string(&self.map);
        w.count_i32(self.mods.len(), "mods");
        for entry in &self.mods {
            w.string(&entry.mod_id);
            w.string(&entry.workshop_id);
            w.string(&entry.display_name);
        }
        for coordinate in self.start {
            w.i32(coordinate);
        }
        self.options.write(w);
    }
}
