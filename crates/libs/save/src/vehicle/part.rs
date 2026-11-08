//! One part of a vehicle: engine, door, tyre, trunk (spec save.db.vehicles.001, D3).

use crate::error::SaveResult;
use crate::item::{
	Container, DeviceRecord, ItemKindSource, ItemOrRaw, read_optional_device, write_optional_device,
};
use crate::lua_table::{EntityBlock, LuaTable};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// The light of a part (a headlight).
#[derive(Debug, Clone, PartialEq)]
pub struct PartLight {
	/// Switched on.
	pub active: bool,
	/// Offset x.
	pub x: f32,
	/// Offset y.
	pub y: f32,
	/// Intensity.
	pub intensity: f32,
	/// Distance.
	pub distance: f32,
	/// Focusing.
	pub focusing: i32,
}

/// The door state of a part.
#[derive(Debug, Clone, PartialEq)]
pub struct PartDoor {
	/// Open.
	pub open: bool,
	/// Locked.
	pub locked: bool,
	/// The lock is broken.
	pub lock_broken: bool,
}

/// The window state of a part.
#[derive(Debug, Clone, PartialEq)]
pub struct PartWindow {
	/// Condition of the glass.
	pub condition: i8,
	/// Open.
	pub open: bool,
}

/// A vehicle part with the item installed in it and its own state.
#[derive(Debug, Clone, PartialEq)]
pub struct VehiclePart {
	/// The part's id (`Engine`, `GasTank`).
	pub id: SaveString,
	/// Created.
	pub created: bool,
	/// Hours of the last update.
	pub last_updated: f32,
	/// The installed item.
	pub item: Option<ItemOrRaw>,
	/// The part's container (a trunk, a glove box).
	pub container: Option<Container>,
	/// Mod data.
	pub mod_data: Option<LuaTable>,
	/// A radio or other device.
	pub device: Option<DeviceRecord>,
	/// A light.
	pub light: Option<PartLight>,
	/// A door.
	pub door: Option<PartDoor>,
	/// A window.
	pub window: Option<PartWindow>,
	/// Condition.
	pub condition: i32,
	/// Wheel friction.
	pub wheel_friction: f32,
	/// Mechanics skill needed to install.
	pub mechanic_skill_needed: i32,
	/// Suspension compression.
	pub suspension_compression: f32,
	/// Suspension damping.
	pub suspension_damping: f32,
	/// Entity component data, kept as bytes.
	pub entity: Option<EntityBlock>,
}

impl VehiclePart {
	pub(super) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let id = reader.text()?;
		let created = reader.flag()?;
		let last_updated = reader.f32()?;
		let item = read_when(reader.flag()?, || ItemOrRaw::read(reader, kinds))?;
		let container = read_when(reader.flag()?, || Container::read(reader, kinds))?;
		let mod_data = read_when(reader.flag()?, || LuaTable::read(reader))?;
		let device = read_optional_device(reader)?;
		let light = read_when(reader.flag()?, || {
			Ok(PartLight {
				active: reader.flag()?,
				x: reader.f32()?,
				y: reader.f32()?,
				intensity: reader.f32()?,
				distance: reader.f32()?,
				focusing: reader.i32()?,
			})
		})?;
		let door = read_when(reader.flag()?, || {
			Ok(PartDoor {
				open: reader.flag()?,
				locked: reader.flag()?,
				lock_broken: reader.flag()?,
			})
		})?;
		let window = read_when(reader.flag()?, || {
			Ok(PartWindow {
				condition: reader.i8()?,
				open: reader.flag()?,
			})
		})?;
		Ok(Self {
			id,
			created,
			last_updated,
			item,
			container,
			mod_data,
			device,
			light,
			door,
			window,
			condition: reader.i32()?,
			wheel_friction: reader.f32()?,
			mechanic_skill_needed: reader.i32()?,
			suspension_compression: reader.f32()?,
			suspension_damping: reader.f32()?,
			entity: read_when(reader.flag()?, || EntityBlock::read(reader))?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.id)?;
		writer.flag(self.created);
		writer.f32(self.last_updated);
		writer.flag(self.item.is_some());
		if let Some(item) = &self.item {
			item.write(writer)?;
		}
		writer.flag(self.container.is_some());
		if let Some(container) = &self.container {
			container.write(writer)?;
		}
		writer.flag(self.mod_data.is_some());
		if let Some(table) = &self.mod_data {
			table.write(writer)?;
		}
		write_optional_device(writer, &self.device)?;
		writer.optional(self.light.as_ref(), |w, light| {
			w.flag(light.active);
			w.f32_array(&[light.x, light.y, light.intensity, light.distance]);
			w.i32(light.focusing);
		});
		writer.optional(self.door.as_ref(), |w, door| {
			w.flag(door.open);
			w.flag(door.locked);
			w.flag(door.lock_broken);
		});
		writer.optional(self.window.as_ref(), |w, window| {
			w.i8(window.condition);
			w.flag(window.open);
		});
		writer.i32(self.condition);
		writer.f32(self.wheel_friction);
		writer.i32(self.mechanic_skill_needed);
		writer.f32(self.suspension_compression);
		writer.f32(self.suspension_damping);
		writer.flag(self.entity.is_some());
		if let Some(entity) = &self.entity {
			entity.write(writer)?;
		}
		Ok(())
	}
}
