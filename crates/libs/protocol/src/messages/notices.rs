//! Small server notices and moves (spec packets-second-set M1 to M5).

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// The server removes a client (id 115, server to client), spec M1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kicked {
	/// Translation key of the description.
	pub description: String,
	/// Translation key of the reason.
	pub reason: String,
}

impl Kicked {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			description: r.string()?,
			reason: r.string()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.string(&self.description);
		w.string(&self.reason);
	}
}

/// A player stopped answering (id 105, server to client), spec M2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerTimeout {
	/// Player online id.
	pub player: i16,
}

impl PlayerTimeout {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self { player: r.i16()? })
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
	}
}

/// A player is moved to a position (id 223, both ways), spec M3.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Teleport {
	/// Player online id.
	pub player: i16,
	/// Position x.
	pub x: f32,
	/// Position y.
	pub y: f32,
	/// Floor level.
	pub z: f32,
}

impl Teleport {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			player: r.i16()?,
			x: r.f32()?,
			y: r.f32()?,
			z: r.f32()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
		w.f32(self.x);
		w.f32(self.y);
		w.f32(self.z);
	}
}

/// How many saves follow in the tail of the world meta data (id 110, server to client), spec M4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaDataCounts {
	/// Safehouses.
	pub safehouses: i32,
	/// Non-PvP zones.
	pub non_pvp_zones: i32,
	/// Factions.
	pub factions: i32,
	/// Designation zones.
	pub designation_zones: i32,
}

impl MetaDataCounts {
	/// Reads the four counts.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			safehouses: r.i32()?,
			non_pvp_zones: r.i32()?,
			factions: r.i32()?,
			designation_zones: r.i32()?,
		})
	}

	/// Writes the four counts.
	pub fn write(&self, w: &mut Writer) {
		w.i32(self.safehouses);
		w.i32(self.non_pvp_zones);
		w.i32(self.factions);
		w.i32(self.designation_zones);
	}
}

/// Whose experience follows in the tail (id 172, server to client), spec M5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerExperienceHead {
	/// Player online id.
	pub player: i16,
}

impl PlayerExperienceHead {
	/// Reads the player id.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self { player: r.i16()? })
	}

	/// Writes the player id.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.player);
	}
}
