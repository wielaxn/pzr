//! The game packet envelope (spec E1): `0x86`, a big-endian u16 type id, then the body.

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;

/// First byte of every game packet (spec E1.1). Connection-level messages start with a smaller value.
pub const GAME_PACKET_MARKER: u8 = 0x86;
/// Bytes before the body: marker and type id (spec E1.1, E1.2).
pub const ENVELOPE_BYTES: usize = 3;

/// A game packet split into its type id and body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope<'a> {
    /// The packet type, 0 to 302 in the pinned build.
    pub type_id: u16,
    /// Everything after the type id; its length is the payload length minus 3 (spec E1.3).
    pub body: &'a [u8],
}

/// True when a reassembled message is a game packet and not a connection-level message.
pub fn is_game_packet(payload: &[u8]) -> bool {
    payload.first() == Some(&GAME_PACKET_MARKER)
}

/// Splits a reassembled payload. A payload that does not start with the marker, or is shorter than the envelope, is
/// an error. Type ids above 302 are not rejected here: the caller drops unknown types (spec E1.2).
pub fn split_envelope(payload: &[u8]) -> Result<Envelope<'_>> {
    if !is_game_packet(payload) {
        return Err(ProtocolError::InvalidValue("not a game packet"));
    }
    let mut r = Reader::new(payload);
    r.u8()?;
    let type_id = r.u16()?;
    Ok(Envelope {
        type_id,
        body: r.rest(),
    })
}

/// Joins the marker, the type id and a body into one payload.
pub fn build_envelope(type_id: u16, body: &[u8]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(ENVELOPE_BYTES + body.len());
    payload.push(GAME_PACKET_MARKER);
    payload.extend_from_slice(&type_id.to_be_bytes());
    payload.extend_from_slice(body);
    payload
}
