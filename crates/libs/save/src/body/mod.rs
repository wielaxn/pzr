//! Dead bodies: zombies, players and animals that died, as a square's body list saves them
//! (spec save.corpse.001, K1 to K9).

mod animal_fields;
mod ragdoll;

pub use animal_fields::{AnimalBodyFields, AnimalBodyVisual};
pub use ragdoll::RagdollBone;

use crate::character::{CarriedItems, HumanVisual, SurvivorDescription, WornItem};
use crate::error::{SaveError, SaveErrorKind, SaveResult};
use crate::item::ItemKindSource;
use crate::lua_table::LuaTable;
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, flag_word};

/// The serialise byte every saved body starts with.
const SERIALISED: u8 = 1;
/// The class id of a dead body, the only one a body list holds.
const CLASS_DEAD_BODY: u8 = 11;

const VISUAL_KIND_HUMAN: u8 = 0;
const VISUAL_KIND_ANIMAL: u8 = 1;

const FELL_ON_FRONT: u64 = 1;
const KILLED_BY_FALL: u64 = 1 << 1;
const FLAG_BITS: u64 = 0x03;

/// The look of a body: a person's or an animal's.
#[derive(Debug, Clone, PartialEq)]
pub enum BodyVisual {
	/// A zombie, player or other person.
	Human(Box<HumanVisual>),
	/// An animal.
	Animal(AnimalBodyVisual),
}

/// What a body carried, with the items it had attached.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyBelongings {
	/// The container and the worn items.
	pub carried: CarriedItems,
	/// Items attached to the body (`Belt Left`); the index is -1 when the item is not in the container.
	pub attached: Vec<WornItem>,
}

/// One dead body.
#[derive(Debug, Clone, PartialEq)]
pub struct DeadBody {
	/// Display offsets (x, y); 0 and 0 in every file seen.
	pub display_offsets: [f32; 2],
	/// Position in squares (x, y, z).
	pub position: [f32; 3],
	/// Facing, 0 to 7 in the order N, NW, W, SW, S, SE, E, NE.
	pub direction: i32,
	/// Mod data.
	pub mod_data: Option<LuaTable>,
	/// Female.
	pub female: bool,
	/// Was a zombie (a reanimated player included).
	pub was_zombie: bool,
	/// The animal fields, for an animal body.
	pub animal: Option<Box<AnimalBodyFields>>,
	/// The body's own id.
	pub object_id: i16,
	/// The id type, always 4.
	pub object_id_type: u8,
	/// Written by a server or client.
	pub server_flag: bool,
	/// The zombie's outfit id; 0 for players and animals.
	pub persistent_outfit_id: i32,
	/// Who the body was.
	pub description: Option<Box<SurvivorDescription>>,
	/// How it looks.
	pub visual: BodyVisual,
	/// What it carried, if it had a container.
	pub belongings: Option<Box<BodyBelongings>>,
	/// World age in hours when it died.
	pub death_time: f32,
	/// World age in hours when it will stand up as a zombie; -1 for never.
	pub reanimate_time: f32,
	/// Fell on its front.
	pub fell_on_front: bool,
	/// Killed by a fall.
	pub killed_by_fall: bool,
	/// Only bones left.
	pub skeleton: bool,
	/// Facing at death, radians.
	pub angle: f32,
	/// The zombie rot stage the body had when it died (255 for players and animals).
	pub zombie_rot_stage_at_death: u8,
	/// The animal rot stage at death.
	pub animal_rot_stage_at_death: u8,
	/// Name of the rotting skin; empty for people.
	pub rotten_texture: SaveString,
	/// Inventory icon of the skeleton; empty for people.
	pub skeleton_icon: SaveString,
	/// A crawler.
	pub crawling: bool,
	/// Playing dead.
	pub fake_dead: bool,
	/// Ragdoll bones; present with no bones on a dedicated server.
	pub ragdoll: Option<Vec<RagdollBone>>,
}

impl DeadBody {
	/// Reads one body record.
	pub fn read(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<Self> {
		if reader.u8()? != SERIALISED {
			return Err(reader.error(SaveErrorKind::Invalid("saved body that does not serialise")));
		}
		let class_offset = reader.offset();
		let class = reader.u8()?;
		if class != CLASS_DEAD_BODY {
			return Err(SaveError::at(
				class_offset,
				SaveErrorKind::UnknownObjectClass(class),
			));
		}
		let display_offsets = reader.f32_array()?;
		let position = reader.f32_array()?;
		let direction = reader.i32()?;
		let mod_data = read_when(reader.flag()?, || LuaTable::read(reader))?;
		let female = reader.flag()?;
		let was_zombie = reader.flag()?;
		let animal = read_when(reader.flag()?, || {
			AnimalBodyFields::read(reader).map(Box::new)
		})?;
		let object_id = reader.i16()?;
		let object_id_type = reader.u8()?;
		let server_flag = reader.flag()?;
		let persistent_outfit_id = reader.i32()?;
		let description = read_when(reader.flag()?, || {
			SurvivorDescription::read(reader).map(Box::new)
		})?;
		let visual = read_visual(reader)?;
		let belongings = read_when(reader.flag()?, || {
			read_belongings(reader, kinds).map(Box::new)
		})?;
		let death_time = reader.f32()?;
		let reanimate_time = reader.f32()?;
		let flags = reader.u8()? as u64;
		reader.check_flags("body fall flags", flags, FLAG_BITS)?;
		Ok(Self {
			display_offsets,
			position,
			direction,
			mod_data,
			female,
			was_zombie,
			animal,
			object_id,
			object_id_type,
			server_flag,
			persistent_outfit_id,
			description,
			visual,
			belongings,
			death_time,
			reanimate_time,
			fell_on_front: flags & FELL_ON_FRONT != 0,
			killed_by_fall: flags & KILLED_BY_FALL != 0,
			skeleton: reader.flag()?,
			angle: reader.f32()?,
			zombie_rot_stage_at_death: reader.u8()?,
			animal_rot_stage_at_death: reader.u8()?,
			rotten_texture: reader.text()?,
			skeleton_icon: reader.text()?,
			crawling: reader.flag()?,
			fake_dead: reader.flag()?,
			ragdoll: read_when(reader.flag()?, || RagdollBone::read_list(reader))?,
		})
	}

	/// Writes one body record.
	pub fn write(&self, writer: &mut Writer) -> SaveResult<()> {
		writer.u8(SERIALISED);
		writer.u8(CLASS_DEAD_BODY);
		writer.f32_array(&self.display_offsets);
		writer.f32_array(&self.position);
		writer.i32(self.direction);
		writer.flag(self.mod_data.is_some());
		if let Some(table) = &self.mod_data {
			table.write(writer)?;
		}
		writer.flag(self.female);
		writer.flag(self.was_zombie);
		writer.flag(self.animal.is_some());
		if let Some(animal) = &self.animal {
			animal.write(writer)?;
		}
		writer.i16(self.object_id);
		writer.u8(self.object_id_type);
		writer.flag(self.server_flag);
		writer.i32(self.persistent_outfit_id);
		writer.flag(self.description.is_some());
		if let Some(description) = &self.description {
			description.write(writer)?;
		}
		self.write_visual(writer)?;
		writer.flag(self.belongings.is_some());
		if let Some(belongings) = &self.belongings {
			belongings.carried.write(writer)?;
			WornItem::write_list(writer, &belongings.attached, "attached items")?;
		}
		writer.f32(self.death_time);
		writer.f32(self.reanimate_time);
		writer.u8(flag_word(&[
			(FELL_ON_FRONT, self.fell_on_front),
			(KILLED_BY_FALL, self.killed_by_fall),
		]) as u8);
		writer.flag(self.skeleton);
		writer.f32(self.angle);
		writer.u8(self.zombie_rot_stage_at_death);
		writer.u8(self.animal_rot_stage_at_death);
		writer.text(&self.rotten_texture)?;
		writer.text(&self.skeleton_icon)?;
		writer.flag(self.crawling);
		writer.flag(self.fake_dead);
		writer.flag(self.ragdoll.is_some());
		if let Some(bones) = &self.ragdoll {
			RagdollBone::write_list(writer, bones)?;
		}
		Ok(())
	}

	fn write_visual(&self, writer: &mut Writer) -> SaveResult<()> {
		match &self.visual {
			BodyVisual::Human(visual) => {
				writer.u8(VISUAL_KIND_HUMAN);
				visual.write(writer)
			}
			BodyVisual::Animal(visual) => {
				writer.u8(VISUAL_KIND_ANIMAL);
				visual.write(writer)
			}
		}
	}
}

fn read_visual(reader: &mut Reader) -> SaveResult<BodyVisual> {
	match reader.u8()? {
		VISUAL_KIND_HUMAN => Ok(BodyVisual::Human(Box::new(HumanVisual::read(reader)?))),
		VISUAL_KIND_ANIMAL => Ok(BodyVisual::Animal(AnimalBodyVisual::read(reader)?)),
		_ => Err(reader.error(SaveErrorKind::Invalid(
			"body visual kind is neither 0 nor 1",
		))),
	}
}

fn read_belongings(reader: &mut Reader, kinds: &dyn ItemKindSource) -> SaveResult<BodyBelongings> {
	Ok(BodyBelongings {
		carried: CarriedItems::read(reader, kinds)?,
		attached: WornItem::read_list(reader)?,
	})
}

/// The list of bodies on a square: a u16 count, then the records.
pub(crate) fn read_body_list(
	reader: &mut Reader,
	kinds: &dyn ItemKindSource,
) -> SaveResult<Vec<DeadBody>> {
	let count = reader.u16()? as usize;
	reader.list(count, |r| DeadBody::read(r, kinds))
}

/// Writes the list of bodies on a square.
pub(crate) fn write_body_list(writer: &mut Writer, bodies: &[DeadBody]) -> SaveResult<()> {
	writer.u16(crate::writer::count_u16(
		bodies.len(),
		"bodies on a square",
	)?);
	bodies.iter().try_for_each(|body| body.write(writer))
}
