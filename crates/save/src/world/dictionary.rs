//! `WorldDictionary.bin`: the world's own table of item, entity, object-name and sprite-name ids
//! (spec save.dictionary.001).

use crate::error::{SaveErrorKind, SaveResult};
use crate::reader::{Reader, read_when};
use crate::save_string::SaveString;
use crate::writer::{Writer, count_i32, count_u8};

/// The dictionary version this crate reads and writes.
pub const DICTIONARY_VERSION: i32 = 1;
/// Lists with up to this many entries index into them with one byte; longer lists use two.
const MAX_BYTE_INDEX_LIST: usize = 127;

const MODDED: u64 = 1;
const EXISTS_IN_VANILLA: u64 = 1 << 1;
const OBSOLETE: u64 = 1 << 2;
const REMOVED: u64 = 1 << 3;
const OVERRIDDEN_BY_MODS: u64 = 1 << 4;
const OVERRIDDEN_BY_SEVERAL: u64 = 1 << 5;
const ENTRY_BITS: u64 = 0x3F;

/// An item or entity the world knows.
#[derive(Debug, Clone, PartialEq)]
pub struct DictionaryEntry {
	/// Registry id.
	pub id: i16,
	/// Index into the module list.
	pub module: i16,
	/// Type name without the module.
	pub name: SaveString,
	/// Exists in the vanilla scripts.
	pub exists_in_vanilla: bool,
	/// No longer in the scripts but kept for old saves.
	pub obsolete: bool,
	/// Removed.
	pub removed: bool,
	/// Index of the mod that added it.
	pub mod_index: Option<i16>,
	/// Indexes of the mods that override it.
	pub overridden_by: Option<Vec<i16>>,
}

/// One entry of a string or script register.
#[derive(Debug, Clone, PartialEq)]
pub struct RegisterEntry {
	/// Flags byte (bit 1 means the text started with `Base.`; the meaning of bit 2 is not determined).
	pub flags: u8,
	/// Id.
	pub id: i16,
	/// Version, in script registers only.
	pub version: Option<i64>,
	/// The text.
	pub text: SaveString,
}

/// A register of strings or scripts.
#[derive(Debug, Clone, PartialEq)]
pub struct Register {
	/// Register name.
	pub name: SaveString,
	/// Next id to hand out.
	pub next_id: i16,
	/// The entries.
	pub entries: Vec<RegisterEntry>,
}

/// An object name and its id.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectNameEntry {
	/// Id.
	pub id: i8,
	/// Name.
	pub name: SaveString,
}

/// A sprite name and its id.
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteNameEntry {
	/// Id.
	pub id: i32,
	/// Name.
	pub name: SaveString,
}

/// The whole world dictionary.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldDictionary {
	/// Dictionary version (1).
	pub version: i32,
	/// Next item or entity registry id.
	pub next_registry_id: i16,
	/// Next object-name id.
	pub next_object_name_id: i8,
	/// Next sprite-name id.
	pub next_sprite_name_id: i32,
	/// Mods that registered scripts (`pz-vanilla` first).
	pub mods: Vec<SaveString>,
	/// Script module names.
	pub modules: Vec<SaveString>,
	/// Item types.
	pub items: Vec<DictionaryEntry>,
	/// Entities.
	pub entities: Vec<DictionaryEntry>,
	/// Object names.
	pub object_names: Vec<ObjectNameEntry>,
	/// Sprite names.
	pub sprite_names: Vec<SpriteNameEntry>,
	/// String registers.
	pub string_registers: Vec<Register>,
	/// Script registers.
	pub script_registers: Vec<Register>,
}

impl WorldDictionary {
	/// Reads the dictionary file.
	pub fn decode(data: &[u8]) -> SaveResult<Self> {
		let mut reader = Reader::new(data);
		let version = reader.i32()?;
		let next_registry_id = reader.i16()?;
		let next_object_name_id = reader.i8()?;
		let next_sprite_name_id = reader.i32()?;
		let mod_count = reader.length_i32("mod count")?;
		let mods = reader.list(mod_count, |r| r.text())?;
		let module_count = reader.length_i32("module count")?;
		let modules = reader.list(module_count, |r| r.text())?;
		let wide = Widths::for_lists(mod_count, module_count);
		let item_count = reader.length_i32("item count")?;
		let items = reader.list(item_count, |r| read_entry(r, wide))?;
		let entity_count = reader.length_i32("entity count")?;
		let entities = reader.list(entity_count, |r| read_entry(r, wide))?;
		let name_count = reader.length_i32("object name count")?;
		let object_names = reader.list(name_count, |r| {
			Ok(ObjectNameEntry {
				id: r.i8()?,
				name: r.text()?,
			})
		})?;
		let sprite_count = reader.length_i32("sprite name count")?;
		let sprite_names = reader.list(sprite_count, |r| {
			Ok(SpriteNameEntry {
				id: r.i32()?,
				name: r.text()?,
			})
		})?;
		let string_count = reader.length_i32("string register count")?;
		let string_registers = reader.list(string_count, |r| read_register(r, false))?;
		let script_count = reader.length_i32("script register count")?;
		let script_registers = reader.list(script_count, |r| read_register(r, true))?;
		reader.expect_end()?;
		Ok(Self {
			version,
			next_registry_id,
			next_object_name_id,
			next_sprite_name_id,
			mods,
			modules,
			items,
			entities,
			object_names,
			sprite_names,
			string_registers,
			script_registers,
		})
	}

	/// Writes the dictionary file.
	pub fn encode(&self) -> SaveResult<Vec<u8>> {
		let mut writer = Writer::new();
		writer.i32(self.version);
		writer.i16(self.next_registry_id);
		writer.i8(self.next_object_name_id);
		writer.i32(self.next_sprite_name_id);
		write_texts(&mut writer, &self.mods, "mods")?;
		write_texts(&mut writer, &self.modules, "modules")?;
		let wide = Widths::for_lists(self.mods.len(), self.modules.len());
		for list in [&self.items, &self.entities] {
			writer.i32(count_i32(list.len(), "dictionary entries")?);
			for entry in list {
				write_entry(&mut writer, entry, wide)?;
			}
		}
		writer.i32(count_i32(self.object_names.len(), "object names")?);
		for entry in &self.object_names {
			writer.i8(entry.id);
			writer.text(&entry.name)?;
		}
		writer.i32(count_i32(self.sprite_names.len(), "sprite names")?);
		for entry in &self.sprite_names {
			writer.i32(entry.id);
			writer.text(&entry.name)?;
		}
		for (registers, scripts) in [
			(&self.string_registers, false),
			(&self.script_registers, true),
		] {
			writer.i32(count_i32(registers.len(), "registers")?);
			for register in registers {
				write_register(&mut writer, register, scripts)?;
			}
		}
		Ok(writer.into_bytes())
	}

	/// The full type name (`module.name`) of an item registry id, if the dictionary lists it.
	pub fn item_full_type(&self, registry_id: i16) -> Option<String> {
		let entry = self.items.iter().find(|entry| entry.id == registry_id)?;
		let module = self.modules.get(usize::try_from(entry.module).ok()?)?;
		Some(format!("{}.{}", module.to_text(), entry.name.to_text()))
	}
}

#[derive(Clone, Copy)]
struct Widths {
	wide_mod_index: bool,
	wide_module_index: bool,
}

impl Widths {
	fn for_lists(mod_count: usize, module_count: usize) -> Self {
		Self {
			wide_mod_index: mod_count > MAX_BYTE_INDEX_LIST,
			wide_module_index: module_count > MAX_BYTE_INDEX_LIST,
		}
	}
}

fn read_index(reader: &mut Reader, wide: bool) -> SaveResult<i16> {
	if wide {
		reader.i16()
	} else {
		reader.i8().map(i16::from)
	}
}

fn write_index(writer: &mut Writer, wide: bool, index: i16) -> SaveResult<()> {
	if wide {
		writer.i16(index);
		return Ok(());
	}
	let narrow = i8::try_from(index).map_err(|_| {
		crate::error::SaveError::while_writing(SaveErrorKind::Invalid(
			"index too large for one byte",
		))
	})?;
	writer.i8(narrow);
	Ok(())
}

fn read_entry(reader: &mut Reader, wide: Widths) -> SaveResult<DictionaryEntry> {
	let id = reader.i16()?;
	let module = read_index(reader, wide.wide_module_index)?;
	let name = reader.text()?;
	let flags = reader.u8()? as u64;
	reader.check_flags("dictionary entry", flags, ENTRY_BITS)?;
	if flags & OVERRIDDEN_BY_SEVERAL != 0 && flags & OVERRIDDEN_BY_MODS == 0 {
		return Err(reader.error(SaveErrorKind::Invalid(
			"several-overrides bit without the overrides bit",
		)));
	}
	let mod_index = read_when(flags & MODDED != 0, || {
		read_index(reader, wide.wide_mod_index)
	})?;
	let overridden_by = read_when(flags & OVERRIDDEN_BY_MODS != 0, || {
		let count = if flags & OVERRIDDEN_BY_SEVERAL != 0 {
			reader.u8()? as usize
		} else {
			1
		};
		reader.list(count, |r| read_index(r, wide.wide_mod_index))
	})?;
	Ok(DictionaryEntry {
		id,
		module,
		name,
		exists_in_vanilla: flags & EXISTS_IN_VANILLA != 0,
		obsolete: flags & OBSOLETE != 0,
		removed: flags & REMOVED != 0,
		mod_index,
		overridden_by,
	})
}

fn write_entry(writer: &mut Writer, entry: &DictionaryEntry, wide: Widths) -> SaveResult<()> {
	writer.i16(entry.id);
	write_index(writer, wide.wide_module_index, entry.module)?;
	writer.text(&entry.name)?;
	let several = entry
		.overridden_by
		.as_ref()
		.is_some_and(|mods| mods.len() != 1);
	writer.u8(crate::writer::flag_word(&[
		(MODDED, entry.mod_index.is_some()),
		(EXISTS_IN_VANILLA, entry.exists_in_vanilla),
		(OBSOLETE, entry.obsolete),
		(REMOVED, entry.removed),
		(OVERRIDDEN_BY_MODS, entry.overridden_by.is_some()),
		(OVERRIDDEN_BY_SEVERAL, several),
	]) as u8);
	if let Some(index) = entry.mod_index {
		write_index(writer, wide.wide_mod_index, index)?;
	}
	if let Some(mods) = &entry.overridden_by {
		if several {
			writer.u8(count_u8(mods.len(), "overriding mods")?);
		}
		for &index in mods {
			write_index(writer, wide.wide_mod_index, index)?;
		}
	}
	Ok(())
}

fn read_register(reader: &mut Reader, scripts: bool) -> SaveResult<Register> {
	let name = reader.text()?;
	let mut block = reader.sized_block()?;
	let next_id = block.i16()?;
	let count = block.length_i32("register entry count")?;
	let entries = block.list(count, |r| {
		let flags = r.u8()?;
		let id = r.i16()?;
		let version = read_when(scripts, || r.i64())?;
		Ok(RegisterEntry {
			flags,
			id,
			version,
			text: r.text()?,
		})
	})?;
	block.expect_end()?;
	Ok(Register {
		name,
		next_id,
		entries,
	})
}

fn write_register(writer: &mut Writer, register: &Register, scripts: bool) -> SaveResult<()> {
	writer.text(&register.name)?;
	writer.sized_block(|w| {
		w.i16(register.next_id);
		w.i32(count_i32(register.entries.len(), "register entries")?);
		for entry in &register.entries {
			if entry.version.is_some() != scripts {
				return Err(crate::error::SaveError::while_writing(
					SaveErrorKind::Invalid(
						"register entry version does not match the register kind",
					),
				));
			}
			w.u8(entry.flags);
			w.i16(entry.id);
			if let Some(version) = entry.version {
				w.i64(version);
			}
			w.text(&entry.text)?;
		}
		Ok(())
	})
}

fn write_texts(writer: &mut Writer, texts: &[SaveString], what: &'static str) -> SaveResult<()> {
	writer.i32(count_i32(texts.len(), what)?);
	texts.iter().try_for_each(|text| writer.text(text))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tiny_dictionary() -> WorldDictionary {
		WorldDictionary {
			version: DICTIONARY_VERSION,
			next_registry_id: 2,
			next_object_name_id: 1,
			next_sprite_name_id: 0,
			mods: vec!["pz-vanilla".into()],
			modules: vec!["Base".into()],
			items: vec![DictionaryEntry {
				id: 0,
				module: 0,
				name: "Axe".into(),
				exists_in_vanilla: true,
				obsolete: false,
				removed: false,
				mod_index: None,
				overridden_by: None,
			}],
			entities: Vec::new(),
			object_names: vec![ObjectNameEntry {
				id: 0,
				name: "Oak".into(),
			}],
			sprite_names: Vec::new(),
			string_registers: vec![Register {
				name: "Generic".into(),
				next_id: 0,
				entries: Vec::new(),
			}],
			script_registers: vec![Register {
				name: "SpriteConfigs".into(),
				next_id: 1,
				entries: vec![RegisterEntry {
					flags: 3,
					id: 0,
					version: Some(7),
					text: "walls".into(),
				}],
			}],
		}
	}

	#[test]
	fn dictionary_round_trips_and_resolves_full_types() {
		let dictionary = tiny_dictionary();
		let bytes = dictionary.encode().unwrap();
		let again = WorldDictionary::decode(&bytes).unwrap();
		assert_eq!(again, dictionary);
		assert_eq!(again.item_full_type(0).as_deref(), Some("Base.Axe"));
		assert_eq!(again.item_full_type(9), None);
	}

	#[test]
	fn register_block_length_covers_next_id_count_and_entries() {
		let mut writer = Writer::new();
		let register = &tiny_dictionary().script_registers[0];
		write_register(&mut writer, register, true).unwrap();
		let bytes = writer.into_bytes();
		// name (2 + 13), then the i32 block length
		let length = i32::from_be_bytes(bytes[15..19].try_into().unwrap());
		assert_eq!(length as usize, bytes.len() - 19);
	}

	#[test]
	fn a_version_in_a_string_register_entry_is_refused() {
		let mut writer = Writer::new();
		let register = &tiny_dictionary().script_registers[0];
		assert!(write_register(&mut writer, register, false).is_err());
	}

	#[test]
	fn entries_name_mods_that_override_them() {
		let mut dictionary = tiny_dictionary();
		dictionary.mods.push("some-mod".into());
		dictionary.items[0].overridden_by = Some(vec![1]);
		let again = WorldDictionary::decode(&dictionary.encode().unwrap()).unwrap();
		assert_eq!(again.items[0].overridden_by, Some(vec![1]));
	}
}
