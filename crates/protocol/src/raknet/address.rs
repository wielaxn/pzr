//! The address form used inside handshake messages (spec T3.1).

use std::net::Ipv4Addr;

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;
use crate::writer::Writer;

/// Bytes of an encoded address: version, four address bytes, port.
pub const ADDRESS_BYTES: usize = 7;
/// The only address version that occurs (spec T3.1).
const ADDRESS_VERSION_4: u8 = 4;

/// An IPv4 address and port. On the wire each address byte is sent inverted (`255 - byte`), so 127.0.0.1 is
/// `04 80 ff ff fe` (spec T3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Address {
    /// The host address.
    pub ip: Ipv4Addr,
    /// The UDP port.
    pub port: u16,
}

impl Address {
    /// Reads one address.
    pub fn read(r: &mut Reader) -> Result<Self> {
        if r.u8()? != ADDRESS_VERSION_4 {
            return Err(ProtocolError::InvalidValue(
                "only version-4 addresses are used",
            ));
        }
        let [a, b, c, d] = [r.u8()?, r.u8()?, r.u8()?, r.u8()?];
        let ip = Ipv4Addr::new(!a, !b, !c, !d);
        Ok(Self { ip, port: r.u16()? })
    }

    /// Writes the address.
    pub fn write(&self, w: &mut Writer) {
        w.u8(ADDRESS_VERSION_4);
        for byte in self.ip.octets() {
            w.u8(!byte);
        }
        w.u16(self.port);
    }
}
