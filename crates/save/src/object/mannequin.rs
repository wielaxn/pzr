//! Mannequins and animal tracks (spec save.mannequin.001 M1, save.objects.classes.001 O2).

use crate::character::{CarriedItems, HumanVisual};
use crate::error::SaveResult;
use crate::item::ItemKindSource;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::Writer;

/// A shop mannequin: a body-like record with a script, a pose and the clothes it wears.
#[derive(Debug, Clone, PartialEq)]
pub struct Mannequin {
	/// Facing, 0 to 7 in the order N, NW, W, SW, S, SE, E, NE.
	pub direction: u8,
	/// Set up.
	pub initialised: bool,
	/// Female.
	pub female: bool,
	/// Zombie.
	pub zombie: bool,
	/// Skeleton.
	pub skeleton: bool,
	/// The mannequin script (`MaleWhite01`).
	pub script_name: SaveString,
	/// The pose (`pose01`).
	pub pose: SaveString,
	/// How it looks.
	pub visual: HumanVisual,
	/// What it wears and holds, if it has a container.
	pub carried: Option<CarriedItems>,
}

impl Mannequin {
	pub(super) fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		let direction = reader.u8()?;
		let initialised = reader.flag()?;
		let female = reader.flag()?;
		let zombie = reader.flag()?;
		let skeleton = reader.flag()?;
		let script_name = reader.text()?;
		let pose = reader.text()?;
		let visual = HumanVisual::read(reader)?;
		let carried = read_when(reader.flag()?, || CarriedItems::read(reader, kinds))?;
		Ok(Self {
			direction,
			initialised,
			female,
			zombie,
			skeleton,
			script_name,
			pose,
			visual,
			carried,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(self.direction);
		writer.flag(self.initialised);
		writer.flag(self.female);
		writer.flag(self.zombie);
		writer.flag(self.skeleton);
		writer.text(&self.script_name)?;
		writer.text(&self.pose)?;
		self.visual.write(writer)?;
		writer.flag(self.carried.is_some());
		if let Some(carried) = &self.carried {
			carried.write(writer)?;
		}
		Ok(())
	}
}

/// Animals leave tracks in the world: the species, the kind of track and where.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimalTrack {
	/// The animal type that left it.
	pub animal_type: SaveString,
	/// The track type.
	pub track_type: SaveString,
	/// Square x.
	pub x: i32,
	/// Square y.
	pub y: i32,
	/// Direction, if it has one.
	pub direction: Option<i32>,
	/// Wall-clock milliseconds when it was added.
	pub time_added: i64,
	/// Added to the world.
	pub added_to_world: bool,
}

impl AnimalTrack {
	pub(super) fn read(reader: &mut Reader) -> SaveResult<Self> {
		let animal_type = reader.text()?;
		let track_type = reader.text()?;
		let x = reader.i32()?;
		let y = reader.i32()?;
		let direction = read_when(reader.flag()?, || reader.i32())?;
		Ok(Self {
			animal_type,
			track_type,
			x,
			y,
			direction,
			time_added: reader.i64()?,
			added_to_world: reader.flag()?,
		})
	}

	pub(super) fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.text(&self.animal_type)?;
		writer.text(&self.track_type)?;
		writer.i32(self.x);
		writer.i32(self.y);
		writer.optional(self.direction, |w, direction| w.i32(direction));
		writer.i64(self.time_added);
		writer.flag(self.added_to_world);
		Ok(())
	}
}
