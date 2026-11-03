//! Which way a packet travels. The same type id can have a different body in each direction (spec envelope doc).

/// Direction of a packet, from the point of view of the connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Direction {
    /// Sent by a client to the server.
    ClientToServer,
    /// Sent by the server to a client.
    ServerToClient,
}

impl Direction {
    /// Short name used in reports: `c2s` or `s2c`.
    pub fn short_name(self) -> &'static str {
        match self {
            Self::ClientToServer => "c2s",
            Self::ServerToClient => "s2c",
        }
    }

    /// Parses `c2s` or `s2c`.
    pub fn from_short_name(name: &str) -> Option<Self> {
        match name {
            "c2s" => Some(Self::ClientToServer),
            "s2c" => Some(Self::ServerToClient),
            _ => None,
        }
    }
}
