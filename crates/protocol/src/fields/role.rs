//! A player's role (spec E4.4): name, colour and capabilities.

use crate::error::Result;
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// A role as sent in login details, the connected-player answer and extra info.
#[derive(Debug, Clone, PartialEq)]
pub struct Role {
    /// Role name, "user" for the default role.
    pub name: String,
    /// Human description.
    pub description: String,
    /// Display colour as red, green, blue, alpha.
    pub color: [f32; 4],
    /// Sort order (2,000 for the default role).
    pub position: i32,
    /// Indices into the capability list (the default role has only 1, "may log in").
    pub capabilities: Vec<u8>,
    /// Whether the role may be edited.
    pub read_only: Flag,
}

impl Role {
    /// Reads a role.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let name = r.string()?;
        let description = r.string()?;
        let color = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
        let position = r.i32()?;
        let capability_count = usize::from(r.u8()?);
        let capabilities = r.list(capability_count, |r| r.u8())?;
        let read_only = r.flag()?;
        Ok(Self {
            name,
            description,
            color,
            position,
            capabilities,
            read_only,
        })
    }

    /// Writes a role.
    pub fn write(&self, w: &mut Writer) {
        w.string(&self.name);
        w.string(&self.description);
        for channel in self.color {
            w.f32(channel);
        }
        w.i32(self.position);
        w.count_u8(self.capabilities.len(), "role capabilities");
        for &capability in &self.capabilities {
            w.u8(capability);
        }
        w.flag(self.read_only);
    }
}
