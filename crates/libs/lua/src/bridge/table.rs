//! The VM's registry of classes: names, parents and the Lua objects installed for each.

use std::collections::HashMap;
use std::rc::Rc;

use super::def::{ClassId, Describe, MethodDef};
use crate::handle::{CONSTANT_KIND, HandleBits};

/// What the VM keeps for one registered class.
pub(crate) struct ClassEntry {
	pub name: String,
	pub long_name: String,
	pub parent: Option<ClassId>,
	pub describe: Option<Describe>,
	/// Instance methods including inherited ones (the child's own replace the parent's of the same name).
	pub methods: Vec<Rc<MethodDef>>,
	/// Registry reference of the `Class.class` userdata.
	pub class_value: i32,
	/// Registry reference of the metatable every instance gets.
	pub metatable: i32,
}

/// All classes of one VM.
#[derive(Default)]
pub(crate) struct ClassTable {
	entries: Vec<ClassEntry>,
	by_name: HashMap<String, ClassId>,
	/// The text of each constant object, by the raw name the object carries.
	constant_texts: Vec<String>,
	/// The raw name of each enum constant already made, by class name and text: one constant is one object.
	interned: HashMap<(String, String), u64>,
}

/// Class names of interfaces carry this prefix (spec surface S1).
const INTERFACE_PREFIX: &str = "interface ";

impl ClassTable {
	pub fn id_of(&self, name: &str) -> Option<ClassId> {
		self.by_name.get(name).copied()
	}

	pub fn next_id(&self) -> ClassId {
		ClassId(self.entries.len() as u32)
	}

	pub fn add(&mut self, entry: ClassEntry) -> ClassId {
		let id = self.next_id();
		self.by_name.insert(entry.name.clone(), id);
		self.entries.push(entry);
		id
	}

	pub fn entry(&self, id: ClassId) -> &ClassEntry {
		&self.entries[id.0 as usize]
	}

	pub fn name(&self, id: ClassId) -> &str {
		&self.entry(id).name
	}

	pub fn long_name(&self, id: ClassId) -> &str {
		&self.entry(id).long_name
	}

	/// True when `class` is the class named `ancestor` or a subclass of it (`instanceof`, parameters of class type).
	pub fn is_instance_of(&self, class: ClassId, ancestor: &str) -> bool {
		let mut current = Some(class);
		while let Some(id) = current {
			let entry = self.entry(id);
			if entry.name == ancestor {
				return true;
			}
			current = entry.parent;
		}
		false
	}

	/// True when `class` is `ancestor` or a subclass of it.
	pub fn is_subclass(&self, class: ClassId, ancestor: ClassId) -> bool {
		let mut current = Some(class);
		while let Some(id) = current {
			if id == ancestor {
				return true;
			}
			current = self.entry(id).parent;
		}
		false
	}

	/// How a class value prints: `class <name>`, or `interface <name>` when the name already says so (spec M6).
	pub fn class_value_text(&self, class: ClassId) -> String {
		let name = self.long_name(class);
		if name.starts_with(INTERFACE_PREFIX) {
			name.to_string()
		} else {
			format!("class {name}")
		}
	}

	/// Remembers the text of a new constant object and returns the raw name for it.
	pub fn add_constant_text(&mut self, text: &str) -> u64 {
		self.constant_texts.push(text.to_string());
		(self.constant_texts.len() - 1) as u64
	}

	/// The raw name of the enum constant of this class and text: made once, then the same, so that two reads of one constant are one object (`==`).
	pub fn intern_constant_text(
		&mut self,
		class: &str,
		text: &str,
	) -> u64 {
		let key = (class.to_string(), text.to_string());
		if let Some(raw) = self.interned.get(&key) {
			return *raw;
		}
		let raw = self.add_constant_text(text);
		self.interned.insert(key, raw);
		raw
	}

	/// How an object prints.
	pub fn describe(&self, class: ClassId, bits: HandleBits) -> String {
		if bits.kind == CONSTANT_KIND {
			return self.constant_texts[bits.raw as usize].clone();
		}
		let entry = self.entry(class);
		match &entry.describe {
			Some(describe) => describe(bits),
			None => format!("{}@{:x}", entry.long_name, bits.raw),
		}
	}
}
