//! Reading the loot distribution tables out of the Lua the game loaded (loot-decay.md, "Inputs"): the room tables, the named lists of the procedural
//! set and the lists of the bags, from the global tables the install's Lua files fill. The tables are data of the install; the engine copies them into
//! the types of `pz_items::loot_fill` once and keeps them until the script asks for them to be read again.

use pz_items::loot_fill::{
	ContainerList, ItemEntry, ListFlags, LootTables, NamedChoice, PlainList, RoomTable,
};
use pz_lua::{Exception, Function, Lua, Table, Value};

use crate::support::host::fail;

/// The global array whose first table holds the room tables and the lists of the bags.
const DISTRIBUTIONS: &str = "Distributions";
/// The global table whose `list` field holds the named lists.
const PROCEDURAL: &str = "ProceduralDistributions";
const PROCEDURAL_LIST: &str = "list";
/// A Lua function that lists the text keys of a table.
const KEYS_SOURCE: &str = "return function(t) local keys = {} for key in pairs(t) do if type(key) == 'string' then keys[#keys + 1] = key end end return keys end";
/// The separator of the names in a condition text.
const NAME_SEPARATOR: char = ';';

/// Reads the tables from the globals of the VM. A VM with no tables gives empty ones (no loot).
pub fn read_tables(lua: &Lua) -> Result<LootTables, Exception> {
	let reader = Reader::new(lua)?;
	let mut tables = LootTables::default();
	if let Some(root) = reader.root_table(lua)? {
		reader.read_root(&root, &mut tables)?;
	}
	if let Some(named) = reader.named_lists(lua)? {
		for name in reader.keys(&named)? {
			if let Value::Table(list) = reader.get(&named, &name)? {
				tables.named.insert(name, reader.plain_list(&list)?);
			}
		}
	}
	Ok(tables)
}

struct Reader {
	keys_of: Function,
}

impl Reader {
	fn new(lua: &Lua) -> Result<Reader, Exception> {
		let made = lua.eval(KEYS_SOURCE, "=loot-keys").map_err(|e| fail(e.message()))?;
		match made.into_iter().next() {
			Some(Value::Function(keys_of)) => Ok(Reader {
				keys_of,
			}),
			_ => Err(fail("the key lister is not a function")),
		}
	}

	fn root_table(
		&self,
		lua: &Lua,
	) -> Result<Option<Table>, Exception> {
		let Value::Table(distributions) = self.global(lua, DISTRIBUTIONS)? else {
			return Ok(None);
		};
		match distributions.get(&Value::Number(1.0)).map_err(|e| fail(e.message()))? {
			Value::Table(root) => Ok(Some(root)),
			_ => Ok(None),
		}
	}

	fn named_lists(
		&self,
		lua: &Lua,
	) -> Result<Option<Table>, Exception> {
		let Value::Table(procedural) = self.global(lua, PROCEDURAL)? else {
			return Ok(None);
		};
		match self.get(&procedural, PROCEDURAL_LIST)? {
			Value::Table(list) => Ok(Some(list)),
			_ => Ok(None),
		}
	}

	fn global(
		&self,
		lua: &Lua,
		name: &str,
	) -> Result<Value, Exception> {
		lua.globals().get_str(name).map_err(|e| fail(e.message()))
	}

	fn get(
		&self,
		table: &Table,
		key: &str,
	) -> Result<Value, Exception> {
		table.get_str(key).map_err(|e| fail(e.message()))
	}

	fn keys(
		&self,
		table: &Table,
	) -> Result<Vec<String>, Exception> {
		let listed =
			self.keys_of.call(&[Value::Table(table.clone())]).map_err(|e| fail(e.message()))?;
		let Some(Value::Table(keys)) = listed.into_iter().next() else {
			return Ok(Vec::new());
		};
		self.array(&keys).map(|values| values.iter().filter_map(Value::as_text).collect())
	}

	/// The values of a Lua array, from index 1 up to the first nil.
	fn array(
		&self,
		table: &Table,
	) -> Result<Vec<Value>, Exception> {
		let mut values = Vec::new();
		for index in 1.. {
			match table.get(&Value::Number(f64::from(index))).map_err(|e| fail(e.message()))? {
				Value::Nil => break,
				value => values.push(value),
			}
		}
		Ok(values)
	}

	/// The room tables and the bags' lists of the root table.
	fn read_root(
		&self,
		root: &Table,
		tables: &mut LootTables,
	) -> Result<(), Exception> {
		for name in self.keys(root)? {
			let Value::Table(entry) = self.get(root, &name)? else {
				continue;
			};
			if matches!(self.get(&entry, "rolls")?, Value::Number(_)) {
				tables.tops.insert(name, self.plain_list(&entry)?);
			} else {
				tables.rooms.insert(name, self.room_table(&entry)?);
			}
		}
		Ok(())
	}

	fn room_table(
		&self,
		room: &Table,
	) -> Result<RoomTable, Exception> {
		let mut table = RoomTable::default();
		for container in self.keys(room)? {
			let Value::Table(list) = self.get(room, &container)? else {
				continue;
			};
			if let Some(list) = self.container_list(&list)? {
				table.containers.insert(container, list);
			}
		}
		Ok(table)
	}

	fn container_list(
		&self,
		list: &Table,
	) -> Result<Option<ContainerList>, Exception> {
		if self.flag(list, "procedural")? {
			return Ok(Some(ContainerList::Procedural(self.named_choices(list)?)));
		}
		if matches!(self.get(list, "rolls")?, Value::Number(_)) {
			return Ok(Some(ContainerList::Plain(self.plain_list(list)?)));
		}
		Ok(None)
	}

	fn named_choices(
		&self,
		list: &Table,
	) -> Result<Vec<NamedChoice>, Exception> {
		let Value::Table(entries) = self.get(list, "procList")? else {
			return Ok(Vec::new());
		};
		let mut choices = Vec::new();
		for entry in self.array(&entries)? {
			if let Value::Table(entry) = entry {
				choices.push(self.named_choice(&entry)?);
			}
		}
		Ok(choices)
	}

	fn named_choice(
		&self,
		entry: &Table,
	) -> Result<NamedChoice, Exception> {
		Ok(NamedChoice {
			name: self.text(entry, "name")?.unwrap_or_default(),
			min: self.number(entry, "min")?.unwrap_or(0.0) as i32,
			max: self.number(entry, "max")?.unwrap_or(0.0) as i32,
			weight: self.number(entry, "weightChance")?.unwrap_or(0.0) as i32,
			tiles: self.names(entry, "forceForTiles")?,
			rooms: self.names(entry, "forceForRooms")?,
			zones: self.names(entry, "forceForZones")?,
			items: self.names(entry, "forceForItems")?,
		})
	}

	fn plain_list(
		&self,
		list: &Table,
	) -> Result<PlainList, Exception> {
		let mut plain =
			PlainList::new(self.number(list, "rolls")?.unwrap_or(1.0) as i32, self.entries(list)?);
		plain.flags = self.flags(list)?;
		plain.default_inventory_loot =
			!matches!(self.get(list, "defaultInventoryLoot")?, Value::Bool(false));
		if let Value::Table(junk) = self.get(list, "junk")? {
			let mut junk_list = PlainList::new(
				self.number(&junk, "rolls")?.unwrap_or(1.0) as i32,
				self.entries(&junk)?,
			);
			junk_list.flags = self.flags(&junk)?;
			plain.junk = Some(Box::new(junk_list));
		}
		Ok(plain)
	}

	/// The entries of a list's `items` array: a name, then its number, in turn.
	fn entries(
		&self,
		list: &Table,
	) -> Result<Vec<ItemEntry>, Exception> {
		let Value::Table(items) = self.get(list, "items")? else {
			return Ok(Vec::new());
		};
		let values = self.array(&items)?;
		Ok(values
			.as_chunks::<2>()
			.0
			.iter()
			.filter_map(|pair| {
				Some(ItemEntry {
					name: pair[0].as_text()?,
					chance: pair[1].as_number()? as f32,
				})
			})
			.collect())
	}

	fn flags(
		&self,
		list: &Table,
	) -> Result<ListFlags, Exception> {
		Ok(ListFlags {
			only_one: self.flag(list, "onlyOne")?,
			shop: self.flag(list, "isShop")?,
			trash: self.flag(list, "isTrash")?,
			worn: self.flag(list, "isWorn")?,
			rotten: self.flag(list, "isRotten")?,
			can_burn: self.flag(list, "canBurn")?,
			cook_food: self.flag(list, "cookFood")?,
			gun_storage: self.flag(list, "gunStorage")?,
			no_ammunition: self.flag(list, "dontSpawnAmmo")?,
			ignore_zombie_density: self.flag(list, "ignoreZombieDensity")?,
		})
	}

	fn flag(
		&self,
		table: &Table,
		key: &str,
	) -> Result<bool, Exception> {
		Ok(matches!(self.get(table, key)?, Value::Bool(true)))
	}

	fn number(
		&self,
		table: &Table,
		key: &str,
	) -> Result<Option<f64>, Exception> {
		Ok(self.get(table, key)?.as_number())
	}

	fn text(
		&self,
		table: &Table,
		key: &str,
	) -> Result<Option<String>, Exception> {
		Ok(self.get(table, key)?.as_text())
	}

	/// The names of a condition text such as `a;b;c`.
	fn names(
		&self,
		table: &Table,
		key: &str,
	) -> Result<Vec<String>, Exception> {
		Ok(self
			.text(table, key)?
			.map(|text| {
				text.split(NAME_SEPARATOR)
					.filter(|name| !name.is_empty())
					.map(str::to_owned)
					.collect()
			})
			.unwrap_or_default())
	}
}
