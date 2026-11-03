//! Default delivery of each packet type (spec E3, `packet-ids.tsv`).

use crate::game::packet_table::PACKET_TABLE;
use crate::raknet::Reliability;

/// Send priority of a type (not on the wire): 0 immediate to 3 low (spec E3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    /// 0.
    Immediate,
    /// 1.
    High,
    /// 2.
    Medium,
    /// 3.
    Low,
}

/// What the spec table says about one packet type. A sender may use another reliability (spec E3.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketInfo {
    /// The type id.
    pub id: u16,
    /// Plain-word label (`login queue request`).
    pub label: &'static str,
    /// Who handles it: S server, C client, L client while loading, `-` none.
    pub handled_by: &'static str,
    /// Send priority.
    pub priority: Priority,
    /// Default reliability (unreliable, unreliable sequenced, reliable or reliable ordered).
    pub reliability: Reliability,
    /// Default ordering channel, used by the sequenced and ordered types.
    pub channel: u8,
}

/// The table row of a type id, or `None` for ids from 303 up, which do not exist in the pinned build.
pub fn packet_info(type_id: u16) -> Option<&'static PacketInfo> {
    PACKET_TABLE.get(usize::from(type_id))
}
