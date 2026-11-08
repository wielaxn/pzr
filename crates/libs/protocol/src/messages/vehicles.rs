//! Vehicle seat packets (spec packets-second-set V1, V2).

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// A player takes (id 81) or leaves (id 82) a seat, both ways, spec V1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VehicleSeat {
	/// Vehicle online id.
	pub vehicle: i16,
	/// Local slot from a client, online id from the server.
	pub player: i16,
	/// Seat number.
	pub seat: i32,
}

impl VehicleSeat {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			vehicle: r.i16()?,
			player: r.i16()?,
			seat: r.i32()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.vehicle);
		w.i16(self.player);
		w.i32(self.seat);
	}
}

/// A player moves to another seat (id 83, both ways), spec V1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VehicleSeatSwitch {
	/// Vehicle online id.
	pub vehicle: i16,
	/// Local slot from a client, online id from the server.
	pub player: i16,
	/// Seat left.
	pub seat_from: i32,
	/// Seat taken.
	pub seat_to: i32,
}

impl VehicleSeatSwitch {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			vehicle: r.i16()?,
			player: r.i16()?,
			seat_from: r.i32()?,
			seat_to: r.i32()?,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.vehicle);
		w.i16(self.player);
		w.i32(self.seat_from);
		w.i32(self.seat_to);
	}
}

/// A vehicle left the world (id 76, server to client), spec V2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VehicleRemoved {
	/// Vehicle online id.
	pub vehicle: i16,
}

impl VehicleRemoved {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self { vehicle: r.i16()? })
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i16(self.vehicle);
	}
}
